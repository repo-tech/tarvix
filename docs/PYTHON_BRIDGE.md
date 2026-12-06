# TARVIX Python Bridge Design

## PyO3 Integration

The `tarvix-python` crate provides PyO3 bindings that connect Python application
code to the Rust execution engine. Uses `pyo3` 0.30 with `extension-module`
feature.

## Module Initialization

```rust
#[pymodule]
fn tarvix_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<App>()?;
    Ok(())
}
```

## Application Class

The `App` class is exposed to Python via `#[pyclass]`:

```python
from tarvix import Tarvix

app = Tarvix(title="My App", version="1.0.0")

@app.get("/")
async def home():
    return {"message": "Hello"}
```

## Startup Compilation

At application startup:

1. Python modules are imported
2. Decorators are discovered (`@app.get`, `@Controller`, `@Module`, etc.)
3. Python signatures are inspected
4. Type annotations are resolved
5. Models and relationships are discovered
6. Dependency graph is built
7. Validation schemas are compiled
8. Routes are registered in the Rust router
9. Middleware chains are compiled
10. Authorization metadata is compiled
11. SQL templates are cached
12. Database pools are initialized
13. Application registry is frozen
14. Server starts

## GIL Policy

- **Native Rust infrastructure** executes independently of the Python GIL
- **Python callbacks** only happen when actual application Python code needs to execute
- **No zero-GIL claims** for arbitrary Python execution
- Native execution time is explicitly distinguished from Python handler execution time

## Runtime Attachment

PyO3 interpreter attachment/detachment APIs are used for managing the Python
interpreter lifecycle. Dedicated Python execution threads may be used for
isolating Python execution from the Tokio runtime.