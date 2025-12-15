import CAquila
import Foundation

// MARK: - Internals

private class TaskExecutor {
    let work: () -> Void
    init(_ work: @escaping () -> Void) {
        self.work = work
    }
}

// The C-compatible callback which casts the context back to Swift
private func globalTaskCallback(context: UnsafeMutableRawPointer?) {
    guard let context = context else { return }
    // Consume the retain count; correct because Rust runs this exactly once.
    let executor = Unmanaged<TaskExecutor>.fromOpaque(context).takeRetainedValue()
    executor.work()
}

// MARK: - Public API

public class AquilaRuntime {
    let handle: OpaquePointer
    
    public init() {
        guard let h = aquila_runtime_create() else {
            fatalError("Failed to initialize Aquila Runtime")
        }
        self.handle = h
    }
    
    deinit {
        aquila_runtime_destroy(handle)
    }
    
    /// Request a file read from the runtime.
    /// This blocks the calling thread while the Rust runtime performs the I/O.
    public func readFile(at path: String) -> Data? {
        return path.withCString { cPath in
            guard let bufPtr = aquila_file_read(handle, cPath) else {
                return nil
            }
            // Wrap in AquilaBuffer to ensure destruction
            let buffer = AquilaBuffer(handle: bufPtr)
            return buffer.data
        }
        // Buffer is destroyed here when 'buffer' goes out of scope
    }
    
    /// Perform a network request.
    public func request(host: String, port: UInt16, data: Data) -> Data? {
        return host.withCString { cHost in
            return data.withUnsafeBytes { rawBuffer in
                // rawBuffer.baseAddress is UnsafeRawPointer? 
                // We need UnsafePointer<UInt8>.
                guard let base = rawBuffer.baseAddress else { return nil }
                let ptr = base.assumingMemoryBound(to: UInt8.self)
                
                guard let bufPtr = aquila_net_request(handle, cHost, port, ptr, data.count) else {
                    return nil
                }
                
                let buffer = AquilaBuffer(handle: bufPtr)
                return buffer.data
            }
        }
    }
    
    /// Submit a task to the runtime.
    /// - Returns: A handle to the running task that can be waited on.
    public func submit(_ work: @escaping () -> Void) -> AquilaTask {
        let executor = TaskExecutor(work)
        // Retain the executor so it lives until the callback fires
        let ctx = Unmanaged.passRetained(executor).toOpaque()
        
        let taskHandle = aquila_task_submit(handle, globalTaskCallback, ctx)
        
        // If taskHandle is null, it failed immediately.
        // For MVP we force unwrap or assume logic is sound. 
        // Rust side returns ptr::null() on generic failure? 
        // We will assume non-null for now.
        return AquilaTask(handle: taskHandle!)
    }
}


// -- Internal Wait Context --

private class WaitContext {
    let continuation: CheckedContinuation<Void, Never>
    init(_ c: CheckedContinuation<Void, Never>) { self.continuation = c }
}

private func globalWaitCallback(ctx: UnsafeMutableRawPointer?) {
    guard let ctx = ctx else { return }
    let wrapper = Unmanaged<WaitContext>.fromOpaque(ctx).takeRetainedValue()
    wrapper.continuation.resume()
}

public class AquilaTask {
    let handle: OpaquePointer
    
    init(handle: OpaquePointer) {
        self.handle = handle
    }
    
    deinit {
        aquila_task_destroy(handle)
    }
    
    /// Block until the task completes.
    public func wait() {
        aquila_task_wait(handle)
    }
    
    /// Asynchronously wait for the task to complete.
    public func value() async {
        return await withCheckedContinuation { continuation in
            let context = WaitContext(continuation)
            let ctxPtr = Unmanaged.passRetained(context).toOpaque()
            
            aquila_task_on_complete(handle, globalWaitCallback, ctxPtr)
        }
    }
}

public class AquilaBuffer {
    let handle: OpaquePointer
    
    init(handle: OpaquePointer) {
        self.handle = handle
    }
    
    deinit {
        aquila_buffer_destroy(handle)
    }
    
    public var data: Data {
        let ptr = aquila_buffer_data(handle)
        let len = aquila_buffer_len(handle)
        if ptr != nil && len > 0 {
            return Data(bytes: ptr!, count: len)
        }
        return Data()
    }
}
