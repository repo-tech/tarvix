"""TARVIX Providers — Dependency injection providers."""

from __future__ import annotations

from typing import Any, Literal, Type


Scope = Literal["singleton", "request_scoped", "transient"]


class Injectable:
    """Class decorator for dependency injection providers.

    Example:

        from tarvix import Injectable

        @Injectable(scope="singleton")
        class UserService:
            ...
    """

    def __init__(self, scope: Scope = "singleton") -> None:
        self.scope = scope

    def __call__(self, cls: Type[Any]) -> Type[Any]:
        cls._tarvix_injectable = {  # type: ignore[attr-defined]
            "scope": self.scope,
        }
        return cls


__all__ = ["Injectable", "Scope"]