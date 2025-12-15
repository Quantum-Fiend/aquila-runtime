use tokio::runtime::{Builder, Runtime};
use tokio::task::JoinHandle;

pub struct AquilaRuntime {
    rt: Runtime,
}

impl AquilaRuntime {
    pub fn new() -> Result<Self, std::io::Error> {
        let rt = Builder::new_multi_thread()
            .enable_all()
            // In a real prod environment, config this
            .worker_threads(4)
            .thread_name("aquila-worker")
            .build()?;
        Ok(Self { rt })
    }

    pub fn handle(&self) -> &tokio::runtime::Handle {
        self.rt.handle()
    }
    
    // Helper to block if we need to destroy or something
    pub fn block_on<F: std::future::Future>(&self, future: F) -> F::Output {
        self.rt.block_on(future)
    }
}

pub struct AquilaTask {
    pub handle: Option<JoinHandle<()>>,
}

pub struct AquilaBuffer {
    pub data: Vec<u8>,
}
