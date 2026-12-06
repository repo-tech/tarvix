"""TARVIX — Rust-powered, Python-first web framework.

Write Python. Run on Rust. Build Everything.
"""

from tarvix.application import Tarvix
from tarvix.decorators import get, post, put, delete, patch
from tarvix.controllers import Controller, Get, Post, Put, Delete, Patch
from tarvix.modules import Module
from tarvix.providers import Injectable
from tarvix.dependencies import Depends
from tarvix.models import Model
from tarvix.fields import String, Integer, Email, Boolean
from tarvix.schemas import Schema
from tarvix.auth import AuthGuard, RequireRole
from tarvix.tasks import task
from tarvix.admin import Admin
from tarvix.testing import TestClient
from tarvix.configuration import Settings

__version__ = "0.1.0-alpha"

__all__ = [
    "Tarvix",
    "get",
    "post",
    "put",
    "delete",
    "patch",
    "Controller",
    "Get",
    "Post",
    "Put",
    "Delete",
    "Patch",
    "Module",
    "Injectable",
    "Depends",
    "Model",
    "String",
    "Integer",
    "Email",
    "Boolean",
    "Schema",
    "AuthGuard",
    "RequireRole",
    "task",
    "Admin",
    "TestClient",
    "Settings",
]