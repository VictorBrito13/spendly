use std::str::FromStr;
use std::sync::Arc;

use axum::http::StatusCode;
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::MySqlPool;
use uuid::Uuid;

use spendly_backend::features::investments::application::ImportOperationInput;
use spendly_backend::features::investments::domain::InvestmentOpType;
use spendly_backend::shared::domain::money::{Currency, Money};

use super::support::{
    asset_id, build_app, build_service, call, count_ops, custodian_id, operation_body, register,
};
use crate::investments::unit::support::{FakePriceReader, fixed_clock};

fn dec(value: &str) -> Decimal {
    Decimal::from_str(value).unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn given_owner_a_creates_buy_when_owner_b_lists_then_rows_are_isolated(pool: MySqlPool) {
    let prices = Arc::new(FakePriceReader::default());
    prices.set_default_fx(dec("20"));
    prices.set_price(
        asset_id(&pool, "BTC").await,
        "2026-01-10".parse().unwrap(),
        dec("100"),
    );
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, state) = build_app(&pool, service);
    let (token_a, _) = register(&state, "a@example.com").await;
    let (token_b, _) = register(&state, "b@example.com").await;

    let btc = asset_id(&pool, "BTC").await;
    let body = operation_body(
        "2026-01-01",
        btc,
        "buy",
        "1",
        Some("2000"),
        Some("100"),
        None,
        None,
    );
    let (status, created) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token_a),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let id = created["id"].as_str().unwrap();

    let (status, list) = call(
        &app,
        "GET",
        "/api/v1/investments/operations",
        Some(&token_b),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["items"].as_array().unwrap().len(), 0);

    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/investments/operations/{id}"),
        Some(&token_b),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "investment_op_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_operation_when_crud_then_patch_and_soft_delete_work(pool: MySqlPool) {
    let prices = Arc::new(FakePriceReader::default());
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "crud@example.com").await;
    let btc = asset_id(&pool, "BTC").await;

    let (status, created) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token),
        Some(operation_body(
            "2026-01-01",
            btc,
            "buy",
            "1",
            Some("2000"),
            Some("100"),
            None,
            None,
        )),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["id"].as_str().unwrap().to_string();

    let (status, fetched) = call(
        &app,
        "GET",
        &format!("/api/v1/investments/operations/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched["type"], "buy");
    assert_eq!(fetched["quantity"], "1");
    assert_eq!(fetched["fiat_currency"], "MXN");

    let (status, patched) = call(
        &app,
        "PATCH",
        &format!("/api/v1/investments/operations/{id}"),
        Some(&token),
        Some(json!({"quantity": "2", "note": "edited"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{patched}");
    assert_eq!(patched["quantity"], "2");
    assert_eq!(patched["note"], "edited");

    let (status, _) = call(
        &app,
        "DELETE",
        &format!("/api/v1/investments/operations/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = call(
        &app,
        "GET",
        &format!("/api/v1/investments/operations/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_oversell_when_posted_then_409_insufficient_position(pool: MySqlPool) {
    let prices = Arc::new(FakePriceReader::default());
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "oversell@example.com").await;
    let btc = asset_id(&pool, "BTC").await;

    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token),
        Some(operation_body(
            "2026-01-01",
            btc,
            "buy",
            "1",
            Some("2000"),
            Some("100"),
            None,
            None,
        )),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token),
        Some(operation_body(
            "2026-01-02",
            btc,
            "sell",
            "2",
            Some("4000"),
            Some("100"),
            None,
            None,
        )),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "insufficient_position");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_imported_operation_when_patched_or_deleted_then_403(pool: MySqlPool) {
    let prices = Arc::new(FakePriceReader::default());
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, state) = build_app(&pool, service.clone());
    let (token, user_id) = register(&state, "imported@example.com").await;
    let btc = asset_id(&pool, "BTC").await;

    let imported = service
        .create_operation_from_import(
            user_id,
            ImportOperationInput {
                date: "2026-01-01".parse().unwrap(),
                asset_id: btc,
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

    let (status, body) = call(
        &app,
        "PATCH",
        &format!("/api/v1/investments/operations/{}", imported.id),
        Some(&token),
        Some(json!({"note": "nope"})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "forbidden");

    let (status, body) = call(
        &app,
        "DELETE",
        &format!("/api/v1/investments/operations/{}", imported.id),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "forbidden");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_seeded_ops_when_getting_portfolio_then_totals_and_custodians_match(pool: MySqlPool) {
    let prices = Arc::new(FakePriceReader::default());
    prices.set_default_fx(dec("20"));
    let as_of = "2026-05-01".parse().unwrap();
    prices.set_price(asset_id(&pool, "BTC").await, as_of, dec("75000"));
    prices.set_price(asset_id(&pool, "USDC").await, as_of, dec("1"));
    prices.set_price(
        asset_id(&pool, "MXN").await,
        as_of,
        Decimal::ONE / dec("20"),
    );
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "portfolio@example.com").await;

    let btc = asset_id(&pool, "BTC").await;
    let usdc = asset_id(&pool, "USDC").await;
    let mxn = asset_id(&pool, "MXN").await;
    let bitso = custodian_id(&pool, "Bitso").await;
    let tangem = custodian_id(&pool, "Tangem").await;

    for body in [
        operation_body(
            "2026-01-01",
            btc,
            "buy",
            "2",
            Some("2000000"),
            Some("50000"),
            Some("1.5"),
            Some(bitso),
        ),
        operation_body(
            "2026-01-02",
            usdc,
            "buy",
            "100",
            Some("2000"),
            Some("1"),
            None,
            Some(tangem),
        ),
        operation_body(
            "2026-01-03",
            mxn,
            "buy",
            "100",
            Some("100"),
            Some("0.05"),
            None,
            None,
        ),
    ] {
        let (status, created) = call(
            &app,
            "POST",
            "/api/v1/investments/operations",
            Some(&token),
            Some(body),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
    }

    let (status, portfolio) = call(
        &app,
        "GET",
        "/api/v1/investments/portfolio",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{portfolio}");
    assert_eq!(portfolio["as_of"], "2026-05-01");
    assert_eq!(portfolio["currency"], "MXN");
    assert_eq!(portfolio["net_invested_mxn"], "2002100.00");
    assert_eq!(portfolio["total_value_mxn"], "3002100.00");
    assert_eq!(portfolio["pnl_mxn"], "1000000.00");
    assert_eq!(portfolio["realized_pnl_mxn"], "0.00");
    assert_eq!(portfolio["unrealized_pnl_mxn"], "1000000.00");
    assert_eq!(portfolio["fees_usd_total"], "1.50");
    assert_eq!(portfolio["fees_mxn_total"], "30.00");
    assert_eq!(portfolio["liquid_value_mxn"], "2100.00");
    assert_eq!(portfolio["volatile_value_mxn"], "3000000.00");
    assert_eq!(portfolio["liquid_pct"], "0.07");
    assert_eq!(portfolio["volatile_pct"], "99.93");
    let positions = portfolio["by_asset"].as_array().unwrap();
    assert!(positions.iter().any(|position| position["symbol"] == "BTC"));
    let btc_position = positions
        .iter()
        .find(|position| position["symbol"] == "BTC")
        .unwrap();
    assert_eq!(btc_position["value_mxn"], "3000000.00");
    assert_eq!(btc_position["wac_usd"], "50000.00");

    let (status, by_custodian) = call(
        &app,
        "GET",
        "/api/v1/investments/portfolio/custodians",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{by_custodian}");
    let custodians = by_custodian["custodians"].as_array().unwrap();
    assert_eq!(custodians.len(), 3);
    let bitso_value = custodians
        .iter()
        .find(|item| item["custodian_name"] == "Bitso")
        .unwrap();
    assert_eq!(bitso_value["value_mxn"], "3000000.00");
    let tangem_value = custodians
        .iter()
        .find(|item| item["custodian_name"] == "Tangem")
        .unwrap();
    assert_eq!(tangem_value["value_mxn"], "2000.00");
    let unassigned = custodians
        .iter()
        .find(|item| item["custodian_id"].is_null())
        .unwrap();
    assert_eq!(unassigned["value_mxn"], "100.00");

    let (status, usd) = call(
        &app,
        "GET",
        "/api/v1/investments/portfolio?currency=USD",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(usd["currency"], "USD");
    assert_eq!(usd["total_value"], "150105.00");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_as_of_before_ops_when_getting_portfolio_then_ops_are_excluded(pool: MySqlPool) {
    let prices = Arc::new(FakePriceReader::default());
    prices.set_default_fx(dec("20"));
    prices.set_price(
        asset_id(&pool, "BTC").await,
        "2026-02-10".parse().unwrap(),
        dec("100"),
    );
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "asof@example.com").await;
    let btc = asset_id(&pool, "BTC").await;

    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token),
        Some(operation_body(
            "2026-02-01",
            btc,
            "buy",
            "1",
            Some("2000"),
            Some("100"),
            None,
            None,
        )),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, early) = call(
        &app,
        "GET",
        "/api/v1/investments/portfolio?as_of=2026-01-01",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(early["net_invested_mxn"], "0.00");
    assert_eq!(early["total_value_mxn"], "0.00");

    let (status, late) = call(
        &app,
        "GET",
        "/api/v1/investments/portfolio?as_of=2026-02-10",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(late["net_invested_mxn"], "2000.00");
    assert_eq!(late["total_value_mxn"], "2000.00");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_conversion_request_when_created_then_pair_is_atomic_and_linked(pool: MySqlPool) {
    let prices = Arc::new(FakePriceReader::default());
    prices.set_default_fx(dec("20"));
    let as_of = "2026-05-01".parse().unwrap();
    prices.set_price(asset_id(&pool, "ETH").await, as_of, dec("3000"));
    prices.set_price(asset_id(&pool, "XLM").await, as_of, dec("150"));
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, state) = build_app(&pool, service.clone());
    let (token, user_id) = register(&state, "conversion@example.com").await;
    let eth = asset_id(&pool, "ETH").await;
    let xlm = asset_id(&pool, "XLM").await;

    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token),
        Some(operation_body(
            "2026-01-01",
            eth,
            "buy",
            "1",
            Some("40000"),
            Some("2000"),
            None,
            None,
        )),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, created) = call(
        &app,
        "POST",
        "/api/v1/investments/conversions",
        Some(&token),
        Some(json!({
            "date": "2026-01-02",
            "out_asset_id": eth,
            "out_quantity": "1",
            "in_asset_id": xlm,
            "in_quantity": "20",
            "value_usd": "3000",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let conversion_id = created["conversion_id"].as_str().unwrap();
    assert_eq!(created["out"]["type"], "conversion_out");
    assert_eq!(created["in"]["type"], "conversion_in");
    assert_eq!(created["out"]["conversion_id"], conversion_id);
    assert_eq!(created["in"]["conversion_id"], conversion_id);
    assert_eq!(created["out"]["quantity"], "1");
    assert_eq!(created["in"]["quantity"], "20");
    assert_eq!(count_ops(&pool, user_id).await, 3);

    let (status, portfolio) = call(
        &app,
        "GET",
        "/api/v1/investments/portfolio",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(portfolio["net_invested_mxn"], "40000.00");
    assert_eq!(portfolio["realized_pnl_mxn"], "20000.00");

    let unknown = Uuid::new_v4();
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/investments/conversions",
        Some(&token),
        Some(json!({
            "date": "2026-01-03",
            "out_asset_id": eth,
            "out_quantity": "1",
            "in_asset_id": unknown,
            "in_quantity": "1",
            "value_usd": "1",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "asset_not_found");
    assert_eq!(count_ops(&pool, user_id).await, 3);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_bonus_yield_and_adjustment_when_posted_then_net_invested_is_unchanged(
    pool: MySqlPool,
) {
    let prices = Arc::new(FakePriceReader::default());
    prices.set_default_fx(dec("20"));
    let as_of = "2026-05-01".parse().unwrap();
    prices.set_price(asset_id(&pool, "BTC").await, as_of, dec("100"));
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "bonus@example.com").await;
    let btc = asset_id(&pool, "BTC").await;

    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token),
        Some(operation_body(
            "2026-01-01",
            btc,
            "buy",
            "1",
            Some("2000"),
            Some("100"),
            None,
            None,
        )),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    for body in [
        json!({"date": "2026-01-02", "asset_id": btc, "type": "bonus", "quantity": "1"}),
        json!({"date": "2026-01-03", "asset_id": btc, "type": "yield", "quantity": "1"}),
        json!({"date": "2026-01-04", "asset_id": btc, "type": "adjustment", "quantity": "-1", "note": "correction"}),
    ] {
        let (status, created) = call(
            &app,
            "POST",
            "/api/v1/investments/operations",
            Some(&token),
            Some(body),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
    }

    let (status, portfolio) = call(
        &app,
        "GET",
        "/api/v1/investments/portfolio",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(portfolio["net_invested_mxn"], "2000.00");
    assert_eq!(portfolio["by_asset"][0]["quantity"], "2");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_non_mxn_currency_when_posted_then_unsupported_currency(pool: MySqlPool) {
    let prices = Arc::new(FakePriceReader::default());
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "currency@example.com").await;
    let btc = asset_id(&pool, "BTC").await;

    let mut body = operation_body(
        "2026-01-01",
        btc,
        "buy",
        "1",
        Some("100"),
        Some("100"),
        None,
        None,
    );
    body["fiat_currency"] = json!("USD");
    let (status, error) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["code"], "unsupported_currency");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_unknown_catalogs_when_posting_then_typed_errors(pool: MySqlPool) {
    let prices = Arc::new(FakePriceReader::default());
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "unknown@example.com").await;

    let unknown = Uuid::new_v4();
    let (status, error) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token),
        Some(operation_body(
            "2026-01-01",
            unknown,
            "buy",
            "1",
            Some("100"),
            Some("100"),
            None,
            None,
        )),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["code"], "asset_not_found");

    let btc = asset_id(&pool, "BTC").await;
    let (status, error) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token),
        Some(operation_body(
            "2026-01-01",
            btc,
            "buy",
            "1",
            Some("100"),
            Some("100"),
            None,
            Some(unknown),
        )),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["code"], "custodian_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_duplicate_import_external_id_when_created_then_idempotent_per_owner(
    pool: MySqlPool,
) {
    let prices = Arc::new(FakePriceReader::default());
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let btc = asset_id(&pool, "BTC").await;
    let owner_a = Uuid::new_v4();
    let owner_b = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, email, password_hash) VALUES (?, ?, 'x')")
        .bind(owner_a)
        .bind("a-import@example.com")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO users (id, email, password_hash) VALUES (?, ?, 'x')")
        .bind(owner_b)
        .bind("b-import@example.com")
        .execute(&pool)
        .await
        .unwrap();

    let make = |_owner: Uuid| ImportOperationInput {
        date: "2026-01-01".parse().unwrap(),
        asset_id: btc,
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
        external_id: "file:row:1".into(),
    };

    let first = service
        .create_operation_from_import(owner_a, make(owner_a))
        .await
        .unwrap();
    let second = service
        .create_operation_from_import(owner_a, make(owner_a))
        .await
        .unwrap();
    let other = service
        .create_operation_from_import(owner_b, make(owner_b))
        .await
        .unwrap();
    assert_eq!(first.id, second.id);
    assert_ne!(first.id, other.id);
    assert_eq!(count_ops(&pool, owner_a).await, 1);
    assert_eq!(count_ops(&pool, owner_b).await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_invalid_transfer_when_patched_then_invalid_transfer(pool: MySqlPool) {
    let prices = Arc::new(FakePriceReader::default());
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "transfer@example.com").await;
    let btc = asset_id(&pool, "BTC").await;
    let bitso = custodian_id(&pool, "Bitso").await;
    let tangem = custodian_id(&pool, "Tangem").await;

    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token),
        Some(json!({
            "date": "2026-01-01",
            "asset_id": btc,
            "type": "transfer",
            "quantity": "1",
            "custodian_id": bitso,
            "custodian_to_id": tangem,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, error) = call(
        &app,
        "POST",
        "/api/v1/investments/operations",
        Some(&token),
        Some(json!({
            "date": "2026-01-02",
            "asset_id": btc,
            "type": "transfer",
            "quantity": "1",
            "custodian_id": bitso,
            "custodian_to_id": bitso,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["code"], "invalid_transfer");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_no_token_when_calling_investments_then_401(pool: MySqlPool) {
    let prices = Arc::new(FakePriceReader::default());
    let service = build_service(&pool, prices, fixed_clock("2026-05-01"));
    let (app, _) = build_app(&pool, service);

    let (status, body) = call(&app, "GET", "/api/v1/investments/operations", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "missing_token");
}
