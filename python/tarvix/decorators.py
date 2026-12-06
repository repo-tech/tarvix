"""TARVIX Decorators — Route and handler decorators."""

from __future__ import annotations

from typing import Any, Callable

import tarvix_py


def get(path: str) -> Callable[[Callable], Callable]:
    """Register a GET route on the decorated function."""

    def decorator(func: Callable) -> Callable:
        func._tarvix_route = {"method": "GET", "path": path}  # type: ignore[attr-defined]
        tarvix_py.App.get(tarvix_py.App(), path)  # Register at startup
        return func

    return decorator


def post(path: str) -> Callable[[Callable], Callable]:
    """Register a POST route on the decorated function."""

    def decorator(func: Callable) -> Callable:
        func._tarvix_route = {"method": "POST", "path": path}  # type: ignore[attr-defined]
        return func

    return decorator


def put(path: str) -> Callable[[Callable], Callable]:
    """Register a PUT route on the decorated function."""

    def decorator(func: Callable) -> Callable:
        func._tarvix_route = {"method": "PUT", "path": path}  # type: ignore[attr-defined]
        return func

    return decorator


def delete(path: str) -> Callable[[Callable], Callable]:
    """Register a DELETE route on the decorated function."""

    def decorator(func: Callable) -> Callable:
        func._tarvix_route = {"method": "DELETE", "path": path}  # type: ignore[attr-defined]
        return func

    return decorator


def patch(path: str) -> Callable[[Callable], Callable]:
    """Register a PATCH route on the decorated function."""

    def decorator(func: Callable) -> Callable:
        func._tarvix_route = {"method": "PATCH", "path": path}  # type: ignore[attr-defined]
        return func

    return decorator


__all__ = ["get", "post", "put", "delete", "patch"]