# TARVIX Master Architecture

## Overview

TARVIX is a Rust-powered, Python-first web framework. Python is the primary
application development language; Rust is the primary framework execution and
infrastructure language.

## Design Principles

1. **Python first**: Developers write ordinary, clean, idiomatic Python.
2. **Rust-native execution**: HTTP parsing, routing, validation, serialization,
   SQL generation, and database operations run in Rust.
3. **Minimize FFI crossings**: Avoid unnecessary Python-Rust boundary crossings.
4. **No Python for Rust-native operations**: Never invoke Python for operations
   that can be executed entirely by the Rust engine.
5. **Startup compilation**: Inspect Python declarations at startup; compile into
   reusable Rust execution metadata.
6. **Immutable registries**: Application registry is frozen after startup.
7. **No per-request reflection**: Avoid repeated schema construction at runtime.
8. **Async, bounded, cancellation-aware**: Use Tokio with bounded channels.
9. **Zero-copy buffers**: Use `Bytes`/`BytesMut` where ownership permits.
10. **Python semantics preserved**: Never compromise Python semantics for performance.
11. **No unnecessary unsafe**: Unsafe Rust requires documented justification.
12. **No zero-GIL claims**: Ordinary CPython business logic remains under the GIL.

## Crate Dependency Graph

```
tarvix-core  (foundation: errors, types, traits, registry)
    ↑
tarvix-router  (HTTP route matching)
tarvix-runtime  (Tokio runtime, worker pools, shutdown)
tarvix-schema  (schema representation)
tarvix-validation  (schema interpreter)
tarvix-serialization  (response serialization)
tarvix-di  (dependency injection container)
tarvix-database  (SQLx connection pooling)
tarvix-orm  (Django-inspired ORM)
tarvix-migrations  (schema diff and migration generation)
tarvix-security  (Argon2 password hashing)
tarvix-auth  (JWT, sessions, auth guards)
tarvix-tasks  (background task engine)
tarvix-cache  (in-memory cache with TTL)
tarvix-admin  (admin panel backend)
tarvix-cli  (command-line interface)
tarvix-macros  (procedural macros)
tarvix-python  (PyO3 bridge - depends on all above)
```

Dependency direction: The Rust core must not depend on Python application-layer
implementation details. `tarvix-python` is the top leaf that depends on all
other crates.

## Runtime Model

- **Tokio multi-threaded runtime** for all async I/O.
- **Python GIL** is only acquired when executing actual Python handler code.
- **Rust-native middleware** runs entirely outside the GIL.
- **Bounded MPSC channels** for Python↔Rust communication.
- **Graceful shutdown** coordinated via broadcast channels.

## Python Developer Experience

```python
from tarvix import Tarvix

app = Tarvix(title="My App", version="1.0.0")

@app.get("/")
async def home():
    return {"message": "Hello from Tarvix"}
```

Decorators inspect Python annotations at startup; route metadata is compiled
into Rust structures before the server starts.

## Roadmap Status

**Phase 0** (current): Architecture audit and design — complete.
**Phase 1** (MVP): Rust HTTP runtime, PyO3 bridge, decorators, route registry,
async Python handler integration, JSON parsing/serialization, basic validation,
SQLx integration, basic ORM, basic DI, JWT, Argon2, CLI.