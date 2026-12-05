use std::sync::Arc;

use chrono::Duration;
use rust_decimal::Decimal;
use uuid::Uuid;

use super::super::support::{
    FakeProvider, FakeRepo, FixedClock, date, datetime, dec, seed_assets, seed_targets,
};
use spendly_backend::features::prices::application::{
    AssetTarget, ManualPriceInput, PriceProvider, PriceRepository, PricesService, ProviderError,
    RefreshRequest,
};
use spendly_backend::features::prices::domain::{PriceError, PriceSnapshot, ProviderId};
use spendly_backend::shared::domain::money::{Currency, Money};

const NOW: &str = "2026-12-04T18:00:00Z";

fn target(id: u128, symbol: &str) -> AssetTarget {
    AssetTarget {
        id: Uuid::from_u128(id),
        symbol: symbol.to_string(),
    }
}

fn snapshot(
    date_value: &str,
    asset_id: Uuid,
    price_usd: Decimal,
    price_mxn: Option<Decimal>,
    provider: ProviderId,
    created_at: &str,
) -> PriceSnapshot {
    PriceSnapshot {
        id: Uuid::new_v4(),
        date: date(date_value),
        asset_id,
        price_usd,
        price_mxn,
        provider,
        created_at: datetime(created_at),
    }
}

fn service(
    repo: Arc<FakeRepo>,
    providers: Vec<Arc<dyn PriceProvider>>,
    fx_providers: Vec<Arc<dyn PriceProvider>>,
    clock: FixedClock,
    hours: u64,
) -> PricesService {
    let repository: Arc<dyn PriceRepository> = repo;
    PricesService::new(repository, providers, fx_providers, Arc::new(clock), hours)
}

#[tokio::test]
async fn given_primary_provider_fails_when_refreshing_then_fallback_rows_are_written() {
    let repo = Arc::new(FakeRepo::new(seed_assets(), vec![target(2, "BTC")]));
    let primary = FakeProvider::new(ProviderId::Cmc).failing_quotes(ProviderError::Unavailable);
    let fallback = FakeProvider::new(ProviderId::CoinGecko).with_quote(
        "BTC",
        dec("60000"),
        Some(dec("1050000")),
    );
    let service = service(
        repo.clone(),
        vec![Arc::new(primary), Arc::new(fallback)],
        Vec::new(),
        FixedClock::at(NOW),
        24,
    );

    let report = service
        .refresh(RefreshRequest {
            asset_ids: None,
            force: true,
        })
        .await
        .unwrap();

    assert_eq!(report.updated, 1);
    let snapshots = repo.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].provider, ProviderId::CoinGecko);
    assert_eq!(snapshots[0].price_usd, dec("60000"));
    assert_eq!(report.provider_attempts.len(), 2);
    assert_eq!(report.provider_attempts[0].status, "unavailable");
    assert_eq!(report.provider_attempts[1].status, "ok");
}

#[tokio::test]
async fn given_all_providers_fail_when_refreshing_then_last_good_snapshot_is_kept() {
    let existing = snapshot(
        "2026-12-03",
        Uuid::from_u128(2),
        dec("59000"),
        None,
        ProviderId::Cmc,
        "2026-12-03T18:00:00Z",
    );
    let repo = Arc::new(
        FakeRepo::new(seed_assets(), vec![target(2, "BTC")]).with_snapshots(vec![existing.clone()]),
    );
    let primary = FakeProvider::new(ProviderId::Cmc).failing_quotes(ProviderError::RateLimited);
    let fallback =
        FakeProvider::new(ProviderId::CoinGecko).failing_quotes(ProviderError::InvalidResponse);
    let service = service(
        repo.clone(),
        vec![Arc::new(primary), Arc::new(fallback)],
        Vec::new(),
        FixedClock::at(NOW),
        24,
    );

    let result = service
        .refresh(RefreshRequest {
            asset_ids: None,
            force: true,
        })
        .await;

    assert!(matches!(result, Err(PriceError::RefreshFailed { .. })));
    assert_eq!(repo.snapshots(), vec![existing]);
}

#[tokio::test]
async fn given_cmc_and_coingecko_fail_fx_when_refreshing_then_frankfurter_writes_usd_row() {
    let repo = Arc::new(FakeRepo::new(seed_assets(), vec![target(1, "USD")]));
    let cmc = FakeProvider::new(ProviderId::Cmc).failing_fx(ProviderError::Unavailable);
    let coingecko = FakeProvider::new(ProviderId::CoinGecko);
    let frankfurter = FakeProvider::new(ProviderId::Frankfurter).with_rate(dec("17.5"));
    let service = service(
        repo.clone(),
        Vec::new(),
        vec![Arc::new(cmc), Arc::new(coingecko), Arc::new(frankfurter)],
        FixedClock::at(NOW),
        24,
    );

    let report = service
        .refresh(RefreshRequest {
            asset_ids: None,
            force: true,
        })
        .await
        .unwrap();

    assert_eq!(report.updated, 1);
    let snapshots = repo.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].provider, ProviderId::Frankfurter);
    assert_eq!(snapshots[0].price_usd, Decimal::ONE);
    assert_eq!(snapshots[0].price_mxn, Some(dec("17.5")));
}

#[tokio::test]
async fn given_today_snapshot_exists_when_refreshing_without_force_then_asset_is_skipped() {
    let repo = Arc::new(
        FakeRepo::new(seed_assets(), vec![target(2, "BTC")]).with_snapshots(vec![snapshot(
            "2026-12-04",
            Uuid::from_u128(2),
            dec("60000"),
            None,
            ProviderId::Cmc,
            NOW,
        )]),
    );
    let provider =
        Arc::new(FakeProvider::new(ProviderId::Cmc).with_quote("BTC", dec("61000"), None));
    let service = service(
        repo,
        vec![provider.clone()],
        Vec::new(),
        FixedClock::at(NOW),
        24,
    );

    let report = service.refresh(RefreshRequest::default()).await.unwrap();

    assert_eq!(report.updated, 0);
    assert_eq!(report.skipped, 1);
    assert_eq!(provider.quote_calls(), 0);
}

#[tokio::test]
async fn given_force_when_today_snapshot_exists_then_provider_is_called_again() {
    let repo = Arc::new(
        FakeRepo::new(seed_assets(), vec![target(2, "BTC")]).with_snapshots(vec![snapshot(
            "2026-12-04",
            Uuid::from_u128(2),
            dec("60000"),
            None,
            ProviderId::Cmc,
            NOW,
        )]),
    );
    let provider =
        Arc::new(FakeProvider::new(ProviderId::Cmc).with_quote("BTC", dec("61000"), None));
    let service = service(
        repo.clone(),
        vec![provider.clone()],
        Vec::new(),
        FixedClock::at(NOW),
        24,
    );

    let report = service
        .refresh(RefreshRequest {
            asset_ids: None,
            force: true,
        })
        .await
        .unwrap();

    assert_eq!(report.updated, 1);
    assert_eq!(provider.quote_calls(), 1);
    assert_eq!(repo.snapshots()[0].price_usd, dec("61000"));
}

#[tokio::test]
async fn given_provider_misses_a_symbol_when_refreshing_then_it_is_reported_not_fatal() {
    let repo = Arc::new(FakeRepo::new(
        seed_assets(),
        vec![target(2, "BTC"), target(3, "ETH")],
    ));
    let provider =
        Arc::new(FakeProvider::new(ProviderId::CoinGecko).with_quote("BTC", dec("60000"), None));
    let service = service(repo, vec![provider], Vec::new(), FixedClock::at(NOW), 24);

    let report = service
        .refresh(RefreshRequest {
            asset_ids: None,
            force: true,
        })
        .await
        .unwrap();

    assert_eq!(report.updated, 1);
    assert_eq!(report.failures.len(), 1);
    assert_eq!(report.failures[0].symbol.as_deref(), Some("ETH"));
    assert_eq!(report.failures[0].reason, "unsupported_symbol");
}

#[tokio::test]
async fn given_zero_provider_price_when_refreshing_then_refresh_fails_with_invalid_response() {
    let repo = Arc::new(FakeRepo::new(seed_assets(), vec![target(2, "BTC")]));
    let provider =
        Arc::new(FakeProvider::new(ProviderId::Cmc).with_quote("BTC", Decimal::ZERO, None));
    let service = service(
        repo.clone(),
        vec![provider],
        Vec::new(),
        FixedClock::at(NOW),
        24,
    );

    let result = service
        .refresh(RefreshRequest {
            asset_ids: None,
            force: true,
        })
        .await;

    assert!(matches!(result, Err(PriceError::RefreshFailed { .. })));
    assert!(repo.snapshots().is_empty());
}

#[tokio::test]
async fn given_no_providers_when_refreshing_then_no_op_without_panic() {
    let repo = Arc::new(FakeRepo::new(seed_assets(), vec![target(2, "BTC")]));
    let service = service(repo, Vec::new(), Vec::new(), FixedClock::at(NOW), 24);

    let report = service.refresh(RefreshRequest::default()).await.unwrap();

    assert_eq!(report.updated, 0);
    assert_eq!(report.skipped, 1);
    assert!(report.failures.is_empty());
}

#[tokio::test]
async fn given_new_manual_price_when_creating_then_provider_is_manual_and_duplicate_conflicts() {
    let repo = Arc::new(FakeRepo::new(seed_assets(), seed_targets()));
    let service = service(
        repo.clone(),
        Vec::new(),
        Vec::new(),
        FixedClock::at(NOW),
        24,
    );
    let input = ManualPriceInput {
        date: date("2026-12-04"),
        asset_id: Uuid::from_u128(2),
        price_usd: dec("60000"),
        price_mxn: Some(dec("1050000")),
    };

    let created = service
        .upsert_manual_price(input.clone(), true)
        .await
        .unwrap();
    assert_eq!(created.provider, ProviderId::Manual);

    let duplicate = service.upsert_manual_price(input.clone(), true).await;
    assert!(matches!(duplicate, Err(PriceError::SnapshotExists)));

    let replaced = service
        .upsert_manual_price(
            ManualPriceInput {
                price_usd: dec("61000"),
                ..input
            },
            false,
        )
        .await
        .unwrap();
    assert_eq!(replaced.price_usd, dec("61000"));
    assert_eq!(repo.snapshots().len(), 1);
}

#[tokio::test]
async fn given_usd_manual_without_rate_when_upserting_then_invalid_manual_price() {
    let repo = Arc::new(FakeRepo::new(seed_assets(), seed_targets()));
    let service = service(repo, Vec::new(), Vec::new(), FixedClock::at(NOW), 24);

    let result = service
        .upsert_manual_price(
            ManualPriceInput {
                date: date("2026-12-04"),
                asset_id: Uuid::from_u128(1),
                price_usd: Decimal::ONE,
                price_mxn: None,
            },
            false,
        )
        .await;

    assert!(matches!(result, Err(PriceError::InvalidPrice(_))));
}

#[tokio::test]
async fn given_same_day_manual_and_api_rows_when_reading_latest_then_manual_wins() {
    let repo = Arc::new(
        FakeRepo::new(seed_assets(), vec![target(2, "BTC")]).with_snapshots(vec![
            snapshot(
                "2026-12-04",
                Uuid::from_u128(2),
                dec("60000"),
                None,
                ProviderId::Cmc,
                "2026-12-04T18:00:00Z",
            ),
            snapshot(
                "2026-12-04",
                Uuid::from_u128(2),
                dec("60100"),
                None,
                ProviderId::Manual,
                "2026-12-04T17:00:00Z",
            ),
        ]),
    );
    let service = service(repo, Vec::new(), Vec::new(), FixedClock::at(NOW), 24);

    let latest = service
        .latest(Some(Uuid::from_u128(2)), date("2026-12-04"))
        .await
        .unwrap();

    assert_eq!(latest.items.len(), 1);
    assert_eq!(latest.items[0].provider, ProviderId::Manual);
    assert!(latest.items[0].is_manual);
    assert_eq!(latest.items[0].price_usd, dec("60100"));
}

#[tokio::test]
async fn given_newer_api_row_when_reading_latest_then_it_beats_older_manual_row() {
    let repo = Arc::new(
        FakeRepo::new(seed_assets(), vec![target(2, "BTC")]).with_snapshots(vec![
            snapshot(
                "2026-12-03",
                Uuid::from_u128(2),
                dec("59000"),
                None,
                ProviderId::Manual,
                "2026-12-03T18:00:00Z",
            ),
            snapshot(
                "2026-12-04",
                Uuid::from_u128(2),
                dec("60000"),
                None,
                ProviderId::Cmc,
                "2026-12-04T18:00:00Z",
            ),
        ]),
    );
    let service = service(repo, Vec::new(), Vec::new(), FixedClock::at(NOW), 24);

    let latest = service
        .latest(Some(Uuid::from_u128(2)), date("2026-12-04"))
        .await
        .unwrap();

    assert_eq!(latest.items[0].provider, ProviderId::Cmc);
    assert_eq!(latest.items[0].price_usd, dec("60000"));
}

#[tokio::test]
async fn given_no_snapshot_on_as_of_when_reading_then_latest_on_or_before_is_returned() {
    let repo = Arc::new(
        FakeRepo::new(seed_assets(), vec![target(2, "BTC")]).with_snapshots(vec![snapshot(
            "2026-12-01",
            Uuid::from_u128(2),
            dec("58000"),
            None,
            ProviderId::Cmc,
            "2026-12-01T18:00:00Z",
        )]),
    );
    let service = service(repo, Vec::new(), Vec::new(), FixedClock::at(NOW), 24);

    let latest = service
        .latest(Some(Uuid::from_u128(2)), date("2026-12-04"))
        .await
        .unwrap();

    assert_eq!(latest.items[0].date, date("2026-12-01"));
    assert!(latest.items[0].stale);
    assert!(latest.stale);
}

#[tokio::test]
async fn given_valid_usd_mxn_rate_when_reading_mxn_then_usd_price_is_one_over_rate() {
    let repo = Arc::new(
        FakeRepo::new(seed_assets(), vec![target(1, "USD")]).with_snapshots(vec![snapshot(
            "2026-12-04",
            Uuid::from_u128(1),
            Decimal::ONE,
            Some(dec("17.5")),
            ProviderId::Cmc,
            NOW,
        )]),
    );
    let service = service(repo, Vec::new(), Vec::new(), FixedClock::at(NOW), 24);

    let latest = service
        .latest(Some(Uuid::nil()), date("2026-12-04"))
        .await
        .unwrap();

    assert_eq!(latest.items[0].symbol, "MXN");
    assert_eq!(
        latest.items[0].price_usd,
        Decimal::ONE.checked_div(dec("17.5")).unwrap()
    );
    assert_eq!(latest.items[0].price_mxn, Some(Decimal::ONE));
}

#[tokio::test]
async fn given_old_snapshot_when_reading_then_stale_is_true() {
    let old_created = datetime(NOW) - Duration::hours(25);
    let repo = Arc::new(
        FakeRepo::new(seed_assets(), vec![target(2, "BTC")]).with_snapshots(vec![PriceSnapshot {
            id: Uuid::new_v4(),
            date: date("2026-12-04"),
            asset_id: Uuid::from_u128(2),
            price_usd: dec("60000"),
            price_mxn: None,
            provider: ProviderId::Cmc,
            created_at: old_created,
        }]),
    );
    let service = service(repo, Vec::new(), Vec::new(), FixedClock::at(NOW), 24);

    let latest = service
        .latest(Some(Uuid::from_u128(2)), date("2026-12-04"))
        .await
        .unwrap();

    assert!(latest.items[0].stale);
}

#[tokio::test]
async fn given_usd_to_mxn_when_converting_then_rounds_to_two_dp_midpoint_away_from_zero() {
    let repo = Arc::new(
        FakeRepo::new(seed_assets(), vec![target(1, "USD")]).with_snapshots(vec![snapshot(
            "2026-12-04",
            Uuid::from_u128(1),
            Decimal::ONE,
            Some(dec("17.5")),
            ProviderId::Cmc,
            NOW,
        )]),
    );
    let service = service(repo, Vec::new(), Vec::new(), FixedClock::at(NOW), 24);

    let converted = service
        .convert(
            Money::new(dec("100"), Currency::Usd),
            Currency::Mxn,
            date("2026-12-04"),
        )
        .await
        .unwrap();

    assert_eq!(converted.currency, Currency::Mxn);
    assert_eq!(converted.amount, dec("1750.00"));
}

#[tokio::test]
async fn given_no_fx_row_when_reading_fx_then_snapshot_not_found() {
    let repo = Arc::new(FakeRepo::new(seed_assets(), seed_targets()));
    let service = service(repo, Vec::new(), Vec::new(), FixedClock::at(NOW), 24);

    let result = service.get_fx(date("2026-12-04")).await;

    assert!(matches!(result, Err(PriceError::SnapshotNotFound)));
}

#[tokio::test]
async fn given_unknown_asset_when_upserting_manual_price_then_asset_not_found() {
    let repo = Arc::new(FakeRepo::new(seed_assets(), seed_targets()));
    let service = service(repo, Vec::new(), Vec::new(), FixedClock::at(NOW), 24);

    let result = service
        .upsert_manual_price(
            ManualPriceInput {
                date: date("2026-12-04"),
                asset_id: Uuid::from_u128(99),
                price_usd: dec("1"),
                price_mxn: None,
            },
            false,
        )
        .await;

    assert!(matches!(result, Err(PriceError::AssetNotFound)));
}

#[tokio::test]
async fn given_asset_filter_when_refreshing_then_only_requested_assets_are_fetched() {
    let repo = Arc::new(FakeRepo::new(
        seed_assets(),
        vec![target(2, "BTC"), target(3, "ETH")],
    ));
    let provider = FakeProvider::new(ProviderId::CoinGecko)
        .with_quote("BTC", dec("60000"), None)
        .with_quote("ETH", dec("3000"), None);
    let service = service(
        repo.clone(),
        vec![Arc::new(provider)],
        Vec::new(),
        FixedClock::at(NOW),
        24,
    );

    let report = service
        .refresh(RefreshRequest {
            asset_ids: Some(vec![Uuid::from_u128(3)]),
            force: true,
        })
        .await
        .unwrap();

    assert_eq!(report.updated, 1);
    let snapshots = repo.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].asset_id, Uuid::from_u128(3));
}

#[tokio::test]
async fn given_primary_provider_succeeds_when_refreshing_then_fallback_is_not_needed() {
    let repo = Arc::new(FakeRepo::new(seed_assets(), vec![target(2, "BTC")]));
    let primary =
        Arc::new(FakeProvider::new(ProviderId::Cmc).with_quote("BTC", dec("60000"), None));
    let fallback =
        Arc::new(FakeProvider::new(ProviderId::CoinGecko).with_quote("BTC", dec("60010"), None));
    let service = service(
        repo,
        vec![primary, fallback.clone()],
        Vec::new(),
        FixedClock::at(NOW),
        24,
    );

    let report = service
        .refresh(RefreshRequest {
            asset_ids: None,
            force: true,
        })
        .await
        .unwrap();

    assert_eq!(report.updated, 1);
    assert_eq!(report.provider_attempts.len(), 2);
    assert_eq!(report.provider_attempts[0].status, "ok");
    assert_eq!(report.provider_attempts[1].status, "not_needed");
    assert_eq!(fallback.quote_calls(), 0);
}
