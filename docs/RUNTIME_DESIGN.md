# TARVIX Runtime Design

## Tokio Runtime

TARVIX uses Tokio's multi-threaded runtime as the foundation for all async
I/O. The runtime is configured at startup with:

- Worker threads: `available_parallelism()` (default: CPU core count)
- Max connections: 10,000
- Request body limit: 16 MB
- Keep-alive: 75 seconds
- Read/write timeouts: 30 seconds

## Runtime Components

### `tarvix-runtime::Runtime`

Wraps `tokio::runtime::Runtime` and provides:

- `spawn()` for spawning async tasks
- `block_on()` for synchronous entry points
- Configuration access

### `tarvix-runtime::WorkerPool`

Round-robin dispatched worker pool with bounded MPSC channels:

- Each worker has its own channel
- Tasks are `Box<dyn FnOnce() + Send + 'static>`
- Round-robin submission with full-channel error handling

### `tarvix-runtime::ShutdownCoordinator`

Broadcast-based shutdown coordination:

- `ShutdownSender` triggers shutdown
- `ShutdownSignal::wait()` awaits shutdown
- Components register for shutdown notification

## Python Bridge Runtime Model

The Python GIL is managed as follows:

1. **Runtime startup**: Tokio runtime starts without the GIL
2. **Request handling**: Rust-native middleware and routing run without the GIL
3. **Python handler invocation**: GIL acquired only when calling Python code
4. **Result marshaling**: Python return values converted to Rust-native data
5. **GIL released**: After handler completes and result is marshaled

No claim is made that ordinary CPython business logic becomes native Rust.
Python handlers always execute under the GIL.

## Cancellation

All async operations are cancellation-aware. Tokio tasks can be cancelled
gracefully. Shutdown coordination uses broadcast channels to notify all
components.