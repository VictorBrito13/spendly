use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use crate::features::transactions::application::{PageRequest, TransactionFilter};
use crate::features::transactions::domain::{
    NewTransaction, Transaction, TransactionChanges, TransactionSource, TransactionType,
};
use crate::shared::domain::money::{Currency, Money};
use crate::shared::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Patch<T> {
    #[default]
    Missing,
    Null,
    Value(T),
}

impl<'de, T> Deserialize<'de> for Patch<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Ok(match Option::<T>::deserialize(deserializer)? {
            Some(value) => Self::Value(value),
            None => Self::Null,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTransactionRequest {
    #[serde(rename = "type")]
    pub transaction_type: String,
    pub amount: String,
    #[serde(default)]
    pub currency: Option<String>,
    pub date: String,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub custodian_id: Option<String>,
    #[serde(default)]
    pub custodian_to_id: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

impl CreateTransactionRequest {
    pub fn into_new(self) -> Result<NewTransaction, AppError> {
        Ok(NewTransaction {
            date: parse_date(&self.date)?,
            transaction_type: parse_type(&self.transaction_type)?,
            money: Money::new(
                parse_amount(&self.amount)?,
                parse_currency(self.currency.as_deref())?,
            ),
            category_id: parse_optional_uuid(self.category_id)?,
            note: self.note,
            custodian_id: parse_optional_uuid(self.custodian_id)?,
            custodian_to_id: parse_optional_uuid(self.custodian_to_id)?,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateTransactionRequest {
    #[serde(default, rename = "type")]
    pub transaction_type: Option<String>,
    #[serde(default)]
    pub amount: Option<String>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub category_id: Patch<String>,
    #[serde(default)]
    pub custodian_id: Patch<String>,
    #[serde(default)]
    pub custodian_to_id: Patch<String>,
    #[serde(default)]
    pub note: Patch<String>,
}

impl UpdateTransactionRequest {
    pub fn into_changes(self) -> Result<TransactionChanges, AppError> {
        let money = match self.amount.as_deref() {
            Some(raw) => Some(Money::new(
                parse_amount(raw)?,
                parse_currency(self.currency.as_deref())?,
            )),
            None if self.currency.is_some() => {
                return Err(AppError::validation("currency requires amount"));
            }
            None => None,
        };
        Ok(TransactionChanges {
            date: self.date.as_deref().map(parse_date).transpose()?,
            transaction_type: self
                .transaction_type
                .as_deref()
                .map(parse_type)
                .transpose()?,
            money,
            category_id: patch_uuid(self.category_id)?,
            note: match self.note {
                Patch::Missing => None,
                Patch::Null => Some(None),
                Patch::Value(raw) => Some(Some(raw)),
            },
            custodian_id: patch_uuid(self.custodian_id)?,
            custodian_to_id: patch_uuid(self.custodian_to_id)?,
        })
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListTransactionsQuery {
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default, rename = "type")]
    pub transaction_type: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub limit: Option<u32>,
}

impl ListTransactionsQuery {
    pub fn into_filter_and_page(self) -> Result<(TransactionFilter, PageRequest), AppError> {
        let filter = TransactionFilter {
            from: self.from.as_deref().map(parse_date).transpose()?,
            to: self.to.as_deref().map(parse_date).transpose()?,
            category_id: parse_optional_uuid(self.category_id)?,
            source: self.source.as_deref().map(parse_source).transpose()?,
            q: self.q,
            transaction_type: self
                .transaction_type
                .as_deref()
                .map(parse_type)
                .transpose()?,
        };
        let page = PageRequest::new(self.page, self.limit)?;
        Ok((filter, page))
    }
}

#[derive(Debug, Serialize)]
pub struct TransactionResponse {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub transaction_type: String,
    pub amount: String,
    pub currency: String,
    pub date: NaiveDate,
    pub category_id: Option<Uuid>,
    pub custodian_id: Option<Uuid>,
    pub custodian_to_id: Option<Uuid>,
    pub note: Option<String>,
    pub source: String,
    pub external_id: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Transaction> for TransactionResponse {
    fn from(transaction: Transaction) -> Self {
        Self {
            id: transaction.id,
            transaction_type: transaction.transaction_type.as_str().to_string(),
            amount: transaction.money.amount.to_string(),
            currency: transaction.money.currency.as_str().to_string(),
            date: transaction.date,
            category_id: transaction.category_id,
            custodian_id: transaction.custodian_id,
            custodian_to_id: transaction.custodian_to_id,
            note: transaction.note,
            source: transaction.source.as_str().to_string(),
            external_id: transaction.external_id,
            status: transaction.status.as_str().to_string(),
            created_at: transaction.created_at,
            updated_at: transaction.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct TransactionPageResponse {
    pub items: Vec<TransactionResponse>,
    pub page: u32,
    pub limit: u32,
    pub total: i64,
}

fn parse_date(raw: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(raw, "%Y-%m-%d")
        .map_err(|_| AppError::validation("date must be formatted as YYYY-MM-DD"))
}

fn parse_type(raw: &str) -> Result<TransactionType, AppError> {
    TransactionType::parse(raw)
        .ok_or_else(|| AppError::validation("type must be one of income, expense, transfer"))
}

fn parse_source(raw: &str) -> Result<TransactionSource, AppError> {
    TransactionSource::parse(raw).ok_or_else(|| {
        AppError::validation("source must be one of manual, mercadopago, bitso, onchain, import")
    })
}

fn parse_currency(raw: Option<&str>) -> Result<Currency, AppError> {
    match raw {
        Some(raw) => parse_currency_value(raw),
        None => Ok(Currency::Mxn),
    }
}

fn parse_currency_value(raw: &str) -> Result<Currency, AppError> {
    Currency::parse(raw).ok_or_else(|| AppError::validation("currency must be MXN"))
}

fn parse_amount(raw: &str) -> Result<Decimal, AppError> {
    Decimal::from_str_exact(raw.trim())
        .map_err(|_| AppError::validation("amount must be a decimal string"))
}

fn parse_uuid(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id fields must be valid UUIDs"))
}

fn parse_optional_uuid(raw: Option<String>) -> Result<Option<Uuid>, AppError> {
    raw.as_deref().map(parse_uuid).transpose()
}

fn patch_uuid(patch: Patch<String>) -> Result<Option<Option<Uuid>>, AppError> {
    match patch {
        Patch::Missing => Ok(None),
        Patch::Null => Ok(Some(None)),
        Patch::Value(raw) => Ok(Some(Some(parse_uuid(&raw)?))),
    }
}
