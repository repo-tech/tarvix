"""TARVIX Admin — Integrated admin panel."""

from __future__ import annotations

from typing import Any


class Admin:
    """Admin panel registration.

    Example:

        from tarvix.admin import Admin

        admin = Admin(app)
        admin.register(User)
    """

    def __init__(self, app: Any) -> None:
        self.app = app
        self._models: list[Any] = []

    def register(self, model: Any) -> None:
        """Register a model for admin CRUD."""
        self._models.append(model)


__all__ = ["Admin"]