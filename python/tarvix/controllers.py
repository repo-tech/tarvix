"""TARVIX Controllers — NestJS-inspired controller decorators."""

from __future__ import annotations

from typing import Any, Callable, Type


class Controller:
    """Class decorator for NestJS-style controllers.

    Example:

        from tarvix import Controller, Get, Post

        @Controller("/users")
        class UserController:

            def __init__(self, service: UserService):
                self.service = service

            @Get("/")
            async def list_users(self):
                return await self.service.get_all()
    """

    def __init__(self, path: str) -> None:
        self.path = path

    def __call__(self, cls: Type[Any]) -> Type[Any]:
        cls._tarvix_controller_path = self.path  # type: ignore[attr-defined]
        return cls


class Get:
    """Method decorator for GET routes within a controller."""

    def __init__(self, path: str = "/") -> None:
        self.path = path

    def __call__(self, func: Callable) -> Callable:
        func._tarvix_route = {"method": "GET", "path": self.path}  # type: ignore[attr-defined]
        return func


class Post:
    """Method decorator for POST routes within a controller."""

    def __init__(self, path: str = "/") -> None:
        self.path = path

    def __call__(self, func: Callable) -> Callable:
        func._tarvix_route = {"method": "POST", "path": self.path}  # type: ignore[attr-defined]
        return func


class Put:
    """Method decorator for PUT routes within a controller."""

    def __init__(self, path: str = "/") -> None:
        self.path = path

    def __call__(self, func: Callable) -> Callable:
        func._tarvix_route = {"method": "PUT", "path": self.path}  # type: ignore[attr-defined]
        return func


class Delete:
    """Method decorator for DELETE routes within a controller."""

    def __init__(self, path: str = "/") -> None:
        self.path = path

    def __call__(self, func: Callable) -> Callable:
        func._tarvix_route = {"method": "DELETE", "path": self.path}  # type: ignore[attr-defined]
        return func


class Patch:
    """Method decorator for PATCH routes within a controller."""

    def __init__(self, path: str = "/") -> None:
        self.path = path

    def __call__(self, func: Callable) -> Callable:
        func._tarvix_route = {"method": "PATCH", "path": self.path}  # type: ignore[attr-defined]
        return func


__all__ = ["Controller", "Get", "Post", "Put", "Delete", "Patch"]