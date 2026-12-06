# TARVIX Execution Graph Compiler

## Overview

A dedicated subsystem that compiles Python application declarations into Rust
execution metadata at startup.

## Startup Pipeline

1. Import application modules
2. Discover decorators (`@app.get`, `@Controller`, `@Module`, `@Injectable`)
3. Inspect Python signatures
4. Resolve type annotations
5. Discover models
6. Discover relationships
7. Build dependency graph
8. Compile validation schemas
9. Register routes
10. Compile middleware chains
11. Compile authorization metadata
12. Prepare query templates
13. Initialize database pools
14. Freeze the application registry
15. Start the server

## Rust Representation

```rust
struct ExecutionPlan {
    route_id: RouteId,
    schema_id: Option<SchemaId>,
    middleware_chain: Vec<MiddlewareId>,
    auth_policy: Option<AuthPolicyId>,
    handler_id: HandlerId,
    response_schema: Option<SchemaId>,
}
```

## Key Properties

- **Immutable registry**: After startup, the registry is frozen
- **No per-request reflection**: All metadata compiled at startup
- **No AST required for runtime registration**: Python runtime introspection is authoritative
- **SQL templates cached**: Prepared statements per connection (not shared)
- **Python introspection authoritative**: AST scanning is optional offline optimization