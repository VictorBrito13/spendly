use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::MySqlPool;
use uuid::Uuid;

use spendly_backend::features::transactions::application::ports::PageRequest;
use spendly_backend::features::transactions::domain::{
    ImportTransactionInput, NewTransaction, TransactionError, TransactionType,
};
use spendly_backend::shared::domain::money::{Currency, Money};

use super::common::{PASSWORD, build_app, category_id, custodian_id};

fn date(value: &str) -> NaiveDate {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
}

fn amount(value: &str) -> Decimal {
    Decimal::from_str_exact(value).unwrap()
}

async fn create_user(pool: &MySqlPool, email: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, email, password_hash) VALUES (?, ?, 'test-hash')")
        .bind(id)
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
    id
}

fn expense(value: &str) -> NewTransaction {
    NewTransaction {
        date: date("2026-12-04"),
        transaction_type: TransactionType::Expense,
        money: Money::new(amount(value), Currency::Mxn),
        category_id: None,
        note: None,
        custodian_id: None,
        custodian_to_id: None,
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn given_same_owner_source_external_id_when_importing_twice_then_duplicate(pool: MySqlPool) {
    let (_, state) = build_app(pool.clone());
    let owner = create_user(&pool, "owner@example.com").await;
    let input = ImportTransactionInput {
        date: date("2026-12-01"),
        transaction_type: TransactionType::Expense,
        money: Money::new(amount("10.00"), Currency::Mxn),
        category_id: None,
        note: None,
        custodian_id: None,
        custodian_to_id: None,
        external_id: Some("same-id".into()),
    };

    state
        .transactions
        .create_from_import(owner, input.clone())
        .await
        .unwrap();
    let result = state.transactions.create_from_import(owner, input).await;
    assert!(matches!(result, Err(TransactionError::DuplicateExternalId)));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_different_owners_when_importing_same_external_id_then_allowed(pool: MySqlPool) {
    let (_, state) = build_app(pool.clone());
    let owner_a = create_user(&pool, "a@example.com").await;
    let owner_b = create_user(&pool, "b@example.com").await;
    let input = ImportTransactionInput {
        date: date("2026-12-01"),
        transaction_type: TransactionType::Expense,
        money: Money::new(amount("10.00"), Currency::Mxn),
        category_id: None,
        note: None,
        custodian_id: None,
        custodian_to_id: None,
        external_id: Some("shared-id".into()),
    };

    state
        .transactions
        .create_from_import(owner_a, input.clone())
        .await
        .unwrap();
    state
        .transactions
        .create_from_import(owner_b, input)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "./migrations")]
async fn given_manual_rows_without_external_id_when_created_twice_then_allowed(pool: MySqlPool) {
    let (_, state) = build_app(pool.clone());
    let owner = create_user(&pool, "owner@example.com").await;

    state
        .transactions
        .create(owner, expense("10.00"))
        .await
        .unwrap();
    state
        .transactions
        .create(owner, expense("20.00"))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "./migrations")]
async fn given_soft_deleted_imported_row_when_reimported_then_still_duplicate(pool: MySqlPool) {
    let (_, state) = build_app(pool.clone());
    let owner = create_user(&pool, "owner@example.com").await;
    let input = ImportTransactionInput {
        date: date("2026-12-01"),
        transaction_type: TransactionType::Expense,
        money: Money::new(amount("10.00"), Currency::Mxn),
        category_id: None,
        note: None,
        custodian_id: None,
        custodian_to_id: None,
        external_id: Some("kept-after-delete".into()),
    };

    let transaction = state
        .transactions
        .create_from_import(owner, input.clone())
        .await
        .unwrap();
    state
        .transactions
        .delete(owner, transaction.id)
        .await
        .unwrap();
    let result = state.transactions.create_from_import(owner, input).await;
    assert!(matches!(result, Err(TransactionError::DuplicateExternalId)));

    let deleted_at: Option<chrono::DateTime<chrono::Utc>> =
        sqlx::query_scalar("SELECT deleted_at FROM transactions WHERE id = ?")
            .bind(transaction.id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(deleted_at.is_some());
}

#[sqlx::test(migrations = "./migrations")]
async fn given_unknown_catalog_references_when_creating_then_invalid_reference(pool: MySqlPool) {
    let (_, state) = build_app(pool.clone());
    let owner = create_user(&pool, "owner@example.com").await;

    let unknown = Uuid::new_v4();
    let mut with_category = expense("10.00");
    with_category.category_id = Some(unknown);
    assert!(matches!(
        state.transactions.create(owner, with_category).await,
        Err(TransactionError::InvalidReference)
    ));

    let mut with_custodian = expense("10.00");
    with_custodian.custodian_id = Some(unknown);
    assert!(matches!(
        state.transactions.create(owner, with_custodian).await,
        Err(TransactionError::InvalidReference)
    ));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_transfer_when_persisted_then_from_and_to_are_stored(pool: MySqlPool) {
    let (_, state) = build_app(pool.clone());
    let owner = create_user(&pool, "owner@example.com").await;
    let from = custodian_id(&pool, "Revolut").await;
    let to = custodian_id(&pool, "Bitso").await;

    let transaction = state
        .transactions
        .create(
            owner,
            NewTransaction {
                date: date("2026-12-03"),
                transaction_type: TransactionType::Transfer,
                money: Money::new(amount("300.00"), Currency::Mxn),
                category_id: None,
                note: Some("move funds".into()),
                custodian_id: Some(from),
                custodian_to_id: Some(to),
            },
        )
        .await
        .unwrap();

    let stored = state.transactions.get(owner, transaction.id).await.unwrap();
    assert_eq!(stored.custodian_id, Some(from));
    assert_eq!(stored.custodian_to_id, Some(to));
    assert!(stored.is_transfer());
    assert!(!stored.counts_as_spending(None));
    assert!(!stored.counts_as_income());
}

#[sqlx::test(migrations = "./migrations")]
async fn given_expense_income_and_transfer_when_aggregating_then_transfer_is_excluded(
    pool: MySqlPool,
) {
    let (_, state) = build_app(pool.clone());
    let owner = create_user(&pool, "owner@example.com").await;
    let category = category_id(&pool, "Necesario").await;
    let revolut = custodian_id(&pool, "Revolut").await;
    let bitso = custodian_id(&pool, "Bitso").await;

    for input in [
        NewTransaction {
            date: date("2026-12-01"),
            transaction_type: TransactionType::Expense,
            money: Money::new(amount("100.00"), Currency::Mxn),
            category_id: Some(category),
            note: None,
            custodian_id: None,
            custodian_to_id: None,
        },
        NewTransaction {
            date: date("2026-12-02"),
            transaction_type: TransactionType::Income,
            money: Money::new(amount("500.00"), Currency::Mxn),
            category_id: None,
            note: None,
            custodian_id: None,
            custodian_to_id: None,
        },
        NewTransaction {
            date: date("2026-12-03"),
            transaction_type: TransactionType::Transfer,
            money: Money::new(amount("300.00"), Currency::Mxn),
            category_id: None,
            note: None,
            custodian_id: Some(revolut),
            custodian_to_id: Some(bitso),
        },
    ] {
        state.transactions.create(owner, input).await.unwrap();
    }

    let spending: Decimal = sqlx::query_scalar(
        r#"SELECT COALESCE(SUM(t.amount), 0)
           FROM transactions t
           LEFT JOIN categories c ON c.id = t.category_id
           WHERE t.owner_id = ? AND t.deleted_at IS NULL AND t.type = 'expense'
             AND (t.category_id IS NULL OR c.counts_as_real_spending = 1)"#,
    )
    .bind(owner)
    .fetch_one(&pool)
    .await
    .unwrap();
    let income: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0) FROM transactions \
         WHERE owner_id = ? AND deleted_at IS NULL AND type = 'income'",
    )
    .bind(owner)
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(spending, amount("100.00"));
    assert_eq!(income, amount("500.00"));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_deleted_row_when_listing_then_it_is_excluded(pool: MySqlPool) {
    let (_, state) = build_app(pool);
    state
        .auth
        .register("owner@example.com", PASSWORD)
        .await
        .unwrap();
    let owner = state
        .auth
        .login("owner@example.com", PASSWORD)
        .await
        .unwrap()
        .user
        .id;

    let transaction = state
        .transactions
        .create(owner, expense("10.00"))
        .await
        .unwrap();
    let page = state
        .transactions
        .list(owner, Default::default(), PageRequest::default())
        .await
        .unwrap();
    assert_eq!(page.total, 1);

    state
        .transactions
        .delete(owner, transaction.id)
        .await
        .unwrap();
    let page = state
        .transactions
        .list(owner, Default::default(), PageRequest::default())
        .await
        .unwrap();
    assert_eq!(page.total, 0);
    assert!(page.items.is_empty());
}
