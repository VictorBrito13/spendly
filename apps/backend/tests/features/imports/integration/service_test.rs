use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::Arc;

use rust_decimal::Decimal;
use serde_json::json;
use sqlx::MySqlPool;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use spendly_backend::features::imports::application::ports::{MappingUpdate, RowQuery};
use spendly_backend::features::imports::application::service::{RowPatch, RowPatchOperation};
use spendly_backend::features::imports::domain::{
    CanonicalField, DatasetKind, HeaderMapping, ImportError, ImportRowPayload, ImportRowStatus,
    ImportSourceKind, MappingSource, SourceColumn,
};
use spendly_backend::shared::application::ports::import_writer::ImportedOpKind;

use super::support::{
    RecordingInvestmentWriter, RecordingTransactionWriter, build_service, count_rows, create_user,
    investment_service, placeholder_investment, placeholder_transaction, test_config,
    transaction_service, upload,
};

const TX_CSV: &str = "Dia (mm/dd/yyyy),Ingreso,Gasto,Nota,,Categoría del gasto\n\
8/5/2024,300,0,x,,\n\
8/5/2024,0,145,Comida,,Necesario\n";

fn decimal(value: &str) -> Decimal {
    Decimal::from_str(value).unwrap()
}

async fn category_id(pool: &MySqlPool, name: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM categories WHERE name = ?")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn custodian_id(pool: &MySqlPool, name: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM custodians WHERE name = ?")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn manual_mapping(pairs: &[(CanonicalField, &str, u16)]) -> HeaderMapping {
    let mut fields = BTreeMap::new();
    for (field, header, index) in pairs {
        fields.insert(
            *field,
            SourceColumn {
                header: (*header).to_string(),
                index: *index,
                confidence: None,
            },
        );
    }
    HeaderMapping {
        fields,
        warnings: Vec::new(),
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn given_valid_upload_when_parsed_then_batch_rows_and_cells_persist(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let service = build_service(pool.clone());

    let view = upload(&service, owner, DatasetKind::Transactions, TX_CSV).await;
    assert_eq!(view.batch.status.as_str(), "pending_review");
    assert_eq!(view.batch.total_rows, 2);
    assert_eq!(view.batch.duplicate_rows, 0);
    assert_eq!(view.batch.rejected_rows, 0);
    assert_eq!(view.batch.mapping_source, MappingSource::Deterministic);
    assert_eq!(view.batch.header_row, 1);

    let detail = service
        .get_batch(owner, view.batch.id, RowQuery::default())
        .await
        .unwrap();
    assert_eq!(detail.rows.len(), 2);
    assert!(detail.rows.iter().all(|row| row.owner_id == owner));
    assert!(
        detail
            .rows
            .iter()
            .all(|row| row.external_id.starts_with("import:v1:"))
    );
    assert!(
        detail
            .rows
            .iter()
            .all(|row| row.status == ImportRowStatus::New && row.include)
    );

    let cells: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_cells WHERE batch_id = ?")
        .bind(view.batch.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(cells, 3);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_unknown_headers_when_mapping_is_patched_then_rows_are_reextracted(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let service = build_service(pool.clone());
    let csv = "Fecha,Monto,Concepto\n2024-08-05,145,Comida\n";

    let view = upload(&service, owner, DatasetKind::Transactions, csv).await;
    assert_eq!(view.batch.rejected_rows, 1);
    let detail = service
        .get_batch(owner, view.batch.id, RowQuery::default())
        .await
        .unwrap();
    assert_eq!(
        detail.rows[0].error_code.as_deref(),
        Some("missing_mapping")
    );

    let (_batch, headers) = service
        .mapping_headers(owner, view.batch.id, None)
        .await
        .unwrap();
    let mapping = manual_mapping(&[
        (CanonicalField::Date, headers[0].as_str(), 0),
        (CanonicalField::ExpenseAmount, headers[1].as_str(), 1),
        (CanonicalField::Note, headers[2].as_str(), 2),
    ]);
    let updated = service
        .update_mapping(
            owner,
            view.batch.id,
            MappingUpdate {
                header_row: None,
                mapping,
                warnings: Vec::new(),
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.batch.mapping_source, MappingSource::Manual);
    assert_eq!(updated.batch.total_rows, 1);
    assert_eq!(updated.batch.rejected_rows, 0);

    let detail = service
        .get_batch(owner, view.batch.id, RowQuery::default())
        .await
        .unwrap();
    let row = &detail.rows[0];
    assert_eq!(row.status, ImportRowStatus::New);
    match &row.payload {
        ImportRowPayload::Transaction(fields) => {
            assert_eq!(fields.amount.as_ref().unwrap().amount, decimal("145"));
            assert_eq!(fields.note.as_deref(), Some("Comida"));
        }
        ImportRowPayload::Investment(_) => panic!("expected transaction"),
    }
    let cells: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_cells WHERE batch_id = ?")
        .bind(view.batch.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(cells, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_unknown_category_when_bulk_category_fixes_it_then_row_becomes_new(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let service = build_service(pool.clone());
    let csv = "Fecha,Ingreso,Gasto,Nota,Categoría\n2024-08-05,0,145,Comida,Nope\n";
    let view = upload(&service, owner, DatasetKind::Transactions, csv).await;
    assert_eq!(view.batch.rejected_rows, 1);

    let detail = service
        .get_batch(owner, view.batch.id, RowQuery::default())
        .await
        .unwrap();
    assert_eq!(
        detail.rows[0].error_code.as_deref(),
        Some("unknown_category")
    );
    let external_id = detail.rows[0].external_id.clone();
    let category = category_id(&pool, "Necesario").await;

    let updated = service
        .bulk_update_rows(
            owner,
            view.batch.id,
            RowPatch {
                row_ids: vec![detail.rows[0].id],
                operation: RowPatchOperation::Category(Some(category)),
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.batch.rejected_rows, 0);

    let detail = service
        .get_batch(owner, view.batch.id, RowQuery::default())
        .await
        .unwrap();
    assert_eq!(detail.rows[0].status, ImportRowStatus::New);
    assert_eq!(detail.rows[0].category_id, Some(category));
    assert_eq!(detail.rows[0].external_id, external_id);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_investment_row_when_bulk_category_applied_then_invalid_row(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let (service, _writer) = investment_service(pool.clone());
    let csv = "Fecha,Activo,Tipo,Monto Fiat,Monto (Cantidad),Precio Activo (USD),Custodio,Comisión (USD),Notas\n\
2024-08-05,BTC,Compra,1000,0.001,,MEXC,0,\n";
    let view = upload(&service, owner, DatasetKind::Investments, csv).await;
    let detail = service
        .get_batch(owner, view.batch.id, RowQuery::default())
        .await
        .unwrap();
    let category = category_id(&pool, "Necesario").await;
    let error = service
        .bulk_update_rows(
            owner,
            view.batch.id,
            RowPatch {
                row_ids: vec![detail.rows[0].id],
                operation: RowPatchOperation::Category(Some(category)),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(error, ImportError::InvalidRow(_)));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_valid_transactions_when_confirmed_then_target_rows_and_counts(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let service = build_service(pool.clone());
    let view = upload(&service, owner, DatasetKind::Transactions, TX_CSV).await;

    let result = service.confirm_import(owner, view.batch.id).await.unwrap();
    assert_eq!(result.batch.status.as_str(), "confirmed");
    assert_eq!(result.batch.imported_rows, 2);
    assert_eq!(result.batch.rejected_rows, 0);
    assert_eq!(result.skipped_duplicates, 0);
    assert!(result.batch.confirmed_at.is_some());
    assert_eq!(count_rows(&pool, "transactions", owner).await, 2);

    let (source, status, external_id): (String, String, String) = sqlx::query_as(
        "SELECT source, status, external_id FROM transactions WHERE owner_id = ? ORDER BY date LIMIT 1",
    )
    .bind(owner)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(source, "import");
    assert_eq!(status, "confirmed");
    assert!(external_id.starts_with("import:v1:"));

    let cells: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_cells WHERE batch_id = ?")
        .bind(view.batch.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(cells, 0);

    let second = service.confirm_import(owner, view.batch.id).await.unwrap();
    assert_eq!(second.batch.imported_rows, 2);
    assert_eq!(count_rows(&pool, "transactions", owner).await, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_reimport_after_confirm_then_preview_duplicates_and_confirm_writes_zero(
    pool: MySqlPool,
) {
    let owner = create_user(&pool, "owner@example.com").await;
    let service = build_service(pool.clone());
    let first = upload(&service, owner, DatasetKind::Transactions, TX_CSV).await;
    service.confirm_import(owner, first.batch.id).await.unwrap();

    let second = upload(&service, owner, DatasetKind::Transactions, TX_CSV).await;
    assert_eq!(second.batch.duplicate_rows, 2);
    assert_eq!(second.batch.total_rows, 2);
    let detail = service
        .get_batch(owner, second.batch.id, RowQuery::default())
        .await
        .unwrap();
    assert!(
        detail
            .rows
            .iter()
            .all(|row| row.status == ImportRowStatus::Duplicate && !row.include)
    );

    let result = service
        .confirm_import(owner, second.batch.id)
        .await
        .unwrap();
    assert_eq!(result.batch.imported_rows, 0);
    assert_eq!(result.batch.duplicate_rows, 2);
    assert_eq!(count_rows(&pool, "transactions", owner).await, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_pending_same_hash_when_reuploaded_then_duplicate_batch(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let service = build_service(pool.clone());
    let first = upload(&service, owner, DatasetKind::Transactions, TX_CSV).await;
    let error = service
        .upload_and_parse(
            owner,
            spendly_backend::features::imports::UploadInput {
                filename: "again.csv".to_string(),
                bytes: TX_CSV.as_bytes().to_vec(),
                dataset_kind: DatasetKind::Transactions,
                source_kind: ImportSourceKind::SourceCsv,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        ImportError::DuplicateBatch(id) if id == first.batch.id
    ));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_foreign_batch_when_get_patch_confirm_or_cancel_then_not_found(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let other = create_user(&pool, "other@example.com").await;
    let service = build_service(pool.clone());
    let view = upload(&service, owner, DatasetKind::Transactions, TX_CSV).await;
    let detail = service
        .get_batch(owner, view.batch.id, RowQuery::default())
        .await
        .unwrap();

    assert!(matches!(
        service
            .get_batch(other, view.batch.id, RowQuery::default())
            .await,
        Err(ImportError::NotFound)
    ));
    assert!(matches!(
        service
            .bulk_update_rows(
                other,
                view.batch.id,
                RowPatch {
                    row_ids: vec![detail.rows[0].id],
                    operation: RowPatchOperation::Include(false),
                },
            )
            .await,
        Err(ImportError::NotFound)
    ));
    assert!(matches!(
        service.confirm_import(other, view.batch.id).await,
        Err(ImportError::NotFound)
    ));
    assert!(matches!(
        service.cancel_import(other, view.batch.id).await,
        Err(ImportError::NotFound)
    ));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_pending_batch_when_cancelled_then_cells_cleared_and_confirm_invalid(
    pool: MySqlPool,
) {
    let owner = create_user(&pool, "owner@example.com").await;
    let service = build_service(pool.clone());
    let view = upload(&service, owner, DatasetKind::Transactions, TX_CSV).await;
    service.cancel_import(owner, view.batch.id).await.unwrap();

    let batch = service
        .get_batch(owner, view.batch.id, RowQuery::default())
        .await
        .unwrap()
        .batch;
    assert_eq!(batch.status.as_str(), "cancelled");
    let cells: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM import_cells WHERE batch_id = ?")
        .bind(view.batch.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(cells, 0);
    assert!(matches!(
        service.confirm_import(owner, view.batch.id).await,
        Err(ImportError::InvalidState)
    ));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_file_over_limit_when_uploaded_then_file_too_large(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let service = build_service(pool.clone());
    let mut bytes = vec![b'a'; 5 * 1024 * 1024 + 1];
    bytes[0] = b'F';
    let error = service
        .upload_and_parse(
            owner,
            spendly_backend::features::imports::UploadInput {
                filename: "big.csv".to_string(),
                bytes,
                dataset_kind: DatasetKind::Transactions,
                source_kind: ImportSourceKind::SourceCsv,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(error, ImportError::FileTooLarge));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_more_than_twenty_thousand_rows_then_too_many_rows(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let service = build_service(pool.clone());
    let mut csv = String::from("Fecha,Ingreso,Gasto,Nota\n");
    for index in 0..20_005 {
        csv.push_str(&format!("2024-08-05,{},0,row {index}\n", index + 1));
    }
    let error = service
        .upload_and_parse(
            owner,
            spendly_backend::features::imports::UploadInput {
                filename: "rows.csv".to_string(),
                bytes: csv.into_bytes(),
                dataset_kind: DatasetKind::Transactions,
                source_kind: ImportSourceKind::SourceCsv,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(error, ImportError::TooManyRows));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_special_investment_types_when_confirmed_then_writer_receives_expected_kinds(
    pool: MySqlPool,
) {
    let owner = create_user(&pool, "owner@example.com").await;
    let (service, writer) = investment_service(pool.clone());
    *writer.target_id.lock().unwrap() = Some(placeholder_investment(&pool, owner).await);
    let csv = "Fecha,Activo,Tipo,Monto Fiat,Monto (Cantidad),Precio Activo (USD),Custodio,Comisión (USD),Notas\n\
2024-08-05,BTC,Compra,1000,0.001,,MEXC,0.44,\n\
2024-08-06,USDT,Venta,,-50,,MEXC,0,Operacion de conversion USDT/USDC\n\
2024-08-06,USDC,Compra,,49.89,0.99,MEXC,0,\n\
2024-08-07,BTC,Bonus,0,0.002,,MEXC,0,\n\
2024-08-08,USDC,Rendimiento,0,1.5,,MEXC,0,\n\
2024-08-09,BTC,Ajuste de cuenta,,-0.5,,MEXC,0,\n\
2024-08-10,USDC,Transferencia,,60.7,,MEXC,0,Origen: Phantom wallet\n";
    let view = upload(&service, owner, DatasetKind::Investments, csv).await;
    assert_eq!(view.batch.rejected_rows, 0, "{:?}", view.batch.mapping);
    let result = service.confirm_import(owner, view.batch.id).await.unwrap();
    assert_eq!(result.batch.imported_rows, 7);
    assert_eq!(result.batch.rejected_rows, 0);

    let phantom = custodian_id(&pool, "Phantom").await;
    let mexc = custodian_id(&pool, "MEXC").await;
    let records = writer.records.lock().unwrap();
    assert_eq!(records.len(), 7);
    let ops: Vec<&ImportedOpKind> = records.iter().map(|(_, op)| &op.kind).collect();
    assert!(ops.contains(&&ImportedOpKind::ConversionOut));
    assert!(ops.contains(&&ImportedOpKind::ConversionIn));
    assert!(ops.contains(&&ImportedOpKind::Bonus));
    assert!(ops.contains(&&ImportedOpKind::Yield));
    assert!(ops.contains(&&ImportedOpKind::Adjustment));

    let conversions: Vec<_> = records
        .iter()
        .filter(|(_, op)| {
            matches!(
                op.kind,
                ImportedOpKind::ConversionIn | ImportedOpKind::ConversionOut
            )
        })
        .collect();
    assert_eq!(conversions.len(), 2);
    assert_eq!(
        conversions[0].1.conversion_id,
        conversions[1].1.conversion_id
    );
    assert!(conversions[0].1.conversion_id.is_some());

    let adjustment = records
        .iter()
        .find(|(_, op)| op.kind == ImportedOpKind::Adjustment)
        .unwrap();
    assert_eq!(adjustment.1.quantity, decimal("-0.5"));
    assert_eq!(adjustment.1.note.as_deref(), Some("Ajuste de cuenta"));

    let transfer = records
        .iter()
        .find(|(_, op)| op.kind == ImportedOpKind::Transfer)
        .unwrap();
    assert_eq!(transfer.1.custodian_id, Some(phantom));
    assert_eq!(transfer.1.custodian_to_id, Some(mexc));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_transaction_rows_when_confirmed_then_income_and_expense_kinds(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let (service, writer) = transaction_service(pool.clone());
    *writer.target_id.lock().unwrap() = Some(placeholder_transaction(&pool, owner).await);
    let view = upload(&service, owner, DatasetKind::Transactions, TX_CSV).await;
    service.confirm_import(owner, view.batch.id).await.unwrap();

    let records = writer.records.lock().unwrap();
    assert_eq!(records.len(), 2);
    assert!(
        records
            .iter()
            .any(|(_, tx)| tx.kind == spendly_backend::shared::application::ports::import_writer::ImportedTransactionKind::Income)
    );
    assert!(
        records
            .iter()
            .any(|(_, tx)| tx.kind == spendly_backend::shared::application::ports::import_writer::ImportedTransactionKind::Expense)
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn given_explicit_type_and_transfer_fields_then_transfer_shape(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let (service, writer) = transaction_service(pool.clone());
    *writer.target_id.lock().unwrap() = Some(placeholder_transaction(&pool, owner).await);
    let csv = "Fecha,Ingreso,Gasto,Nota,Tipo,Origen,Destino\n\
2024-08-05,500,0,traspaso,transferencia,Phantom,MEXC\n";
    let view = upload(&service, owner, DatasetKind::Transactions, csv).await;
    assert_eq!(view.batch.rejected_rows, 0);
    let result = service.confirm_import(owner, view.batch.id).await.unwrap();
    assert_eq!(result.batch.imported_rows, 1);
    let phantom = custodian_id(&pool, "Phantom").await;
    let mexc = custodian_id(&pool, "MEXC").await;
    let records = writer.records.lock().unwrap();
    let transaction = &records[0].1;
    assert_eq!(
        transaction.kind,
        spendly_backend::shared::application::ports::import_writer::ImportedTransactionKind::Transfer
    );
    assert_eq!(transaction.custodian_id, Some(phantom));
    assert_eq!(transaction.custodian_to_id, Some(mexc));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_invalid_row_when_confirmed_then_rejected_with_stable_code(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let (service, writer) = transaction_service(pool.clone());
    *writer.target_id.lock().unwrap() = Some(placeholder_transaction(&pool, owner).await);
    let csv = "Fecha,Ingreso,Gasto,Nota\n2024-08-05,10,0,ok\nnot-a-date,10,0,bad\n";
    let view = upload(&service, owner, DatasetKind::Transactions, csv).await;
    assert_eq!(view.batch.rejected_rows, 1);
    let result = service.confirm_import(owner, view.batch.id).await.unwrap();
    assert_eq!(result.batch.imported_rows, 1);
    assert_eq!(result.batch.rejected_rows, 1);
    assert_eq!(result.rejected.len(), 1);
    assert_eq!(
        result.rejected[0].error_code.as_deref(),
        Some("invalid_date")
    );
    assert_eq!(writer.records.lock().unwrap().len(), 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_fixture_totals_when_confirmed_then_monthly_sums_match(pool: MySqlPool) {
    let owner = create_user(&pool, "owner@example.com").await;
    let service = build_service(pool.clone());
    let csv = "Fecha,Ingreso,Gasto,Nota,Categoría\n\
2025-09-01,7710,0,Ingreso,\n\
2025-09-02,0,1500.50,Renta,Necesario\n\
2025-09-03,0,1586.26,Comida,Necesario\n";
    let view = upload(&service, owner, DatasetKind::Transactions, csv).await;
    service.confirm_import(owner, view.batch.id).await.unwrap();

    let (income, expense): (Decimal, Decimal) = sqlx::query_as(
        "SELECT \
         COALESCE(SUM(CASE WHEN type = 'income' THEN amount ELSE 0 END), 0), \
         COALESCE(SUM(CASE WHEN type = 'expense' THEN amount ELSE 0 END), 0) \
         FROM transactions WHERE owner_id = ? AND date >= '2025-09-01' AND date < '2025-10-01'",
    )
    .bind(owner)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(income, decimal("7710"));
    assert_eq!(expense, decimal("3086.76"));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_ai_invalid_json_when_uploading_then_deterministic_fallback_with_warning(
    pool: MySqlPool,
) {
    let owner = create_user(&pool, "owner@example.com").await;
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "choices": [{"message": {"content": "this is not json"}}]
        })))
        .mount(&server)
        .await;

    let mut config = test_config();
    config.import_mapper_provider = "openai_compatible".to_string();
    config.import_mapper_base_url = server.uri();
    config.import_mapper_api_key = Some("test-key".to_string());
    let service = spendly_backend::features::imports::build(
        pool.clone(),
        Arc::new(RecordingTransactionWriter::default()),
        Arc::new(RecordingInvestmentWriter::default()),
        &config,
    );

    let csv = "Fecha,Monto,Concepto\n2024-08-05,145,Comida\n";
    let view = service
        .upload_and_parse(
            owner,
            spendly_backend::features::imports::UploadInput {
                filename: "gastos.csv".to_string(),
                bytes: csv.as_bytes().to_vec(),
                dataset_kind: DatasetKind::Transactions,
                source_kind: ImportSourceKind::SourceCsv,
            },
        )
        .await
        .unwrap();
    assert_eq!(view.batch.mapping_source, MappingSource::Deterministic);
    assert!(
        view.batch
            .mapping
            .warnings
            .iter()
            .any(|warning| warning.code == "mapping_ai_failed")
    );
    assert_eq!(view.batch.rejected_rows, 1);

    let requests = server.received_requests().await.unwrap();
    let body = String::from_utf8(requests[0].body.clone()).unwrap();
    assert!(body.contains("Fecha"));
    assert!(body.contains("Monto"));
    assert!(!body.contains("Comida"));
    assert!(!body.contains("gastos.csv"));
}
