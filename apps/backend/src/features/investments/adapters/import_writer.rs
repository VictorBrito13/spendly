use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::features::investments::application::{
    ImportOperationInput, InvestmentApplicationError, InvestmentsService,
};
use crate::features::investments::domain::InvestmentOpType;
use crate::shared::application::ports::import_writer::{
    ImportWriteError, ImportedInvestmentOp, ImportedOpKind, InvestmentOpWriter, WrittenRecord,
};

pub struct InvestmentImportWriter {
    service: Arc<InvestmentsService>,
}

impl InvestmentImportWriter {
    pub fn new(service: Arc<InvestmentsService>) -> Self {
        Self { service }
    }
}

fn map_kind(kind: ImportedOpKind) -> InvestmentOpType {
    match kind {
        ImportedOpKind::Buy => InvestmentOpType::Buy,
        ImportedOpKind::Sell => InvestmentOpType::Sell,
        ImportedOpKind::Transfer => InvestmentOpType::Transfer,
        ImportedOpKind::Bonus => InvestmentOpType::Bonus,
        ImportedOpKind::Yield => InvestmentOpType::Yield,
        ImportedOpKind::Adjustment => InvestmentOpType::Adjustment,
        ImportedOpKind::ConversionIn => InvestmentOpType::ConversionIn,
        ImportedOpKind::ConversionOut => InvestmentOpType::ConversionOut,
    }
}

#[async_trait]
impl InvestmentOpWriter for InvestmentImportWriter {
    async fn create_imported(
        &self,
        owner_id: Uuid,
        input: ImportedInvestmentOp,
    ) -> Result<WrittenRecord, ImportWriteError> {
        let input = ImportOperationInput {
            date: input.date,
            asset_id: input.asset_id,
            op_type: map_kind(input.kind),
            quantity: input.quantity,
            fiat_amount: input.fiat_amount,
            fiat_currency: input.fiat_currency,
            price_usd: input.price_usd,
            fee_usd: input.fee_usd,
            custodian_id: input.custodian_id,
            custodian_to_id: input.custodian_to_id,
            conversion_id: input.conversion_id,
            note: input.note,
            external_id: input.external_id,
        };

        match self
            .service
            .create_operation_from_import(owner_id, input)
            .await
        {
            Ok(op) => Ok(WrittenRecord { id: op.id }),
            Err(InvestmentApplicationError::Duplicate) => Err(ImportWriteError::Duplicate),
            Err(InvestmentApplicationError::AssetNotFound) => Err(
                ImportWriteError::InvalidReference("unknown asset".to_string()),
            ),
            Err(InvestmentApplicationError::CustodianNotFound) => Err(
                ImportWriteError::InvalidReference("unknown custodian".to_string()),
            ),
            Err(error @ InvestmentApplicationError::InsufficientPosition)
            | Err(error @ InvestmentApplicationError::InvalidTransfer(_))
            | Err(error @ InvestmentApplicationError::InvalidOperation(_))
            | Err(error @ InvestmentApplicationError::UnsupportedCurrency(_))
            | Err(error @ InvestmentApplicationError::Validation(_)) => {
                Err(ImportWriteError::Validation(error.to_string()))
            }
            Err(InvestmentApplicationError::NotFound)
            | Err(InvestmentApplicationError::Forbidden) => Err(
                ImportWriteError::InvalidReference("target not writable".to_string()),
            ),
            Err(InvestmentApplicationError::Internal) => Err(ImportWriteError::Internal(
                "investment write failed".to_string(),
            )),
        }
    }
}
