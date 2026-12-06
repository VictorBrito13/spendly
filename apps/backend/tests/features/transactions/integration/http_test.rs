use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::MySqlPool;
use uuid::Uuid;

use spendly_backend::features::transactions::domain::{ImportTransactionInput, TransactionType};
use spendly_backend::shared::domain::money::{Currency, Money};

use super::common::{build_app, call, category_id, custodian_id, user_id, user_token};

fn amount(value: &str) -> Decimal {
    Decimal::from_str_exact(value).unwrap()
}

fn decimal(value: &Value) -> Decimal {
    Decimal::from_str_exact(value.as_str().unwrap()).unwrap()
}

async fn create_transaction(app: &axum::Router, token: &str, body: Value) -> Value {
    let (status, response) =
        call(app, "POST", "/api/v1/transactions", Some(token), Some(body)).await;
    assert_eq!(status, axum::http::StatusCode::CREATED, "{response}");
    response
}

#[sqlx::test(migrations = "./migrations")]
async fn given_owner_when_creating_income_expense_and_transfer_then_rows_are_server_owned(
    pool: MySqlPool,
) {
    let (app, state) = build_app(pool.clone());
    let token = user_token(&state, "owner@example.com").await;
    let owner = user_id(&pool, "owner@example.com").await;
    let category = category_id(&pool, "Necesario").await;
    let revolut = custodian_id(&pool, "Revolut").await;
    let bitso = custodian_id(&pool, "Bitso").await;

    let expense = create_transaction(
        &app,
        &token,
        json!({
            "type": "expense",
            "amount": "100.00",
            "date": "2026-12-04",
            "category_id": category,
            "custodian_id": revolut,
            "note": "groceries"
        }),
    )
    .await;
    assert_eq!(expense["type"], "expense");
    assert_eq!(decimal(&expense["amount"]), amount("100.00"));
    assert_eq!(expense["currency"], "MXN");
    assert_eq!(expense["date"], "2026-12-04");
    assert_eq!(expense["source"], "manual");
    assert_eq!(expense["status"], "confirmed");
    assert!(expense["external_id"].is_null());
    assert!(expense["created_at"].as_str().unwrap().contains('T'));

    let income = create_transaction(
        &app,
        &token,
        json!({
            "type": "income",
            "amount": "500.00",
            "date": "2026-12-02"
        }),
    )
    .await;
    assert_eq!(income["type"], "income");

    let transfer = create_transaction(
        &app,
        &token,
        json!({
            "type": "transfer",
            "amount": "250.00",
            "date": "2026-12-03",
            "custodian_id": revolut,
            "custodian_to_id": bitso,
            "note": "move"
        }),
    )
    .await;
    assert_eq!(transfer["type"], "transfer");
    assert_eq!(transfer["custodian_id"], json!(revolut));
    assert_eq!(transfer["custodian_to_id"], json!(bitso));
    assert!(transfer["category_id"].is_null());

    let (status, list) = call(&app, "GET", "/api/v1/transactions", Some(&token), None).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(list["total"], 3);
    assert_eq!(list["page"], 1);
    assert_eq!(list["limit"], 50);
    let items = list["items"].as_array().unwrap();
    assert_eq!(items.len(), 3);
    assert_eq!(items[0]["date"], "2026-12-04");
    assert_eq!(items[1]["date"], "2026-12-03");
    assert_eq!(items[2]["date"], "2026-12-02");

    let stored_owner: Uuid = sqlx::query_scalar("SELECT owner_id FROM transactions WHERE id = ?")
        .bind(Uuid::parse_str(expense["id"].as_str().unwrap()).unwrap())
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(stored_owner, owner);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_seeded_rows_when_filtering_then_inclusive_range_and_each_filter_apply(
    pool: MySqlPool,
) {
    let (app, state) = build_app(pool.clone());
    let token = user_token(&state, "owner@example.com").await;
    let owner = user_id(&pool, "owner@example.com").await;
    let necesario = category_id(&pool, "Necesario").await;
    let opcional = category_id(&pool, "Opcional").await;

    let create = |body: Value| {
        let app = app.clone();
        let token = token.clone();
        async move { create_transaction(&app, &token, body).await }
    };
    create(json!({
        "type": "expense", "amount": "10.00", "date": "2026-12-01",
        "category_id": necesario, "note": "Coffee beans"
    }))
    .await;
    create(json!({
        "type": "expense", "amount": "20.00", "date": "2026-12-02",
        "category_id": opcional, "note": "Cinema"
    }))
    .await;
    create(json!({
        "type": "income", "amount": "30.00", "date": "2026-12-03",
        "note": "Refund 100%"
    }))
    .await;

    state
        .transactions
        .create_from_import(
            owner,
            ImportTransactionInput {
                date: "2026-12-04".parse().unwrap(),
                transaction_type: TransactionType::Expense,
                money: Money::new(amount("40.00"), Currency::Mxn),
                category_id: Some(necesario),
                note: Some("Imported".into()),
                custodian_id: None,
                custodian_to_id: None,
                external_id: Some("import-1".into()),
            },
        )
        .await
        .unwrap();

    let cases = [
        ("?from=2026-12-02&to=2026-12-03", 2),
        ("?category_id=necesario", 2),
        ("?type=income", 1),
        ("?source=import", 1),
        ("?source=manual", 3),
        ("?q=coffee", 1),
        ("?q=COFFEE", 1),
        ("?q=100%25", 1),
        ("?q=%25", 1),
        ("?from=2026-12-05&to=2026-12-01", 0),
    ];
    let cases = cases.map(|(query, expected)| {
        let query = query.replace("category_id=necesario", &format!("category_id={necesario}"));
        (query, expected)
    });

    for (query, expected) in cases {
        let (status, body) = call(
            &app,
            "GET",
            &format!("/api/v1/transactions{query}"),
            Some(&token),
            None,
        )
        .await;
        if query.starts_with("?from=2026-12-05") {
            assert_eq!(status, axum::http::StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(body["code"], "validation_error");
            continue;
        }
        assert_eq!(status, axum::http::StatusCode::OK, "{query}");
        assert_eq!(body["total"], expected, "{query}");
        assert_eq!(body["items"].as_array().unwrap().len(), expected, "{query}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn given_many_rows_when_paging_then_pages_are_disjoint_complete_and_stably_ordered(
    pool: MySqlPool,
) {
    let (app, state) = build_app(pool.clone());
    let token = user_token(&state, "owner@example.com").await;

    for index in 0..5 {
        create_transaction(
            &app,
            &token,
            json!({
                "type": "expense",
                "amount": "1.00",
                "date": if index < 3 { "2026-12-02" } else { "2026-12-01" },
                "note": format!("row {index}")
            }),
        )
        .await;
    }

    let (status, first) = call(
        &app,
        "GET",
        "/api/v1/transactions?page=1&limit=2",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (_, second) = call(
        &app,
        "GET",
        "/api/v1/transactions?page=2&limit=2",
        Some(&token),
        None,
    )
    .await;
    let (_, third) = call(
        &app,
        "GET",
        "/api/v1/transactions?page=3&limit=2",
        Some(&token),
        None,
    )
    .await;

    assert_eq!(first["total"], 5);
    assert_eq!(second["total"], 5);
    assert_eq!(third["total"], 5);
    let ids: Vec<String> = [&first, &second, &third]
        .into_iter()
        .flat_map(|page| page["items"].as_array().unwrap().iter())
        .map(|item| item["id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(ids.len(), 5);
    let unique: std::collections::HashSet<_> = ids.iter().collect();
    assert_eq!(unique.len(), 5);

    let expected: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM transactions ORDER BY date DESC, id DESC")
            .fetch_all(&pool)
            .await
            .unwrap();
    let expected: Vec<String> = expected.iter().map(Uuid::to_string).collect();
    assert_eq!(ids, expected);

    for query in ["?page=0", "?limit=0", "?limit=101"] {
        let (status, body) = call(
            &app,
            "GET",
            &format!("/api/v1/transactions{query}"),
            Some(&token),
            None,
        )
        .await;
        assert_eq!(
            status,
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "{query}"
        );
        assert_eq!(body["code"], "validation_error", "{query}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn given_foreign_owner_when_reading_or_mutating_then_404_and_no_leak(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let alice = user_token(&state, "alice@example.com").await;
    let bob = user_token(&state, "bob@example.com").await;

    let transaction = create_transaction(
        &app,
        &alice,
        json!({"type": "expense", "amount": "10.00", "date": "2026-12-04"}),
    )
    .await;
    let id = transaction["id"].as_str().unwrap();

    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/transactions/{id}"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "transaction_not_found");

    let (status, body) = call(
        &app,
        "PATCH",
        &format!("/api/v1/transactions/{id}"),
        Some(&bob),
        Some(json!({"note": "stolen"})),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "transaction_not_found");

    let (status, body) = call(
        &app,
        "DELETE",
        &format!("/api/v1/transactions/{id}"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "transaction_not_found");

    let (status, list) = call(&app, "GET", "/api/v1/transactions", Some(&bob), None).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(list["total"], 0);

    let note: Option<String> = sqlx::query_scalar("SELECT note FROM transactions WHERE id = ?")
        .bind(Uuid::parse_str(id).unwrap())
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(note.is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn given_live_row_when_soft_deleted_then_hidden_and_retained(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let token = user_token(&state, "owner@example.com").await;

    let transaction = create_transaction(
        &app,
        &token,
        json!({"type": "income", "amount": "50.00", "date": "2026-12-04"}),
    )
    .await;
    let id = transaction["id"].as_str().unwrap();
    let transaction_id = Uuid::parse_str(id).unwrap();

    let (status, body) = call(
        &app,
        "DELETE",
        &format!("/api/v1/transactions/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::NO_CONTENT);
    assert!(body.is_null());

    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/transactions/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "transaction_not_found");

    let (_, list) = call(&app, "GET", "/api/v1/transactions", Some(&token), None).await;
    assert_eq!(list["total"], 0);

    let deleted_at: Option<chrono::DateTime<chrono::Utc>> =
        sqlx::query_scalar("SELECT deleted_at FROM transactions WHERE id = ?")
            .bind(transaction_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(deleted_at.is_some());

    let (status, body) = call(
        &app,
        "DELETE",
        &format!("/api/v1/transactions/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "transaction_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_imported_row_when_patching_locked_fields_then_409_but_category_and_note_allowed(
    pool: MySqlPool,
) {
    let (app, state) = build_app(pool.clone());
    let token = user_token(&state, "owner@example.com").await;
    let owner = user_id(&pool, "owner@example.com").await;
    let category = category_id(&pool, "Opcional").await;
    let revolut = custodian_id(&pool, "Revolut").await;

    let transaction = state
        .transactions
        .create_from_import(
            owner,
            ImportTransactionInput {
                date: "2026-12-01".parse().unwrap(),
                transaction_type: TransactionType::Expense,
                money: Money::new(amount("10.00"), Currency::Mxn),
                category_id: None,
                note: None,
                custodian_id: None,
                custodian_to_id: None,
                external_id: Some("http-import".into()),
            },
        )
        .await
        .unwrap();
    let uri = format!("/api/v1/transactions/{}", transaction.id);

    for body in [
        json!({"amount": "11.00"}),
        json!({"date": "2026-12-02"}),
        json!({"type": "income"}),
        json!({"custodian_id": revolut}),
        json!({"custodian_to_id": null}),
    ] {
        let (status, response) = call(&app, "PATCH", &uri, Some(&token), Some(body.clone())).await;
        assert_eq!(
            status,
            axum::http::StatusCode::CONFLICT,
            "body {body} response {response}"
        );
        assert_eq!(response["code"], "transaction_locked", "body {body}");
    }

    let (status, updated) = call(
        &app,
        "PATCH",
        &uri,
        Some(&token),
        Some(json!({"category_id": category, "note": "  edited  "})),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(updated["category_id"], json!(category));
    assert_eq!(updated["note"], "edited");
    assert_eq!(updated["source"], "import");
    assert_eq!(updated["external_id"], "http-import");
    assert_eq!(decimal(&updated["amount"]), amount("10.00"));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_invalid_payloads_when_creating_or_updating_then_stable_problem_codes(
    pool: MySqlPool,
) {
    let (app, state) = build_app(pool.clone());
    let token = user_token(&state, "owner@example.com").await;
    let category = category_id(&pool, "Necesario").await;
    let revolut = custodian_id(&pool, "Revolut").await;
    let bitso = custodian_id(&pool, "Bitso").await;
    let unknown = Uuid::new_v4();

    let invalid_transfer_cases = [
        json!({"type": "transfer", "amount": "10.00", "date": "2026-12-04", "custodian_id": revolut}),
        json!({"type": "transfer", "amount": "10.00", "date": "2026-12-04", "custodian_id": revolut, "custodian_to_id": revolut}),
        json!({"type": "transfer", "amount": "10.00", "date": "2026-12-04", "custodian_id": revolut, "custodian_to_id": bitso, "category_id": category}),
    ];
    for body in invalid_transfer_cases {
        let (status, response) = call(
            &app,
            "POST",
            "/api/v1/transactions",
            Some(&token),
            Some(body.clone()),
        )
        .await;
        assert_eq!(
            status,
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "{body}"
        );
        assert_eq!(response["code"], "invalid_transfer", "{body}");
    }

    let validation_cases = [
        json!({"type": "expense", "amount": "0", "date": "2026-12-04"}),
        json!({"type": "expense", "amount": "-1.00", "date": "2026-12-04"}),
        json!({"type": "expense", "amount": "1.001", "date": "2026-12-04"}),
        json!({"type": "expense", "amount": "10.00", "date": "2026-12-04", "custodian_to_id": revolut}),
        json!({"type": "expense", "amount": "10.00", "date": "not-a-date"}),
        json!({"type": "other", "amount": "10.00", "date": "2026-12-04"}),
        json!({"type": "expense", "amount": "10.00", "date": "2026-12-04", "currency": "USD"}),
    ];
    for body in validation_cases {
        let (status, response) = call(
            &app,
            "POST",
            "/api/v1/transactions",
            Some(&token),
            Some(body.clone()),
        )
        .await;
        assert_eq!(
            status,
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "{body}"
        );
        assert_eq!(response["code"], "validation_error", "{body}");
    }

    for body in [
        json!({"type": "expense", "amount": 10, "date": "2026-12-04"}),
        json!({"type": "expense", "amount": "10.00", "date": "2026-12-04", "owner_id": unknown}),
        json!({"type": "expense", "amount": "10.00", "date": "2026-12-04", "source": "import"}),
        json!({"type": "expense", "amount": "10.00", "date": "2026-12-04", "status": "pending"}),
    ] {
        let (status, response) = call(
            &app,
            "POST",
            "/api/v1/transactions",
            Some(&token),
            Some(body.clone()),
        )
        .await;
        assert_eq!(
            status,
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "{body}"
        );
        assert_eq!(response["code"], "invalid_body", "{body}");
    }

    let (status, response) = call(
        &app,
        "POST",
        "/api/v1/transactions",
        Some(&token),
        Some(json!({"type": "expense", "amount": "10.00", "date": "2026-12-04", "category_id": unknown})),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["code"], "invalid_reference");

    let (status, response) = call(
        &app,
        "POST",
        "/api/v1/transactions",
        Some(&token),
        Some(json!({"type": "transfer", "amount": "10.00", "date": "2026-12-04", "custodian_id": revolut, "custodian_to_id": unknown})),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["code"], "invalid_reference");

    let transaction = create_transaction(
        &app,
        &token,
        json!({"type": "expense", "amount": "10.00", "date": "2026-12-04"}),
    )
    .await;
    let uri = format!(
        "/api/v1/transactions/{}",
        transaction["id"].as_str().unwrap()
    );
    let (status, response) = call(
        &app,
        "PATCH",
        &uri,
        Some(&token),
        Some(json!({"type": "transfer"})),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["code"], "invalid_transfer");

    let (status, response) = call(
        &app,
        "PATCH",
        &uri,
        Some(&token),
        Some(json!({"owner_id": unknown})),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["code"], "invalid_body");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_update_when_patching_editable_fields_then_changes_are_persisted(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let token = user_token(&state, "owner@example.com").await;
    let category = category_id(&pool, "Cultura").await;
    let revolut = custodian_id(&pool, "Revolut").await;

    let transaction = create_transaction(
        &app,
        &token,
        json!({
            "type": "expense", "amount": "10.00", "date": "2026-12-04",
            "category_id": category, "note": "old"
        }),
    )
    .await;
    let uri = format!(
        "/api/v1/transactions/{}",
        transaction["id"].as_str().unwrap()
    );

    let (status, updated) = call(
        &app,
        "PATCH",
        &uri,
        Some(&token),
        Some(json!({
            "amount": "25.50",
            "date": "2026-11-30",
            "category_id": null,
            "custodian_id": revolut,
            "note": "  new  "
        })),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(decimal(&updated["amount"]), amount("25.50"));
    assert_eq!(updated["date"], "2026-11-30");
    assert!(updated["category_id"].is_null());
    assert_eq!(updated["custodian_id"], json!(revolut));
    assert_eq!(updated["note"], "new");

    let (_, fetched) = call(&app, "GET", &uri, Some(&token), None).await;
    assert_eq!(decimal(&fetched["amount"]), amount("25.50"));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_missing_or_invalid_token_when_calling_transactions_then_401_problem(
    pool: MySqlPool,
) {
    let (app, _) = build_app(pool);
    let id = Uuid::new_v4();
    let requests = [
        ("POST", "/api/v1/transactions".to_string(), Some(json!({}))),
        ("GET", "/api/v1/transactions".to_string(), None),
        ("GET", format!("/api/v1/transactions/{id}"), None),
        (
            "PATCH",
            format!("/api/v1/transactions/{id}"),
            Some(json!({})),
        ),
        ("DELETE", format!("/api/v1/transactions/{id}"), None),
    ];

    for (method, uri, body) in requests {
        let (status, response) = call(&app, method, &uri, None, body.clone()).await;
        assert_eq!(
            status,
            axum::http::StatusCode::UNAUTHORIZED,
            "{method} {uri}"
        );
        assert_eq!(response["status"], 401, "{method} {uri}");
        assert!(response["code"].is_string(), "{method} {uri}");

        let (status, response) = call(&app, method, &uri, Some("not-a-token"), body).await;
        assert_eq!(
            status,
            axum::http::StatusCode::UNAUTHORIZED,
            "{method} {uri}"
        );
        assert_eq!(response["code"], "token_invalid", "{method} {uri}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn given_unknown_or_malformed_id_when_reading_then_not_found_or_validation(pool: MySqlPool) {
    let (app, state) = build_app(pool);
    let token = user_token(&state, "owner@example.com").await;

    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/transactions/{}", Uuid::new_v4()),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "transaction_not_found");

    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/transactions/not-a-uuid",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "validation_error");
}
