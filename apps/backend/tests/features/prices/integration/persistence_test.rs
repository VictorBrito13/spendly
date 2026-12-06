use rust_decimal::Decimal;
use sqlx::MySqlPool;
use uuid::Uuid;

use super::super::support::{date, datetime, dec};
use spendly_backend::features::prices::adapters::MySqlPriceRepository;
use spendly_backend::features::prices::application::PriceRepository;
use spendly_backend::features::prices::domain::{PriceSnapshot, ProviderId};

async fn asset_id(pool: &MySqlPool, symbol: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM assets WHERE symbol = ?")
        .bind(symbol)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn snapshot(
    date_value: &str,
    asset_id: Uuid,
    price_usd: Decimal,
    provider: ProviderId,
) -> PriceSnapshot {
    PriceSnapshot {
        id: Uuid::new_v4(),
        date: date(date_value),
        asset_id,
        price_usd,
        price_mxn: None,
        provider,
        created_at: datetime("2026-12-04T18:00:00Z"),
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn given_same_date_asset_provider_when_upserting_twice_then_row_is_idempotent(
    pool: MySqlPool,
) {
    let repository = MySqlPriceRepository::new(pool.clone());
    let btc = asset_id(&pool, "BTC").await;

    repository
        .upsert(&snapshot("2026-12-04", btc, dec("60000"), ProviderId::Cmc))
        .await
        .unwrap();
    repository
        .upsert(&snapshot("2026-12-04", btc, dec("61000"), ProviderId::Cmc))
        .await
        .unwrap();

    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM price_snapshots WHERE asset_id = ? AND provider = 'cmc'",
    )
    .bind(btc)
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(count, 1);
    let latest = repository
        .latest(btc, date("2026-12-04"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(latest.price_usd, dec("61000"));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_two_providers_when_same_date_asset_then_both_rows_coexist(pool: MySqlPool) {
    let repository = MySqlPriceRepository::new(pool.clone());
    let btc = asset_id(&pool, "BTC").await;

    repository
        .upsert(&snapshot("2026-12-04", btc, dec("60000"), ProviderId::Cmc))
        .await
        .unwrap();
    repository
        .upsert(&snapshot(
            "2026-12-04",
            btc,
            dec("60010"),
            ProviderId::CoinGecko,
        ))
        .await
        .unwrap();

    let providers: Vec<String> = sqlx::query_scalar(
        "SELECT provider FROM price_snapshots WHERE asset_id = ? ORDER BY provider",
    )
    .bind(btc)
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(providers, vec!["cmc".to_string(), "coingecko".to_string()]);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_manual_and_api_rows_when_reading_latest_then_manual_precedence_holds(
    pool: MySqlPool,
) {
    let repository = MySqlPriceRepository::new(pool.clone());
    let btc = asset_id(&pool, "BTC").await;

    repository
        .upsert(&snapshot("2026-12-04", btc, dec("60000"), ProviderId::Cmc))
        .await
        .unwrap();
    repository
        .upsert(&snapshot(
            "2026-12-04",
            btc,
            dec("60100"),
            ProviderId::Manual,
        ))
        .await
        .unwrap();

    let latest = repository
        .latest(btc, date("2026-12-04"))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(latest.provider, ProviderId::Manual);
    assert_eq!(latest.price_usd, dec("60100"));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_unknown_asset_when_creating_snapshot_then_asset_not_found(pool: MySqlPool) {
    let repository = MySqlPriceRepository::new(pool);

    let result = repository
        .create(&snapshot(
            "2026-12-04",
            Uuid::from_u128(999),
            dec("1"),
            ProviderId::Manual,
        ))
        .await;

    assert!(matches!(
        result,
        Err(spendly_backend::features::prices::domain::PriceError::AssetNotFound)
    ));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_non_positive_price_when_creating_snapshot_then_db_check_rejects_it(pool: MySqlPool) {
    let repository = MySqlPriceRepository::new(pool.clone());
    let btc = asset_id(&pool, "BTC").await;

    let result = repository
        .create(&snapshot(
            "2026-12-04",
            btc,
            Decimal::ZERO,
            ProviderId::Manual,
        ))
        .await;

    assert!(matches!(
        result,
        Err(spendly_backend::features::prices::domain::PriceError::InvalidPrice(_))
    ));
}
