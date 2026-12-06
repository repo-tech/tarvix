# TARVIX Performance Plan

## Benchmarking Methodology

- Use TechEmpower methodology for comparison
- Equivalent hardware, database settings, payloads, and concurrency
- Measure: RPS, P50/P95/P99 latency, CPU, memory, allocations per request
- Measure: FFI crossings, GIL acquisition time, Python handler time, DB wait time
- Establish native Axum as the Rust performance reference

## Benchmark Suites

### Native Rust Benchmarks
- Plaintext, JSON, routing, static responses
- Database queries, serialization, middleware overhead

### Python Framework Benchmarks
- Equivalent FastAPI, Flask, Django, Tarvix applications
- Native Axum baseline

## Performance Targets

- Native Rust paths optimized toward Axum reference
- No compromise on Python semantics for performance
- All claims verified against actual command output
- No unverified performance claims published