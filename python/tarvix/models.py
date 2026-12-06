"""TARVIX Models — Django-inspired ORM models."""

from __future__ import annotations

from typing import Any


class Model:
    """Base class for TARVIX ORM models.

    Example:

        from tarvix.db import Model, fields

        class User(Model):
            name = fields.String(max_length=100)
            email = fields.Email(unique=True)
            age = fields.Integer(default=18)

    Query API:

        users = await User.objects.filter(active=True).all()
        user = await User.objects.get(id=1)
        await User.objects.create(name="Example", email="example@example.com")
    """

    objects: Any = None  # Set by ORM metaclass at startup

    def __init__(self, **kwargs: Any) -> None:
        for key, value in kwargs.items():
            setattr(self, key, value)

    async def save(self) -> None:
        """Save the model instance to the database."""
        if self.objects is not None:
            await self.objects.save(self)

    async def delete(self) -> None:
        """Delete the model instance from the database."""
        if self.objects is not None:
            await self.objects.delete(self)


__all__ = ["Model"]