use std::sync::Arc;

use async_trait::async_trait;
use sqlx::MySqlPool;
use uuid::Uuid;

use spendly_backend::features::imports::application::service::ImportService;
use spendly_backend::features::imports::{DatasetKind, ImportSourceKind, UploadInput};
use spendly_backend::features::investments::adapters::import_writer::InvestmentImportWriter;
use spendly_backend::features::transactions::adapters::import_writer::TransactionImportWriter;
use spendly_backend::shared::application::ports::import_writer::{
    ImportWriteError, ImportedInvestmentOp, ImportedTransaction, InvestmentOpWriter,
    TransactionWriter, WrittenRecord,
};
use spendly_backend::shared::config::Config;

pub fn test_config() -> Config {
    Config {
        database_url: "mysql://root:root@localhost:3306/spendly".to_string(),
        port: 0,
        environment: "test".to_string(),
        jwt_secret: "test-secret".to_string(),
        access_token_ttl_secs: 900,
        refresh_token_ttl_secs: 604_800,
        bootstrap_admin_email: None,
        bootstrap_admin_password: None,
        cmc_api_key: None,
        coingecko_api_key: None,
        coingecko_base_url: "http://localhost".to_string(),
        frankfurter_base_url: "http://localhost".to_string(),
        price_refresh_hours: 0,
        price_provider_order: "cmc,coingecko".to_string(),
        price_fx_provider_order: "cmc,coingecko,frankfurter".to_string(),
        import_mapper_provider: "deterministic".to_string(),
        import_mapper_base_url: "http://localhost".to_string(),
        import_mapper_api_key: None,
        import_mapper_model: Some("test".to_string()),
        import_mapper_http_referer: None,
        import_mapper_app_title: None,
        import_mapper_timeout_secs: 5,
        capture_provider: "disabled".to_string(),
        capture_base_url: "http://localhost".to_string(),
        capture_api_key: None,
        capture_model: Some("test".to_string()),
        capture_timeout_secs: 5,
        capture_max_image_bytes: 1024,
        capture_http_referer: None,
        capture_app_title: None,
        capture_rate_limit_per_hour: 1000,
        companion_provider: "disabled".to_string(),
        companion_base_url: "http://localhost".to_string(),
        companion_api_key: None,
        companion_model: Some("test".to_string()),
        companion_timeout_secs: 5,
        companion_history_turns: 20,
        companion_max_message_chars: 2000,
        companion_rate_limit_per_hour: 1000,
        companion_http_referer: None,
        companion_app_title: None,
    }
}

pub fn build_service(pool: MySqlPool) -> Arc<ImportService> {
    let transactions = spendly_backend::features::transactions::build(pool.clone());
    let investments = spendly_backend::features::investments::build(pool.clone());
    build_service_with(
        pool,
        Arc::new(TransactionImportWriter::new(transactions)),
        Arc::new(InvestmentImportWriter::new(investments)),
    )
}

pub fn build_service_with(
    pool: MySqlPool,
    transaction_writer: Arc<dyn TransactionWriter>,
    investment_writer: Arc<dyn InvestmentOpWriter>,
) -> Arc<ImportService> {
    spendly_backend::features::imports::build(
        pool,
        transaction_writer,
        investment_writer,
        &test_config(),
    )
}

pub async fn create_user(pool: &MySqlPool, email: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, email, password_hash) VALUES (?, ?, 'test-hash')")
        .bind(id)
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
    id
}

pub async fn upload(
    service: &ImportService,
    owner: Uuid,
    dataset: DatasetKind,
    csv: &str,
) -> spendly_backend::features::imports::ImportBatchView {
    service
        .upload_and_parse(
            owner,
            UploadInput {
                filename: "fixture.csv".to_string(),
                bytes: csv.as_bytes().to_vec(),
                dataset_kind: dataset,
                source_kind: ImportSourceKind::SourceCsv,
            },
        )
        .await
        .unwrap()
}

pub async fn count_rows(pool: &MySqlPool, table: &str, owner: Uuid) -> i64 {
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE owner_id = ?");
    sqlx::query_scalar(&sql)
        .bind(owner)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[derive(Default)]
pub struct RecordingTransactionWriter {
    pub records: std::sync::Mutex<Vec<(Uuid, ImportedTransaction)>>,
    pub seen: std::sync::Mutex<std::collections::HashSet<String>>,
    /// Optional existing target row id so foreign keys stay valid in tests.
    pub target_id: std::sync::Mutex<Option<Uuid>>,
}

#[async_trait]
impl TransactionWriter for RecordingTransactionWriter {
    async fn create_imported(
        &self,
        owner_id: Uuid,
        input: ImportedTransaction,
    ) -> Result<WrittenRecord, ImportWriteError> {
        let mut seen = self.seen.lock().unwrap();
        if !seen.insert(input.external_id.clone()) {
            return Err(ImportWriteError::Duplicate);
        }
        self.records.lock().unwrap().push((owner_id, input));
        let id = self.target_id.lock().unwrap().unwrap_or_else(Uuid::new_v4);
        Ok(WrittenRecord { id })
    }
}

#[derive(Default)]
pub struct RecordingInvestmentWriter {
    pub records: std::sync::Mutex<Vec<(Uuid, ImportedInvestmentOp)>>,
    pub target_id: std::sync::Mutex<Option<Uuid>>,
}

#[async_trait]
impl InvestmentOpWriter for RecordingInvestmentWriter {
    async fn create_imported(
        &self,
        owner_id: Uuid,
        input: ImportedInvestmentOp,
    ) -> Result<WrittenRecord, ImportWriteError> {
        self.records.lock().unwrap().push((owner_id, input));
        let id = self.target_id.lock().unwrap().unwrap_or_else(Uuid::new_v4);
        Ok(WrittenRecord { id })
    }
}

pub async fn placeholder_transaction(pool: &MySqlPool, owner: Uuid) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO transactions (id, owner_id, date, type, amount, currency, source, status) \
         VALUES (?, ?, '2024-01-01', 'income', 1, 'MXN', 'manual', 'confirmed')",
    )
    .bind(id)
    .bind(owner)
    .execute(pool)
    .await
    .unwrap();
    id
}

pub async fn placeholder_investment(pool: &MySqlPool, owner: Uuid) -> Uuid {
    let id = Uuid::new_v4();
    let asset: Uuid = sqlx::query_scalar("SELECT id FROM assets WHERE symbol = 'MXN'")
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO investment_ops (id, owner_id, date, asset_id, type, quantity, fee_usd, source) \
         VALUES (?, ?, '2024-01-01', ?, 'buy', 1, 0, 'manual')",
    )
    .bind(id)
    .bind(owner)
    .bind(asset)
    .execute(pool)
    .await
    .unwrap();
    id
}

pub fn investment_service(pool: MySqlPool) -> (Arc<ImportService>, Arc<RecordingInvestmentWriter>) {
    let writer = Arc::new(RecordingInvestmentWriter::default());
    let service = build_service_with(
        pool,
        Arc::new(RecordingTransactionWriter::default()),
        writer.clone(),
    );
    (service, writer)
}

pub fn transaction_service(
    pool: MySqlPool,
) -> (Arc<ImportService>, Arc<RecordingTransactionWriter>) {
    let writer = Arc::new(RecordingTransactionWriter::default());
    let service = build_service_with(
        pool,
        writer.clone(),
        Arc::new(RecordingInvestmentWriter::default()),
    );
    (service, writer)
}
