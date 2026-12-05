#![expect(
    clippy::unwrap_used,
    reason = "integration tests assert on concrete outcomes"
)]

#[path = "features/auth/mod.rs"]
mod auth;

#[path = "features/catalogs/mod.rs"]
mod catalogs;
