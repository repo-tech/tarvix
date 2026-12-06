"""TARVIX Fields — ORM field definitions."""

from __future__ import annotations

from typing import Any


class Field:
    """Base field class for ORM models."""

    def __init__(
        self,
        *,
        null: bool = False,
        default: Any = None,
        unique: bool = False,
        index: bool = False,
    ) -> None:
        self.null = null
        self.default = default
        self.unique = unique
        self.index = index


class String(Field):
    """String field with optional max length."""

    def __init__(
        self,
        max_length: int = 255,
        *,
        null: bool = False,
        default: Any = None,
        unique: bool = False,
        index: bool = False,
    ) -> None:
        super().__init__(null=null, default=default, unique=unique, index=index)
        self.max_length = max_length


class Integer(Field):
    """Integer field."""

    def __init__(
        self,
        *,
        null: bool = False,
        default: Any = None,
        unique: bool = False,
        index: bool = False,
    ) -> None:
        super().__init__(null=null, default=default, unique=unique, index=index)


class Email(String):
    """Email field (subclass of String)."""

    def __init__(
        self,
        max_length: int = 255,
        *,
        null: bool = False,
        default: Any = None,
        unique: bool = False,
        index: bool = False,
    ) -> None:
        super().__init__(
            max_length=max_length,
            null=null,
            default=default,
            unique=unique,
            index=index,
        )


class Boolean(Field):
    """Boolean field."""

    def __init__(
        self,
        *,
        null: bool = False,
        default: Any = None,
        unique: bool = False,
        index: bool = False,
    ) -> None:
        super().__init__(null=null, default=default, unique=unique, index=index)


__all__ = ["Field", "String", "Integer", "Email", "Boolean"]