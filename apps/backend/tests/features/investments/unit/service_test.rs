use std::str::FromStr;
use std::sync::Arc;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use uuid::Uuid;

use spendly_backend::features::investments::application::{
    CreateConversionInput, CreateOperationInput, ImportOperationInput, InvestmentApplicationError,
    InvestmentsService,
};
use spendly_backend::features::investments::domain::InvestmentOpType;
use spendly_backend::shared::domain::money::{Currency, Money};

use super::support::{
    BTC, ETH, EmptySnapshotRepository, FakeOpRepository, FakePriceReader, OWNER, SOL, asset, buy,
    catalog_with, fixed_clock, op, token_custodian,
};

fn dec(value: &str) -> Decimal {
    Decimal::from_str(value).unwrap()
}

fn date(value: &str) -> NaiveDate {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
}

fn service(
    repo: Arc<FakeOpRepository>,
    prices: Arc<FakePriceReader>,
    clock: Arc<dyn spendly_backend::features::investments::application::Clock>,
) -> Arc<InvestmentsService> {
    Arc::new(InvestmentsService::new(
        repo,
        Arc::new(EmptySnapshotRepository),
        Arc::new(catalog_with(
            vec![
                asset(BTC, "BTC", "crypto", Some("coin")),
                asset(ETH, "ETH", "crypto", Some("coin")),
                asset(SOL, "SOL", "crypto", Some("coin")),
            ],
            vec![
                token_custodian(Uuid::from_u128(0xc1), "Bitso"),
                token_custodian(Uuid::from_u128(0xc2), "Tangem"),
            ],
        )),
        prices,
        clock,
    ))
}

fn create_buy(
    asset_id: Uuid,
    quantity: &str,
    price: &str,
    fiat: &str,
    at: &str,
) -> CreateOperationInput {
    CreateOperationInput {
        date: date(at),
        asset_id,
        op_type: InvestmentOpType::Buy,
        quantity: dec(quantity),
        fiat_amount: Some(Money::new(dec(fiat), Currency::Mxn)),
        fiat_currency: Currency::Mxn,
        price_usd: Some(Money::new(dec(price), Currency::Usd)),
        fee_usd: Money::zero(Currency::Usd),
        custodian_id: None,
        custodian_to_id: None,
        conversion_id: None,
        note: None,
    }
}

#[tokio::test]
async fn given_no_as_of_when_getting_portfolio_then_the_fixed_clock_date_is_used() {
    let repo = Arc::new(FakeOpRepository::default());
    let prices = Arc::new(FakePriceReader::default());
    prices.set_default_fx(dec("20"));
    prices.set_price(BTC, date("2026-01-10"), dec("100"));
    prices.set_price(BTC, date("2026-02-10"), dec("200"));
    let service = service(repo.clone(), prices, fixed_clock("2026-01-10"));

    repo.push(buy(
        OWNER,
        BTC,
        dec("1"),
        dec("90"),
        Some(dec("1800")),
        "2026-01-01",
    ));
    repo.push(buy(
        OWNER,
        BTC,
        dec("1"),
        dec("190"),
        Some(dec("3800")),
        "2026-02-01",
    ));

    let portfolio = service
        .get_portfolio(OWNER, None, Currency::Mxn)
        .await
        .unwrap();
    assert_eq!(portfolio.summary.as_of, date("2026-01-10"));
    assert_eq!(portfolio.summary.by_asset[0].quantity, dec("1"));
    assert_eq!(portfolio.summary.total_value_mxn, dec("2000"));
    assert_eq!(portfolio.summary.net_invested_mxn, dec("1800"));

    let later = service
        .get_portfolio(OWNER, Some(date("2026-02-10")), Currency::Mxn)
        .await
        .unwrap();
    assert_eq!(later.summary.by_asset[0].quantity, dec("2"));
    assert_eq!(later.summary.total_value_mxn, dec("8000"));
}

#[tokio::test]
async fn given_no_snapshot_when_valued_then_recorded_price_is_used_and_marked_stale() {
    let repo = Arc::new(FakeOpRepository::default());
    let prices = Arc::new(FakePriceReader::default());
    prices.set_default_fx(dec("20"));
    let service = service(repo.clone(), prices, fixed_clock("2026-01-10"));

    repo.push(buy(
        OWNER,
        BTC,
        dec("1"),
        dec("100"),
        Some(dec("2000")),
        "2026-01-01",
    ));

    let portfolio = service
        .get_portfolio(OWNER, None, Currency::Mxn)
        .await
        .unwrap();
    assert_eq!(portfolio.summary.total_value_mxn, dec("2000"));
    assert_eq!(portfolio.summary.stale_price_assets, vec![BTC]);
    assert_eq!(portfolio.summary.unpriced_assets, Vec::<Uuid>::new());
}

#[tokio::test]
async fn given_no_snapshot_and_no_recorded_price_when_valued_then_asset_is_unpriced() {
    let repo = Arc::new(FakeOpRepository::default());
    let prices = Arc::new(FakePriceReader::default());
    prices.set_default_fx(dec("20"));
    let service = service(repo.clone(), prices, fixed_clock("2026-01-10"));

    let mut buy_op = op(OWNER, BTC, InvestmentOpType::Buy, dec("1"), "2026-01-01");
    buy_op.fiat_amount = None;
    buy_op.price_usd = None;
    repo.push(buy_op);

    let portfolio = service
        .get_portfolio(OWNER, None, Currency::Mxn)
        .await
        .unwrap();
    assert_eq!(portfolio.summary.total_value_mxn, Decimal::ZERO);
    assert_eq!(portfolio.summary.unpriced_assets, vec![BTC]);
}

#[tokio::test]
async fn given_non_mxn_currency_when_creating_operation_then_unsupported_currency() {
    let repo = Arc::new(FakeOpRepository::default());
    let prices = Arc::new(FakePriceReader::default());
    let service = service(repo, prices, fixed_clock("2026-01-10"));

    let mut input = create_buy(BTC, "1", "100", "2000", "2026-01-01");
    input.fiat_currency = Currency::Usd;
    input.fiat_amount = Some(Money::new(dec("100"), Currency::Usd));

    let error = service.create_operation(OWNER, input).await.unwrap_err();
    assert!(matches!(
        error,
        InvestmentApplicationError::UnsupportedCurrency(_)
    ));
}

#[tokio::test]
async fn given_oversell_when_creating_operation_then_insufficient_position() {
    let repo = Arc::new(FakeOpRepository::default());
    let prices = Arc::new(FakePriceReader::default());
    let service = service(repo.clone(), prices, fixed_clock("2026-01-10"));

    service
        .create_operation(OWNER, create_buy(BTC, "1", "100", "2000", "2026-01-01"))
        .await
        .unwrap();

    let mut sell = create_buy(BTC, "2", "100", "4000", "2026-01-02");
    sell.op_type = InvestmentOpType::Sell;
    let error = service.create_operation(OWNER, sell).await.unwrap_err();
    assert!(matches!(
        error,
        InvestmentApplicationError::InsufficientPosition
    ));
}

#[tokio::test]
async fn given_imported_operation_when_created_twice_then_second_is_idempotent() {
    let repo = Arc::new(FakeOpRepository::default());
    let prices = Arc::new(FakePriceReader::default());
    let service = service(repo.clone(), prices, fixed_clock("2026-01-10"));

    let input = ImportOperationInput {
        date: date("2026-01-01"),
        asset_id: BTC,
        op_type: InvestmentOpType::Buy,
        quantity: dec("1"),
        fiat_amount: Some(Money::new(dec("2000"), Currency::Mxn)),
        fiat_currency: Currency::Mxn,
        price_usd: Some(Money::new(dec("100"), Currency::Usd)),
        fee_usd: Money::zero(Currency::Usd),
        custodian_id: None,
        custodian_to_id: None,
        conversion_id: None,
        note: None,
        external_id: "sheet:1".into(),
    };

    let first = service
        .create_operation_from_import(OWNER, input.clone())
        .await
        .unwrap();
    let second = service
        .create_operation_from_import(OWNER, input)
        .await
        .unwrap();
    assert_eq!(first.id, second.id);
    assert_eq!(repo.items.lock().unwrap().len(), 1);

    let other_owner = Uuid::new_v4();
    let third = service
        .create_operation_from_import(
            other_owner,
            ImportOperationInput {
                date: date("2026-01-01"),
                asset_id: BTC,
                op_type: InvestmentOpType::Buy,
                quantity: dec("1"),
                fiat_amount: Some(Money::new(dec("2000"), Currency::Mxn)),
                fiat_currency: Currency::Mxn,
                price_usd: Some(Money::new(dec("100"), Currency::Usd)),
                fee_usd: Money::zero(Currency::Usd),
                custodian_id: None,
                custodian_to_id: None,
                conversion_id: None,
                note: None,
                external_id: "sheet:1".into(),
            },
        )
        .await
        .unwrap();
    assert_ne!(third.id, first.id);
}

#[tokio::test]
async fn given_imported_operation_when_updated_or_deleted_then_forbidden() {
    let repo = Arc::new(FakeOpRepository::default());
    let prices = Arc::new(FakePriceReader::default());
    let service = service(repo, prices, fixed_clock("2026-01-10"));

    let imported = service
        .create_operation_from_import(
            OWNER,
            ImportOperationInput {
                date: date("2026-01-01"),
                asset_id: BTC,
                op_type: InvestmentOpType::Buy,
                quantity: dec("1"),
                fiat_amount: Some(Money::new(dec("2000"), Currency::Mxn)),
                fiat_currency: Currency::Mxn,
                price_usd: Some(Money::new(dec("100"), Currency::Usd)),
                fee_usd: Money::zero(Currency::Usd),
                custodian_id: None,
                custodian_to_id: None,
                conversion_id: None,
                note: None,
                external_id: "sheet:1".into(),
            },
        )
        .await
        .unwrap();

    let update_error = service
        .update_operation(
            OWNER,
            imported.id,
            spendly_backend::features::investments::application::UpdateOperationInput {
                note: Some(Some("changed".into())),
                ..Default::default()
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        update_error,
        InvestmentApplicationError::Forbidden
    ));

    let delete_error = service
        .delete_operation(OWNER, imported.id)
        .await
        .unwrap_err();
    assert!(matches!(
        delete_error,
        InvestmentApplicationError::Forbidden
    ));
}

#[tokio::test]
async fn given_live_operation_when_deleted_then_it_disappears_and_second_delete_is_not_found() {
    let repo = Arc::new(FakeOpRepository::default());
    let prices = Arc::new(FakePriceReader::default());
    prices.set_default_fx(dec("20"));
    let service = service(repo.clone(), prices, fixed_clock("2026-01-10"));

    let created = service
        .create_operation(OWNER, create_buy(BTC, "1", "100", "2000", "2026-01-01"))
        .await
        .unwrap();

    service.delete_operation(OWNER, created.id).await.unwrap();
    assert!(matches!(
        service.get_operation(OWNER, created.id).await.unwrap_err(),
        InvestmentApplicationError::NotFound
    ));
    assert!(matches!(
        service
            .delete_operation(OWNER, created.id)
            .await
            .unwrap_err(),
        InvestmentApplicationError::NotFound
    ));
    let portfolio = service
        .get_portfolio(OWNER, None, Currency::Mxn)
        .await
        .unwrap();
    assert_eq!(portfolio.summary.total_value_mxn, Decimal::ZERO);
    assert_eq!(portfolio.summary.net_invested_mxn, Decimal::ZERO);
}

#[tokio::test]
async fn given_conversion_request_when_created_then_pair_shares_the_conversion_id() {
    let repo = Arc::new(FakeOpRepository::default());
    let prices = Arc::new(FakePriceReader::default());
    prices.set_default_fx(dec("20"));
    prices.set_price(ETH, date("2026-01-01"), dec("2000"));
    prices.set_price(SOL, date("2026-01-10"), dec("150"));
    let service = service(repo.clone(), prices, fixed_clock("2026-01-10"));

    service
        .create_operation(OWNER, create_buy(ETH, "1", "2000", "40000", "2026-01-01"))
        .await
        .unwrap();

    let pair = service
        .create_conversion(
            OWNER,
            CreateConversionInput {
                date: date("2026-01-02"),
                out_asset_id: ETH,
                out_quantity: dec("1"),
                in_asset_id: SOL,
                in_quantity: dec("20"),
                value_usd: Some(Money::new(dec("3000"), Currency::Usd)),
                fee_usd: Money::zero(Currency::Usd),
                custodian_id: None,
                note: None,
            },
        )
        .await
        .unwrap();

    assert_eq!(pair.out.conversion_id, Some(pair.conversion_id));
    assert_eq!(pair.in_op.conversion_id, Some(pair.conversion_id));
    assert_eq!(pair.out.op_type, InvestmentOpType::ConversionOut);
    assert_eq!(pair.in_op.op_type, InvestmentOpType::ConversionIn);
    assert_eq!(repo.items.lock().unwrap().len(), 3);

    let portfolio = service
        .get_portfolio(OWNER, None, Currency::Mxn)
        .await
        .unwrap();
    assert_eq!(portfolio.summary.net_invested_mxn, dec("40000"));
    assert_eq!(portfolio.summary.realized_pnl_mxn, dec("20000"));
}

#[tokio::test]
async fn given_backdated_buy_that_fixes_a_sell_when_deleted_then_timeline_fails() {
    let repo = Arc::new(FakeOpRepository::default());
    let prices = Arc::new(FakePriceReader::default());
    let service = service(repo.clone(), prices, fixed_clock("2026-01-10"));

    let backdated = service
        .create_operation(OWNER, create_buy(BTC, "1", "100", "2000", "2026-01-01"))
        .await
        .unwrap();

    let mut sell = create_buy(BTC, "1", "100", "2000", "2026-01-10");
    sell.op_type = InvestmentOpType::Sell;
    service.create_operation(OWNER, sell).await.unwrap();

    let error = service
        .delete_operation(OWNER, backdated.id)
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        InvestmentApplicationError::InsufficientPosition
    ));
}
