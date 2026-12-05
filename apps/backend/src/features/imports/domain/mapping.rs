use std::collections::{BTreeMap, BTreeSet};

use rust_decimal::Decimal;

use super::batch::DatasetKind;
use super::error::ImportError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CanonicalField {
    Date,
    IncomeAmount,
    ExpenseAmount,
    Note,
    Category,
    Custodian,
    TransferFrom,
    TransferTo,
    TransactionType,
    Asset,
    OpType,
    FiatAmount,
    Quantity,
    PriceUsd,
    FeeUsd,
}

impl CanonicalField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Date => "date",
            Self::IncomeAmount => "income_amount",
            Self::ExpenseAmount => "expense_amount",
            Self::Note => "note",
            Self::Category => "category",
            Self::Custodian => "custodian",
            Self::TransferFrom => "transfer_from",
            Self::TransferTo => "transfer_to",
            Self::TransactionType => "transaction_type",
            Self::Asset => "asset",
            Self::OpType => "op_type",
            Self::FiatAmount => "fiat_amount",
            Self::Quantity => "quantity",
            Self::PriceUsd => "price_usd",
            Self::FeeUsd => "fee_usd",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value.trim() {
            "date" => Self::Date,
            "income_amount" => Self::IncomeAmount,
            "expense_amount" => Self::ExpenseAmount,
            "note" => Self::Note,
            "category" => Self::Category,
            "custodian" => Self::Custodian,
            "transfer_from" => Self::TransferFrom,
            "transfer_to" => Self::TransferTo,
            "transaction_type" => Self::TransactionType,
            "asset" => Self::Asset,
            "op_type" => Self::OpType,
            "fiat_amount" => Self::FiatAmount,
            "quantity" => Self::Quantity,
            "price_usd" => Self::PriceUsd,
            "fee_usd" => Self::FeeUsd,
            _ => return None,
        })
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Date => "operation date (ISO, m/d/yyyy, dd/MM/yyyy or Excel serial)",
            Self::IncomeAmount => "income amount (positive money)",
            Self::ExpenseAmount => "expense amount (positive money)",
            Self::Note => "free-text note / description",
            Self::Category => "expense category name",
            Self::Custodian => "account or custodian name",
            Self::TransferFrom => "origin custodian of a transfer",
            Self::TransferTo => "destination custodian of a transfer",
            Self::TransactionType => {
                "transaction type (income/expense/transfer or Spanish equivalents)"
            }
            Self::Asset => "asset symbol (BTC, ETH, ...)",
            Self::OpType => {
                "investment operation type (buy/sell/transfer/bonus/yield/adjustment/conversion)"
            }
            Self::FiatAmount => "fiat (MXN) amount of the operation",
            Self::Quantity => "asset quantity/units",
            Self::PriceUsd => "recorded asset price in USD",
            Self::FeeUsd => "fee in USD",
        }
    }
}

impl DatasetKind {
    pub const fn canonical_fields(self) -> &'static [CanonicalField] {
        match self {
            Self::Transactions => &[
                CanonicalField::Date,
                CanonicalField::IncomeAmount,
                CanonicalField::ExpenseAmount,
                CanonicalField::Note,
                CanonicalField::Category,
                CanonicalField::Custodian,
                CanonicalField::TransferFrom,
                CanonicalField::TransferTo,
                CanonicalField::TransactionType,
            ],
            Self::Investments => &[
                CanonicalField::Date,
                CanonicalField::Asset,
                CanonicalField::OpType,
                CanonicalField::FiatAmount,
                CanonicalField::Quantity,
                CanonicalField::PriceUsd,
                CanonicalField::Custodian,
                CanonicalField::TransferFrom,
                CanonicalField::FeeUsd,
                CanonicalField::Note,
            ],
        }
    }

    pub fn accepts(self, field: CanonicalField) -> bool {
        self.canonical_fields().contains(&field)
    }

    pub fn missing_required(self, mapping: &HeaderMapping) -> Vec<CanonicalField> {
        let mut missing = Vec::new();
        if !mapping.fields.contains_key(&CanonicalField::Date) {
            missing.push(CanonicalField::Date);
        }
        match self {
            Self::Transactions => {
                let has_income = mapping.fields.contains_key(&CanonicalField::IncomeAmount);
                let has_expense = mapping.fields.contains_key(&CanonicalField::ExpenseAmount);
                if !has_income && !has_expense {
                    missing.push(CanonicalField::IncomeAmount);
                    missing.push(CanonicalField::ExpenseAmount);
                }
            }
            Self::Investments => {
                for field in [
                    CanonicalField::Asset,
                    CanonicalField::OpType,
                    CanonicalField::Quantity,
                ] {
                    if !mapping.fields.contains_key(&field) {
                        missing.push(field);
                    }
                }
            }
        }
        missing
    }
}

#[derive(Debug, Clone)]
pub struct SourceColumn {
    pub header: String,
    pub index: u16,
    pub confidence: Option<Decimal>,
}

#[derive(Debug, Clone)]
pub struct MappingWarning {
    pub code: String,
    pub detail: String,
}

impl MappingWarning {
    pub fn new(code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            detail: detail.into(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct HeaderMapping {
    pub fields: BTreeMap<CanonicalField, SourceColumn>,
    pub warnings: Vec<MappingWarning>,
}

impl HeaderMapping {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn is_complete(&self, dataset: DatasetKind) -> bool {
        dataset.missing_required(self).is_empty()
    }

    pub fn missing_required(&self, dataset: DatasetKind) -> Vec<CanonicalField> {
        dataset.missing_required(self)
    }

    /// Structural validation used for an upload proposal: the mapping may be
    /// incomplete (rows become `missing_mapping`) but every reference must be
    /// coherent with the parsed header row.
    pub fn validate_partial(
        &self,
        dataset: DatasetKind,
        headers: &[String],
    ) -> Result<(), ImportError> {
        let mut used = BTreeSet::new();
        for (field, column) in &self.fields {
            if !dataset.accepts(*field) {
                return Err(invalid_mapping(format!(
                    "field {} is not valid for {}",
                    field.as_str(),
                    dataset.as_str()
                )));
            }
            let index = usize::from(column.index);
            let header = headers.get(index).ok_or_else(|| {
                invalid_mapping(format!(
                    "column index {} for {} is out of range",
                    column.index,
                    field.as_str()
                ))
            })?;
            if header.trim() != column.header.trim() {
                return Err(invalid_mapping(format!(
                    "header at column {} does not match {}",
                    column.index,
                    field.as_str()
                )));
            }
            if !used.insert(column.index) {
                return Err(invalid_mapping(format!(
                    "column {} is assigned to more than one field",
                    column.index
                )));
            }
        }
        Ok(())
    }

    /// Full validation used by `PATCH /mapping`: all required fields must be
    /// present in addition to the structural checks.
    pub fn validate(&self, dataset: DatasetKind, headers: &[String]) -> Result<(), ImportError> {
        self.validate_partial(dataset, headers)?;
        let missing = self.missing_required(dataset);
        if !missing.is_empty() {
            let names = missing
                .iter()
                .map(|field| field.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            return Err(invalid_mapping(format!("missing required fields: {names}")));
        }
        Ok(())
    }

    pub fn field(&self, field: CanonicalField) -> Option<&SourceColumn> {
        self.fields.get(&field)
    }

    pub fn column_index(&self, field: CanonicalField) -> Option<usize> {
        self.fields
            .get(&field)
            .map(|column| usize::from(column.index))
    }
}

fn invalid_mapping(detail: String) -> ImportError {
    ImportError::Parse {
        code: "invalid_mapping",
        detail,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MappingSource {
    Deterministic,
    Ai,
    Manual,
    Hybrid,
}

impl MappingSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Deterministic => "deterministic",
            Self::Ai => "ai",
            Self::Manual => "manual",
            Self::Hybrid => "hybrid",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "deterministic" => Some(Self::Deterministic),
            "ai" => Some(Self::Ai),
            "manual" => Some(Self::Manual),
            "hybrid" => Some(Self::Hybrid),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MappingProposal {
    pub header_row: u32,
    pub mapping: HeaderMapping,
    pub source: MappingSource,
    pub warnings: Vec<MappingWarning>,
}

impl MappingProposal {
    pub fn is_complete(&self, dataset: DatasetKind) -> bool {
        self.mapping.is_complete(dataset)
    }
}
