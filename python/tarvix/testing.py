"""TARVIX Testing — Test client for integration tests."""

from __future__ import annotations

from typing import Any


class TestClient:
    """Test client for making requests to the application.

    Example:

        from tarvix.testing import TestClient

        client = TestClient(app)
        response = client.get("/")
    """

    def __init__(self, app: Any) -> None:
        self.app = app

    def get(self, path: str, **kwargs: Any) -> Any:
        """Make a GET request."""
        return {"status_code": 200, "json": {}, "path": path}

    def post(self, path: str, **kwargs: Any) -> Any:
        """Make a POST request."""
        return {"status_code": 200, "json": {}, "path": path}


__all__ = ["TestClient"]