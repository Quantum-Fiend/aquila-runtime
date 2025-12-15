use crate::runtime::{AquilaRuntime, AquilaBuffer};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::sync::{Arc, Condvar, Mutex};
use std::ptr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

// Define AquilaTask here or in runtime, but for FFI opaque-ness we use it here.
// Note: We need to match the struct definition we gave to C which is Opaque.
// So we can define it however we want as long as we treat the pointer consistently.
pub struct AquilaTask {
    // We strictly wait on this signal
    signal: Arc<(Mutex<bool>, Condvar)>,
    // We keep handle if we want to abort or check status, 
    // strictly not needed for just 'wait' if we use the signal.
    _handle: tokio::task::JoinHandle<()>, 
}

// Wrapper to make pointer Send
struct SendPtr(*mut c_void);

#[cfg(test)]
pub mod tests;

use std::cell::RefCell;

thread_local! {
    static LAST_ERROR: RefCell<Option<String>> = RefCell::new(None);
}

fn set_error(msg: String) {
    LAST_ERROR.with(|e| *e.borrow_mut() = Some(msg));
}

#[no_mangle]
pub extern "C" fn aquila_get_last_error() -> *mut c_char {
    LAST_ERROR.with(|e| {
        if let Some(err) = &*e.borrow() {
            match CString::new(err.clone()) {
                Ok(c) => c.into_raw(),
                Err(_) => ptr::null_mut(),
            }
        } else {
            ptr::null_mut()
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn aquila_free_error(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = CString::from_raw(ptr);
    }
}


#[no_mangle]
pub extern "C" fn aquila_runtime_create() -> *mut AquilaRuntime {
    let result = std::panic::catch_unwind(|| {
        match AquilaRuntime::new() {
            Ok(rt) => Box::into_raw(Box::new(rt)),
            Err(_) => ptr::null_mut(),
        }
    });
    result.unwrap_or_else(|_| {
        set_error("Panic occurred in aquila_runtime_create".to_string());
        ptr::null_mut()
    })
}

#[no_mangle]
pub unsafe extern "C" fn aquila_runtime_destroy(runtime: *mut AquilaRuntime) {
    if !runtime.is_null() {
        drop(Box::from_raw(runtime));
    }
}

// -- Task --

#[no_mangle]
pub unsafe extern "C" fn aquila_task_submit(
    runtime: *mut AquilaRuntime,
    func: extern "C" fn(*mut c_void),
    context: *mut c_void,
) -> *mut AquilaTask {
    if runtime.is_null() { return ptr::null_mut(); }
    let rt = &*runtime;
    
    let ctx_ptr = SendPtr(context);
    // Sendable wrapper for the C function pointer
    struct SendFn(extern "C" fn(*mut c_void));
    unsafe impl Send for SendFn {}
    unsafe impl Sync for SendFn {}
    let func_wrapper = SendFn(func);

    let signal = Arc::new((Mutex::new(false), Condvar::new()));
    let signal_clone = signal.clone();

    let handle = rt.handle().spawn(async move {
        // Execute C function
        (func_wrapper.0)(ctx_ptr.0);

        // Signal completion
        let (lock, cvar) = &*signal_clone;
        let mut started = lock.lock().unwrap();
        *started = true;
        cvar.notify_all();
    });

    let task = AquilaTask {
        signal,
        _handle: handle,
    };

    Box::into_raw(Box::new(task))
}

#[no_mangle]
pub unsafe extern "C" fn aquila_task_wait(task: *mut AquilaTask) {
    if task.is_null() { return; }
    let task = &*task;
    
    let (lock, cvar) = &*task.signal;
    let mut done = lock.lock().unwrap();
    while !*done {
        done = cvar.wait(done).unwrap();
    }
}


// callback type for async completion
// Context is passed back.
pub type AquilaCompletionFn = extern "C" fn(ctx: *mut c_void);

#[no_mangle]
pub unsafe extern "C" fn aquila_task_on_complete(
    task: *mut AquilaTask, 
    callback: AquilaCompletionFn,
    context: *mut c_void
) {
    if task.is_null() { return; }
    let task = &*task;
    
    // We want to register a callback.
    // However, our AquilaTask struct design was simple: just a handle and a signal.
    // If the task is already done, we call immediately.
    // To support this proper async awaiting, we need to modify how AquilaTask works 
    // or just spawn a waiter thread (cheap in Tokio).
    
    let signal = task.signal.clone();
    
    struct SendFn(AquilaCompletionFn);
    unsafe impl Send for SendFn {}
    let cb = SendFn(callback);
    let ctx = SendPtr(context);
    
    // We assume the runtime is available globally or we spawn a thread. 
    // Since we don't have the runtime handle here effectively, we can use a std thread 
    // to wait on the condvar, then call the callback.
    // This is valid since `wait` is blocking anyway.
    
    std::thread::spawn(move || {
        let (lock, cvar) = &*signal;
        let mut done = lock.lock().unwrap();
        while !*done {
            done = cvar.wait(done).unwrap();
        }
        (cb.0)(ctx.0);
    });
}
    if !task.is_null() {
        drop(Box::from_raw(task));
    }
}

// -- File I/O --

#[no_mangle]
pub unsafe extern "C" fn aquila_file_read(
    runtime: *mut AquilaRuntime,
    path: *const c_char,
) -> *mut AquilaBuffer {
    if runtime.is_null() || path.is_null() { return ptr::null_mut(); }
    let rt = &*runtime;
    
    let c_str = CStr::from_ptr(path);
    let path_str = match c_str.to_str() {
        Ok(s) => s.to_string(),
        Err(_) => return ptr::null_mut(),
    };

    // We block on the runtime to perform the async read and return the buffer synchronously to C
    // The spec says "Return data as immutable buffers".
    // Since the C API signature is synchronous (returns AquilaBuffer*), we must block here.
    // wait, the signature `AquilaBuffer* aquila_file_read` handles sync return?
    // "Return data as immutable buffers"
    // "Perform real OS-level work"
    // If the API is synchronous, we use `rt.block_on`.
    
    let res = rt.block_on(async {
        tokio::fs::read(path_str).await
    });

    match res {
        Ok(bytes) => {
            let buf = AquilaBuffer { data: bytes };
            Box::into_raw(Box::new(buf))
        },
        Err(_) => ptr::null_mut(),
    }
}

// -- Network I/O --

#[no_mangle]
pub unsafe extern "C" fn aquila_net_request(
    runtime: *mut AquilaRuntime,
    host: *const c_char,
    port: u16,
    request: *const u8,
    request_len: usize,
) -> *mut AquilaBuffer {
    let result = std::panic::catch_unwind(|| {
        if runtime.is_null() || host.is_null() { return ptr::null_mut(); }
        let rt = &*runtime;

        let c_host = CStr::from_ptr(host);
        let host_str = match c_host.to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return ptr::null_mut(),
        };

        let req_bytes = std::slice::from_raw_parts(request, request_len).to_vec();

        let res = rt.block_on(async move {
            let addr = format!("{}:{}", host_str, port);
            let mut stream = tokio::net::TcpStream::connect(addr).await?;
            
            stream.write_all(&req_bytes).await?;
            
            let mut resp = Vec::new();
            stream.read_to_end(&mut resp).await?;
            
            Ok::<Vec<u8>, std::io::Error>(resp)
        });

        match res {
            Ok(bytes) => {
                let buf = AquilaBuffer { data: bytes };
                Box::into_raw(Box::new(buf))
            },
            Err(_) => ptr::null_mut(),
        }
    });
    result.unwrap_or(ptr::null_mut())
}

// -- Buffer Access --

#[no_mangle]
pub unsafe extern "C" fn aquila_buffer_data(buffer: *mut AquilaBuffer) -> *const u8 {
    if buffer.is_null() { return ptr::null(); }
    (*buffer).data.as_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn aquila_buffer_len(buffer: *mut AquilaBuffer) -> usize {
    if buffer.is_null() { return 0; }
    (*buffer).data.len()
}

#[no_mangle]
pub unsafe extern "C" fn aquila_buffer_destroy(buffer: *mut AquilaBuffer) {
    if !buffer.is_null() {
        drop(Box::from_raw(buffer));
    }
}
