[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex, Condvar};

    #[test]
    fn test_runtime_creation_destruction() {
        let rt_ptr = aquila_runtime_create();
        assert!(!rt_ptr.is_null());
        unsafe { aquila_runtime_destroy(rt_ptr) };
    }

    extern "C" fn dummy_task(_ctx: *mut c_void) {}

    #[test]
    fn test_task_submission() {
        let rt_ptr = aquila_runtime_create();
        unsafe {
            let task = aquila_task_submit(rt_ptr, dummy_task, std::ptr::null_mut());
            assert!(!task.is_null());
            aquila_task_wait(task);
            aquila_task_destroy(task);
            aquila_runtime_destroy(rt_ptr);
        }
    }
}
