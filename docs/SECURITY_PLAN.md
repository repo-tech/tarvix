# TARVIX Security Plan

## Cryptographic Primitives

- **Password hashing**: Argon2id (via `argon2` 0.6 crate)
- **JWT**: Maintained Rust JWT implementation
- **No custom cryptographic algorithms**: Never invent crypto

## Security Features

- JWT access and refresh tokens
- Sessions with secure cookies
- Password reset and email verification
- Role-based access control (RBAC)
- Permissions and authorization policies
- Authentication guards
- CORS, CSRF protection
- Rate limiting (via `governor`)
- API keys
- Audit logs

## Enforcement

- All authorization decisions enforced server-side
- Frontend permissions never trusted
- Admin operations authorized in Rust
- Safe parameterized queries (no SQL injection)