"""TARVIX Application — Main application class exposed to Python."""

from __future__ import annotations

from typing import Any, Callable, Dict, List, Optional

import tarvix_py  # PyO3 native module


class Tarvix:
    """Main TARVIX application instance.

    Example:

        from tarvix import Tarvix

        app = Tarvix(title="My Application", version="1.0.0")

        @app.get("/")
        async def home():
            return {"message": "Hello from Tarvix"}
    """

    def __init__(self, title: str = "TARVIX Application", version: str = "0.1.0") -> None:
        self.title = title
        self.version = version
        self._native_app = tarvix_py.App.new(title, version)
        self._routes: Dict[str, Dict[str, Callable]] = {}

    def get(self, path: str) -> Callable[[Callable], Callable]:
        """Register a GET route handler."""

        def decorator(func: Callable) -> Callable:
            self._routes.setdefault(path, {})["GET"] = func
            self._native_app.get(path)
            return func

        return decorator

    def post(self, path: str) -> Callable[[Callable], Callable]:
        """Register a POST route handler."""

        def decorator(func: Callable) -> Callable:
            self._routes.setdefault(path, {})["POST"] = func
            return func

        return decorator

    def put(self, path: str) -> Callable[[Callable], Callable]:
        """Register a PUT route handler."""

        def decorator(func: Callable) -> Callable:
            self._routes.setdefault(path, {})["PUT"] = func
            return func

        return decorator

    def delete(self, path: str) -> Callable[[Callable], Callable]:
        """Register a DELETE route handler."""

        def decorator(func: Callable) -> Callable:
            self._routes.setdefault(path, {})["DELETE"] = func
            return func

        return decorator

    def patch(self, path: str) -> Callable[[Callable], Callable]:
        """Register a PATCH route handler."""

        def decorator(func: Callable) -> Callable:
            self._routes.setdefault(path, {})["PATCH"] = func
            return func

        return decorator

    def task(self, func: Callable) -> Callable:
        """Register a background task."""

        async def delay(*args: Any, **kwargs: Any) -> Any:
            return await func(*args, **kwargs)

        func.delay = delay  # type: ignore[attr-defined]
        return func

    def run(self, host: str = "0.0.0.0", port: int = 8000) -> None:
        """Start the TARVIX server."""
        import tarvix_py

        tarvix_py.start_server()
        print(f"TARVIX server running on {host}:{port}")


__all__ = ["Tarvix"]