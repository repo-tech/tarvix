"""TARVIX Auth — Authentication and authorization guards."""

from __future__ import annotations

from typing import Any, Callable


class AuthGuard:
    """Authentication guard decorator.

    Example:

        from tarvix import AuthGuard

        @AuthGuard()
        async def protected_endpoint():
            ...
    """

    def __call__(self, func: Callable) -> Callable:
        func._tarvix_auth_guard = True  # type: ignore[attr-defined]
        return func


class RequireRole:
    """Role-based authorization decorator.

    Example:

        from tarvix import RequireRole

        @RequireRole("admin")
        async def admin_endpoint():
            ...
    """

    def __init__(self, role: str) -> None:
        self.role = role

    def __call__(self, func: Callable) -> Callable:
        func._tarvix_required_role = self.role  # type: ignore[attr-defined]
        return func


__all__ = ["AuthGuard", "RequireRole"]