pub mod adapters;
pub mod application;
pub mod domain;

use std::sync::Arc;

use sqlx::MySqlPool;

use crate::shared::application::ports::import_writer::{InvestmentOpWriter, TransactionWriter};
use crate::shared::config::Config;
use adapters::parsing::csv::CsvGridParser;
use adapters::parsing::extract::DeterministicRowExtractor;
use adapters::parsing::mapping_deterministic::DeterministicHeaderMapper;
use adapters::parsing::mapping_llm::LlmHeaderMapper;
use adapters::persistence::{MySqlCatalogReader, MySqlImportRepository};
use application::service::{ImportService, SystemClock, TracingAuditSink};

pub use application::ports::RowQuery;
pub use application::service::{
    ConfirmResult, ImportBatchDetail, ImportBatchPage, ImportBatchView, RowPatch,
    RowPatchOperation, UploadInput,
};
pub use domain::{DatasetKind, ImportSourceKind};

/// Builds the import service for the shared `AppState`. The two write ports are
/// implemented by the owning features and wired by `main.rs`.
pub fn build(
    pool: MySqlPool,
    transaction_writer: Arc<dyn TransactionWriter>,
    investment_writer: Arc<dyn InvestmentOpWriter>,
    config: &Config,
) -> Arc<ImportService> {
    let deterministic_mapper = Arc::new(DeterministicHeaderMapper);
    let ai_mapper = if config
        .import_mapper_provider
        .eq_ignore_ascii_case("openai_compatible")
    {
        config.import_mapper_api_key.as_ref().map(|api_key| {
            Arc::new(LlmHeaderMapper::new(
                config.import_mapper_base_url.clone(),
                api_key.clone(),
                config.import_mapper_model.clone(),
                config.import_mapper_timeout_secs,
            )) as Arc<dyn application::ports::HeaderMapper>
        })
    } else {
        None
    };

    Arc::new(ImportService::new(
        Arc::new(MySqlImportRepository::new(pool.clone())),
        Arc::new(MySqlImportRepository::new(pool.clone())),
        Arc::new(MySqlCatalogReader::new(pool)),
        Arc::new(CsvGridParser),
        deterministic_mapper,
        ai_mapper,
        Arc::new(DeterministicRowExtractor),
        transaction_writer,
        investment_writer,
        Arc::new(SystemClock),
        Arc::new(TracingAuditSink),
    ))
}

/// Deterministic-only builder for test harnesses and environments without an AI
/// mapper key.
pub fn build_minimal(
    pool: MySqlPool,
    transaction_writer: Arc<dyn TransactionWriter>,
    investment_writer: Arc<dyn InvestmentOpWriter>,
) -> Arc<ImportService> {
    Arc::new(ImportService::new(
        Arc::new(MySqlImportRepository::new(pool.clone())),
        Arc::new(MySqlImportRepository::new(pool.clone())),
        Arc::new(MySqlCatalogReader::new(pool)),
        Arc::new(CsvGridParser),
        Arc::new(DeterministicHeaderMapper),
        None,
        Arc::new(DeterministicRowExtractor),
        transaction_writer,
        investment_writer,
        Arc::new(SystemClock),
        Arc::new(TracingAuditSink),
    ))
}
