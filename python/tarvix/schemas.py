"""TARVIX Schemas — Pydantic-inspired schema validation."""

from __future__ import annotations

from typing import Any


class Schema:
    """Base class for request/response validation schemas.

    Example:

        class CreateUser(Schema):
            name: str
            email: str
            age: int
    """

    def __init__(self, **kwargs: Any) -> None:
        for key, value in kwargs.items():
            setattr(self, key, value)

    def model_dump(self) -> dict[str, Any]:
        """Serialize the schema to a dict."""
        return {
            k: v
            for k, v in self.__dict__.items()
            if not k.startswith("_")
        }


__all__ = ["Schema"]