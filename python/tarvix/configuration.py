"""TARVIX Configuration — Environment-based configuration."""

from __future__ import annotations

import os
from typing import Any


class Settings:
    """Application settings loaded from environment variables.

    Example:

        from tarvix import Settings

        settings = Settings()
        database_url = settings.database_url
    """

    def __init__(self, **overrides: Any) -> None:
        self.debug: bool = os.getenv("TARVIX_DEBUG", "false").lower() == "true"
        self.host: str = os.getenv("TARVIX_HOST", "0.0.0.0")
        self.port: int = int(os.getenv("TARVIX_PORT", "8000"))
        self.database_url: str = os.getenv("TARVIX_DATABASE_URL", "")
        self.secret_key: str = os.getenv("TARVIX_SECRET_KEY", "")
        self.title: str = os.getenv("TARVIX_TITLE", "TARVIX Application")
        self.version: str = os.getenv("TARVIX_VERSION", "0.1.0")
        self.__dict__.update(overrides)


__all__ = ["Settings"]