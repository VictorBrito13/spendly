use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use crate::features::catalogs::application::CatalogFilter;
use crate::features::catalogs::domain::{Asset, Category, Custodian};

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub active: Option<bool>,
    #[serde(default)]
    pub limit: Option<u32>,
    #[serde(default)]
    pub offset: Option<u32>,
}

impl ListQuery {
    pub fn into_filter(self) -> CatalogFilter {
        CatalogFilter::new(self.q, self.active, self.limit, self.offset)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateCategoryRequest {
    pub name: String,
    #[serde(default)]
    pub counts_as_real_spending: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateCategoryRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub counts_as_real_spending: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateCustodianRequest {
    pub name: String,
    #[serde(rename = "type")]
    pub custodian_type: String,
    #[serde(default)]
    pub active: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateCustodianRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "type")]
    pub custodian_type: Option<String>,
    #[serde(default)]
    pub active: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateAssetRequest {
    pub symbol: String,
    pub class: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub decimals: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateAssetRequest {
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub class: Option<String>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub kind: Option<Option<String>>,
    #[serde(default)]
    pub decimals: Option<i32>,
}

fn deserialize_double_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

#[derive(Debug, Serialize)]
pub struct CategoryResponse {
    pub id: Uuid,
    pub name: String,
    pub counts_as_real_spending: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_count: Option<i64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Category> for CategoryResponse {
    fn from(category: Category) -> Self {
        Self {
            id: category.id,
            name: category.name,
            counts_as_real_spending: category.counts_as_real_spending,
            usage_count: None,
            created_at: category.created_at,
            updated_at: category.updated_at,
        }
    }
}

impl CategoryResponse {
    pub fn with_usage(mut self, usage_count: i64) -> Self {
        self.usage_count = Some(usage_count);
        self
    }
}

#[derive(Debug, Serialize)]
pub struct CustodianResponse {
    pub id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub custodian_type: String,
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_count: Option<i64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Custodian> for CustodianResponse {
    fn from(custodian: Custodian) -> Self {
        Self {
            id: custodian.id,
            name: custodian.name,
            custodian_type: custodian.custodian_type.as_str().to_string(),
            active: custodian.active,
            usage_count: None,
            created_at: custodian.created_at,
            updated_at: custodian.updated_at,
        }
    }
}

impl CustodianResponse {
    pub fn with_usage(mut self, usage_count: i64) -> Self {
        self.usage_count = Some(usage_count);
        self
    }
}

#[derive(Debug, Serialize)]
pub struct AssetResponse {
    pub id: Uuid,
    pub symbol: String,
    pub class: String,
    pub kind: Option<String>,
    pub decimals: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_count: Option<i64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Asset> for AssetResponse {
    fn from(asset: Asset) -> Self {
        Self {
            id: asset.id,
            symbol: asset.symbol,
            class: asset.class.as_str().to_string(),
            kind: asset.kind.map(|kind| kind.as_str().to_string()),
            decimals: asset.decimals,
            usage_count: None,
            created_at: asset.created_at,
            updated_at: asset.updated_at,
        }
    }
}

impl AssetResponse {
    pub fn with_usage(mut self, usage_count: i64) -> Self {
        self.usage_count = Some(usage_count);
        self
    }
}

#[derive(Debug, Serialize)]
pub struct CatalogListResponse<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub limit: u32,
    pub offset: u32,
}
