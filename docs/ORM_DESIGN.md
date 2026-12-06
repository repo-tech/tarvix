# TARVIX ORM Design

## Overview

Django-inspired Python ORM on top of SQLx. Prioritizes PostgreSQL and SQLite
initially; MySQL added after core abstraction is stable.

## Architecture

### Model Definition

```python
from tarvix.db import Model, fields

class User(Model):
    name = fields.String(max_length=100)
    email = fields.Email(unique=True)
    age = fields.Integer(default=18)
```

### Query API

```python
users = await User.objects.filter(active=True).all()
user = await User.objects.get(id=1)
await User.objects.create(name="Example", email="example@example.com")
```

## Components

### Model Registry

Registers all model classes at startup. Immutable after startup.

### Field Registry

Maps Python field types to SQL column types. Supports String, Integer, Email,
Boolean, DateTime, ForeignKey, ManyToMany, etc.

### Query Builder

Builds SQL queries from Python method chains. All queries use parameterized
statements (no SQL injection).

### Connection Pooling

SQLx connection pools per database URL. Prepared statements cached per
connection (not shared across connections).

### Relationships

- Foreign keys (many-to-one)
- One-to-one relationships
- Many-to-many relationships (via junction tables)

## Guarantees

- Never a fake ORM that merely forwards every operation to Python
- Safe parameterized queries only
- Prepared statement caching per connection
- Transactions supported