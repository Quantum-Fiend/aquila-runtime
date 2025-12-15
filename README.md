# Aquila — Safe Native Runtime for Swift

Aquila is a production-grade native runtime connecting Swift applications to a Rust execution core. It allows Swift to perform system-critical operations (task scheduling, I/O) with the safety and performance of Rust.

## Features

- **Strict FFI Boundary**: Opaque handles ensure Swift never touches raw pointers.
- **Async/Await Support**: seamless integration with Swift's structured concurrency using `CheckedContinuation`.
- **Error Handling**: Panic-safe Rust FFI with thread-local error propagation.
- **Production Ready**: Includes tests, CI configuration, and explicit resource lifecycle management.


## Architecture

```mermaid
graph TD
    subgraph Swift ["Swift Control Plane"]
        API[Aquila Public API]
        Actor[Actor Isolation]
        Wrap[Swift Wrapper (Unmanaged)]
    end

    subgraph C_ABI ["Explicit C Bridge"]
        FFI[extern "C" Functions]
        Opaque[Opaque Handles]
    end

    subgraph Rust ["Rust Execution Core"]
        Runtime[Tokio Runtime]
        Pool[Worker Thread Pool]
        Resource[Resource Map]
    end

    API --> Actor
    Actor --> Wrap
    Wrap -- "Calls" --> FFI
    FFI -- "Unwraps" --> Opaque
    Opaque --> Runtime
    Runtime --> Pool
    Pool -- "Executes" --> Resource
```

1.  **Swift API (`Aquila`)**: Public-facing Actor and async methods.
2.  **C Bridge (`CAquila`)**: Minimal C header defining the opaque ABI.
3.  **Rust Core (`aquila-core`)**: Tokio-based runtime managing threads and resources.

## Quick Start

### Prerequisites
- Rust (Cargo)
- Swift 5.9+

### Build
**Windows (PowerShell)**:
```powershell
./build.ps1
```

**macOS / Linux**:
```bash
cd aquila-core && cargo build --release
cd ../aquila-swift && swift build
```

## Usage

```swift
import Aquila

let runtime = AquilaRuntime()

// Offload work to Rust thread pool
let task = runtime.submit {
    print("Running in Rust!")
}

// Await non-blocking
await task.value()
```

## License

MIT License. See `LICENSE` for details.
