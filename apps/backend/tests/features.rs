#![expect(
    clippy::unwrap_used,
    reason = "integration tests assert on concrete outcomes"
)]

#[path = "features/auth/mod.rs"]
mod auth;

#[path = "features/catalogs/mod.rs"]
mod catalogs;

#[path = "features/transactions/mod.rs"]
mod transactions;

#[path = "features/investments/mod.rs"]
mod investments;

#[path = "features/prices/mod.rs"]
mod prices;

#[path = "features/dashboards/mod.rs"]
mod dashboards;

#[path = "features/imports/mod.rs"]
mod imports;
