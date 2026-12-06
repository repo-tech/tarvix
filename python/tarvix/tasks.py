"""TARVIX Tasks — Background task engine."""

from __future__ import annotations

from typing import Any, Callable


class task:
    """Background task decorator.

    Example:

        from tarvix import task

        @app.task
        async def send_email(user_id: int):
            ...

        await send_email.delay(user_id=10)
    """

    def __init__(self, func: Callable) -> None:
        self.func = func

    async def delay(self, *args: Any, **kwargs: Any) -> Any:
        """Enqueue the task for background execution."""
        return await self.func(*args, **kwargs)

    async def __call__(self, *args: Any, **kwargs: Any) -> Any:
        return await self.func(*args, **kwargs)


__all__ = ["task"]