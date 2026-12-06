"""TARVIX Modules — NestJS-inspired module architecture."""

from __future__ import annotations

from typing import Any, List, Type


class Module:
    """Class decorator for NestJS-style modules.

    Example:

        from tarvix import Module

        @Module(
            controllers=[UserController],
            providers=[UserService],
            imports=[DatabaseModule]
        )
        class UserModule:
            pass
    """

    def __init__(
        self,
        controllers: List[Type[Any]] | None = None,
        providers: List[Type[Any]] | None = None,
        imports: List[Type[Any]] | None = None,
        exports: List[Type[Any]] | None = None,
    ) -> None:
        self.controllers = controllers or []
        self.providers = providers or []
        self.imports = imports or []
        self.exports = exports or []

    def __call__(self, cls: Type[Any]) -> Type[Any]:
        cls._tarvix_module = {  # type: ignore[attr-defined]
            "controllers": self.controllers,
            "providers": self.providers,
            "imports": self.imports,
            "exports": self.exports,
        }
        return cls


__all__ = ["Module"]