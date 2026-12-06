"""TARVIX Dependencies — FastAPI-style dependency injection."""

from __future__ import annotations

from typing import Any, Callable


class Depends:
    """FastAPI-style dependency marker.

    Example:

        from tarvix import Depends

        async def get_current_user(token: str = Depends(...)):
            ...
    """

    def __init__(self, dependency: Callable[..., Any] | None = None) -> None:
        self.dependency = dependency


__all__ = ["Depends"]