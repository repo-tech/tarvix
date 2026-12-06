# TARVIX Implementation Roadmap

## Phase 0 — Architecture Audit and Design (COMPLETE)

- Researched existing Rust libraries (PyO3, Maturin, Tokio, Hyper, Axum, Matchit, SQLx, Argon2, Serde, Clap, Tracing, Governor, Notify)
- Defined runtime ownership (Tokio multi-threaded, GIL only for Python handlers)
- Designed Tokio/Python bridge (PyO3 0.30, bounded channels)
- Defined Python object ownership (Arc for shared, GIL for access)
- Defined crate boundaries (18 crates with clean dependency direction)
- Defined model metadata (ORM on top of SQLx)
- Defined schema representation (interpreter-based, not code generation)
- Defined dependency injection (singleton, request-scoped, transient)
- Defined error handling (thiserror + anyhow at boundaries)
- Defined cancellation (Tokio cancellation + broadcast shutdown)
- Defined testing strategy (Rust tests + pytest + integration suites)
- Defined packaging strategy (Maturin + wheels)
- Produced architecture decision records (this document set)

## Phase 1 — MVP (Next)

Goal: A functional Python-first application served by a Rust-native engine.

### Implementation
- [x] Rust HTTP runtime (tokio + hyper)
- [x] PyO3 bridge (pyo3 0.30)
- [x] Python decorators (@app.get, @app.post, etc.)
- [x] Route registry (HashMap-based, matchit planned for Phase 2)
- [ ] Async Python handler integration
- [x] JSON parsing and serialization (serde_json)
- [x] Basic validation (schema interpreter)
- [x] Basic SQLx integration (PostgreSQL)
- [x] Basic ORM (Model trait)
- [x] Basic dependency injection (Container with scopes)
- [x] JWT authentication (stub)
- [x] Argon2 password hashing
- [x] CLI (clap-based)
- [ ] Integration tests
- [ ] Benchmark baseline

### Acceptance
A developer can create, run and test a basic database-backed Python application without writing Rust.

## Phase 2 — Alpha

- Advanced ORM (relationships, queries)
- Migration engine (schema diff, generation)
- Advanced validation (code generation after benchmarking)
- Module architecture (providers and scopes)
- Guards and interceptors
- Sessions and permissions
- Background jobs (Tokio workers + MPSC)
- Initial Admin UI (React + TypeScript)
- Caching
- WebSockets

## Phase 3 — Beta

- Durable background jobs (PostgreSQL-backed queues)
- Production observability (tracing, metrics)
- OpenAPI generation
- Advanced database features
- Plugin system
- Deployment tooling
- Performance tuning
- Security review
- Cross-platform packaging
- Stress testing
- Migration compatibility tests

## Phase 4 — V1.0

- Stable APIs
- Documented Python compatibility
- Stable migration format
- Security audit
- Reliable wheels
- Complete documentation
- Comprehensive tests
- Performance regression CI
- Upgrade and deployment guides
- Published benchmarks