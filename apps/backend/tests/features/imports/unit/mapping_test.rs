use std::time::Duration;

use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use spendly_backend::features::imports::adapters::parsing::mapping_deterministic::propose_mapping;
use spendly_backend::features::imports::adapters::parsing::mapping_llm::LlmHeaderMapper;
use spendly_backend::features::imports::application::ports::HeaderMapper;
use spendly_backend::features::imports::domain::{
    CanonicalField, DatasetKind, HeaderMapping, MappingSource, SourceColumn,
};

fn workbook_headers() -> Vec<String> {
    [
        "Dia (mm/dd/yyyy)",
        "Ingreso",
        "Gasto",
        "Nota",
        "",
        "Categoría del gasto",
        "Semana Inicio",
        "Semana Fin",
        "Ingreso total",
        "Gasto total",
        "Balance semanal",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn investing_headers() -> Vec<String> {
    [
        "Fecha",
        "Activo",
        "Tipo",
        "Monto Fiat",
        "Monto (Cantidad)",
        "Precio Activo (USD)",
        "Custodio",
        "Comisión (USD)",
        "Notas",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

#[test]
fn given_workbook_headers_when_deterministic_matcher_runs_then_no_ai_needed() {
    let proposal = propose_mapping(DatasetKind::Transactions, 2, &workbook_headers());
    assert_eq!(proposal.source, MappingSource::Deterministic);
    assert_eq!(
        proposal.mapping.field(CanonicalField::Date).unwrap().header,
        "Dia (mm/dd/yyyy)"
    );
    assert_eq!(
        proposal
            .mapping
            .field(CanonicalField::ExpenseAmount)
            .unwrap()
            .header,
        "Gasto"
    );
    assert_eq!(
        proposal
            .mapping
            .field(CanonicalField::Category)
            .unwrap()
            .header,
        "Categoría del gasto"
    );
    assert!(proposal.mapping.is_complete(DatasetKind::Transactions));
    assert!(
        proposal
            .mapping
            .fields
            .keys()
            .all(|field| *field != CanonicalField::Date
                || proposal.mapping.field(*field).unwrap().header != "Ingreso total")
    );
}

#[test]
fn given_investing_headers_when_deterministic_matcher_runs_then_required_fields_map() {
    let proposal = propose_mapping(DatasetKind::Investments, 1, &investing_headers());
    assert!(proposal.mapping.is_complete(DatasetKind::Investments));
    assert_eq!(
        proposal
            .mapping
            .field(CanonicalField::Quantity)
            .unwrap()
            .header,
        "Monto (Cantidad)"
    );
    assert_eq!(
        proposal
            .mapping
            .field(CanonicalField::FeeUsd)
            .unwrap()
            .header,
        "Comisión (USD)"
    );
}

#[test]
fn given_unknown_headers_when_deterministic_matcher_runs_then_mapping_is_incomplete() {
    let headers = ["Fecha", "Monto", "Concepto"].map(str::to_string);
    let proposal = propose_mapping(DatasetKind::Transactions, 1, &headers);
    assert!(!proposal.mapping.is_complete(DatasetKind::Transactions));
}

#[test]
fn given_mapping_missing_required_field_when_validated_then_invalid_mapping() {
    let headers = ["Fecha", "Monto"].map(str::to_string);
    let mapping = HeaderMapping {
        fields: std::collections::BTreeMap::from([(
            CanonicalField::Date,
            SourceColumn {
                header: "Fecha".into(),
                index: 0,
                confidence: None,
            },
        )]),
        warnings: Vec::new(),
    };
    let error = mapping
        .validate(DatasetKind::Transactions, &headers)
        .unwrap_err();
    assert!(matches!(
        error,
        spendly_backend::features::imports::domain::ImportError::Parse {
            code: "invalid_mapping",
            ..
        }
    ));
}

#[test]
fn given_out_of_range_or_shared_column_when_validated_then_invalid_mapping() {
    let headers = ["Fecha", "Ingreso"].map(str::to_string);
    let out_of_range = HeaderMapping {
        fields: std::collections::BTreeMap::from([(
            CanonicalField::Date,
            SourceColumn {
                header: "Fecha".into(),
                index: 5,
                confidence: None,
            },
        )]),
        warnings: Vec::new(),
    };
    assert!(
        out_of_range
            .validate(DatasetKind::Transactions, &headers)
            .is_err()
    );

    let shared = HeaderMapping {
        fields: std::collections::BTreeMap::from([
            (
                CanonicalField::Date,
                SourceColumn {
                    header: "Fecha".into(),
                    index: 0,
                    confidence: None,
                },
            ),
            (
                CanonicalField::IncomeAmount,
                SourceColumn {
                    header: "Ingreso".into(),
                    index: 0,
                    confidence: None,
                },
            ),
        ]),
        warnings: Vec::new(),
    };
    assert!(
        shared
            .validate(DatasetKind::Transactions, &headers)
            .is_err()
    );
}

#[tokio::test]
async fn given_ai_mapper_when_headers_are_unknown_then_maps_programmatically_from_headers_only() {
    let server = MockServer::start().await;
    let content = json!({
        "fields": {
            "date": {"header": "Fecha", "confidence": 0.9},
            "expense_amount": {"header": "Monto", "confidence": 0.8},
            "note": {"header": "Concepto", "confidence": 0.7}
        }
    })
    .to_string();
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "choices": [{"message": {"content": content}}]
        })))
        .mount(&server)
        .await;

    let mapper = LlmHeaderMapper::new(server.uri(), "test-key", "test-model", 5);
    let headers = ["Fecha", "Monto", "Concepto"].map(str::to_string);
    let proposal = mapper
        .propose(DatasetKind::Transactions, 1, &headers)
        .await
        .unwrap();
    assert_eq!(proposal.source, MappingSource::Ai);
    assert_eq!(
        proposal.mapping.field(CanonicalField::Date).unwrap().header,
        "Fecha"
    );
    assert_eq!(
        proposal
            .mapping
            .field(CanonicalField::ExpenseAmount)
            .unwrap()
            .header,
        "Monto"
    );

    let requests = server.received_requests().await.unwrap();
    let body = String::from_utf8(requests[0].body.clone()).unwrap();
    assert!(body.contains("Fecha"));
    assert!(body.contains("Monto"));
    assert!(body.contains("Concepto"));
    assert!(body.contains("dataset_kind"));
    assert!(!body.contains("SECRET_ROW_VALUE"));
    assert!(!body.contains("gastos.csv"));
}

#[tokio::test]
async fn given_ai_returns_invalid_json_when_mapping_then_mapping_ai_failed() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "choices": [{"message": {"content": "not a mapping"}}]
        })))
        .mount(&server)
        .await;
    let mapper = LlmHeaderMapper::new(server.uri(), "test-key", "test-model", 5);
    let error = mapper
        .propose(
            DatasetKind::Transactions,
            1,
            &["Fecha".to_string(), "Monto".to_string()],
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        spendly_backend::features::imports::domain::ImportError::Parse {
            code: "mapping_ai_failed",
            ..
        }
    ));
}

#[tokio::test]
async fn given_ai_returns_unknown_header_when_mapping_then_falls_back_with_error() {
    let server = MockServer::start().await;
    let content = json!({
        "fields": {"date": {"header": "NotARealHeader", "confidence": 0.9}}
    })
    .to_string();
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "choices": [{"message": {"content": content}}]
        })))
        .mount(&server)
        .await;
    let mapper = LlmHeaderMapper::new(server.uri(), "test-key", "test-model", 5);
    assert!(
        mapper
            .propose(DatasetKind::Transactions, 1, &["Fecha".to_string()])
            .await
            .is_err()
    );
}

#[tokio::test]
async fn given_ai_times_out_when_mapping_then_error_is_returned() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(1_500))
                .set_body_json(json!({"choices": []})),
        )
        .mount(&server)
        .await;
    let mapper = LlmHeaderMapper::new(server.uri(), "test-key", "test-model", 1);
    let result = mapper
        .propose(DatasetKind::Transactions, 1, &["Fecha".to_string()])
        .await;
    assert!(result.is_err());
}
