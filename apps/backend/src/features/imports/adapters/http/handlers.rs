use std::sync::Arc;

use axum::Json;
use axum::extract::multipart::{Multipart, MultipartRejection};
use axum::extract::{Extension, Path, Query};
use axum::http::StatusCode;
use uuid::Uuid;

use super::ImportHttpError;
use super::dto::{
    ConfirmImportResponse, GetImportQuery, ImportBatchResponse, ImportDetailResponse,
    ImportHistoryResponse, ListImportsQuery, PatchMappingRequest, PatchRowsRequest,
    mapping_from_response, row_status,
};
use crate::features::auth::adapters::http::AuthUser;
use crate::features::imports::application::ports::{MappingUpdate, RowQuery};
use crate::features::imports::application::service::{
    ImportService, RowPatch, RowPatchOperation, UploadInput,
};
use crate::features::imports::domain::{
    DatasetKind, ImportError, ImportSourceKind, MAX_UPLOAD_BYTES, MappingWarning,
};
use crate::shared::error::AppError;

pub async fn upload(
    Extension(service): Extension<Arc<ImportService>>,
    auth: AuthUser,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<(StatusCode, Json<ImportBatchResponse>), ImportHttpError> {
    let mut multipart = multipart.map_err(|_| invalid_body("invalid multipart body"))?;
    let mut file: Option<(Option<String>, Option<String>, Vec<u8>)> = None;
    let mut dataset_kind: Option<String> = None;
    let mut source_kind: Option<String> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| invalid_body("could not read the multipart body"))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "file" => {
                if file.is_some() {
                    return Err(invalid_body("only one file is allowed").into());
                }
                let filename = field.file_name().map(str::to_string);
                let content_type = field.content_type().map(str::to_string);
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|_| invalid_body("could not read the uploaded file"))?;
                if bytes.len() > MAX_UPLOAD_BYTES {
                    return Err(ImportError::FileTooLarge.into());
                }
                if let Some(content_type) = &content_type
                    && !allowed_mime(content_type)
                {
                    return Err(ImportError::UnsupportedFile.into());
                }
                file = Some((filename, content_type, bytes.to_vec()));
            }
            "dataset_kind" => {
                dataset_kind = Some(
                    field
                        .text()
                        .await
                        .map_err(|_| invalid_body("could not read dataset_kind"))?,
                );
            }
            "source_kind" => {
                source_kind = Some(
                    field
                        .text()
                        .await
                        .map_err(|_| invalid_body("could not read source_kind"))?,
                );
            }
            _ => return Err(invalid_body("unsupported multipart field").into()),
        }
    }

    let (filename, _content_type, bytes) = file.ok_or_else(|| invalid_body("file is required"))?;
    let dataset_raw = dataset_kind.ok_or_else(|| invalid_body("dataset_kind is required"))?;
    let dataset_kind = DatasetKind::parse(&dataset_raw)
        .ok_or_else(|| invalid_body("dataset_kind must be transactions or investments"))?;
    let source_kind = match source_kind.as_deref().map(str::trim) {
        Some("") | None => ImportSourceKind::SourceCsv,
        Some(raw) => ImportSourceKind::parse(raw)
            .ok_or_else(|| invalid_body("source_kind must be sheets_export or source_csv"))?,
    };

    let view = service
        .upload_and_parse(
            auth.id,
            UploadInput {
                filename: filename.unwrap_or_else(|| "import.csv".to_string()),
                bytes,
                dataset_kind,
                source_kind,
            },
        )
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ImportBatchResponse::from(&view.batch)),
    ))
}

pub async fn list(
    Extension(service): Extension<Arc<ImportService>>,
    auth: AuthUser,
    query: Result<Query<ListImportsQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Json<ImportHistoryResponse>, ImportHttpError> {
    let Query(query) = query.map_err(|_| invalid_body("invalid query string"))?;
    let status = match query
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        None => None,
        Some(raw) => Some(
            crate::features::imports::domain::ImportStatus::parse(raw)
                .ok_or_else(|| invalid_body("unknown import status"))?,
        ),
    };
    let page = service
        .list_history(auth.id, status, query.cursor, Some(query.limit()))
        .await?;
    Ok(Json(ImportHistoryResponse::from(page)))
}

pub async fn get(
    Extension(service): Extension<Arc<ImportService>>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    query: Result<Query<GetImportQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Json<ImportDetailResponse>, ImportHttpError> {
    let Query(query) = query.map_err(|_| invalid_body("invalid query string"))?;
    let status = match query
        .row_status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        None => None,
        Some(raw) => Some(row_status(raw).ok_or_else(|| invalid_body("unknown row status"))?),
    };
    let detail = service
        .get_batch(
            auth.id,
            id,
            RowQuery {
                status,
                q: query.q.clone(),
                cursor: query.row_cursor,
                limit: query.limit(),
            },
        )
        .await?;
    let headers = service
        .mapping_headers(auth.id, id, None)
        .await
        .map(|(_, headers)| headers)
        .unwrap_or_default();
    let mut response = ImportDetailResponse::from(detail);
    response.headers = headers;
    Ok(Json(response))
}

pub async fn patch_mapping(
    Extension(service): Extension<Arc<ImportService>>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    body: Result<Json<PatchMappingRequest>, axum::extract::rejection::JsonRejection>,
) -> Result<Json<ImportBatchResponse>, ImportHttpError> {
    let Json(body) = body.map_err(|_| invalid_body("invalid request body"))?;
    let (_batch, headers) = service
        .mapping_headers(auth.id, id, body.header_row)
        .await?;
    let mapping = mapping_from_response(&body.mapping, &headers)?;
    let view = service
        .update_mapping(
            auth.id,
            id,
            MappingUpdate {
                header_row: body.header_row,
                mapping,
                warnings: Vec::<MappingWarning>::new(),
            },
        )
        .await?;
    Ok(Json(ImportBatchResponse::from(&view.batch)))
}

pub async fn patch_rows(
    Extension(service): Extension<Arc<ImportService>>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    body: Result<Json<PatchRowsRequest>, axum::extract::rejection::JsonRejection>,
) -> Result<Json<ImportBatchResponse>, ImportHttpError> {
    let Json(body) = body.map_err(|_| invalid_body("invalid request body"))?;
    let operation = match (body.category_id, body.include) {
        (Some(category_id), None) => RowPatchOperation::Category(category_id),
        (None, Some(include)) => RowPatchOperation::Include(include),
        _ => {
            return Err(AppError::Validation {
                code: "validation_error",
                message: "exactly one of category_id or include must be provided".into(),
            }
            .into());
        }
    };
    let view = service
        .bulk_update_rows(
            auth.id,
            id,
            RowPatch {
                row_ids: body.row_ids,
                operation,
            },
        )
        .await?;
    Ok(Json(ImportBatchResponse::from(&view.batch)))
}

pub async fn confirm(
    Extension(service): Extension<Arc<ImportService>>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ConfirmImportResponse>, ImportHttpError> {
    let result = service.confirm_import(auth.id, id).await?;
    Ok(Json(ConfirmImportResponse::from(result)))
}

pub async fn cancel(
    Extension(service): Extension<Arc<ImportService>>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ImportHttpError> {
    service.cancel_import(auth.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn invalid_body(message: &str) -> AppError {
    AppError::Validation {
        code: "invalid_body",
        message: message.to_string(),
    }
}

fn allowed_mime(content_type: &str) -> bool {
    let mime = content_type
        .split(';')
        .next()
        .unwrap_or(content_type)
        .trim()
        .to_ascii_lowercase();
    matches!(
        mime.as_str(),
        "text/csv"
            | "application/csv"
            | "text/plain"
            | "application/vnd.ms-excel"
            | "application/octet-stream"
    )
}
