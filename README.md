# Notes API (Rust + Actix Web)

A minimal notes REST API built with Rust and Actix Web. This project includes:
- CRUD endpoints for notes (in-memory by default)
- Optional DB support (Postgres or SQLite) via `sqlx::any::AnyPool`
- Simple authentication endpoints (register/login) using Argon2 + JWT
- Dockerfile and GitHub Actions CI workflow
