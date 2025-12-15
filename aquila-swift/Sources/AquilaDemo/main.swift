import Aquila
import Foundation

// Just a simple demo of the new async capabilities
print("[Swift] Aquila Production Demo")

func run() async {
    let rt = AquilaRuntime()
    
    print("[1] Submitting task...")
    let task = rt.submit {
        print("    [Rust] Heavy calculation...")
        Thread.sleep(forTimeInterval: 0.5)
    }
    
    print("[2] Awaiting result asynchronously...")
    await task.value()
    print("[3] Task complete.")
}

let sema = DispatchSemaphore(value: 0)
Task {
    await run()
    sema.signal()
}
sema.wait()
