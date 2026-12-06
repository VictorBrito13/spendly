use std::sync::Arc;

use chrono::Utc;
use uuid::Uuid;

use super::ports::{
    AssetRepository, CatalogFilter, CategoryRepository, CustodianRepository, MAX_LIMIT,
};
use crate::features::catalogs::domain::{
    Asset, AssetClass, AssetKind, CatalogError, CatalogKind, Category, Custodian, CustodianType,
    MAX_NAME_CHARS, default_decimals, normalize_name, normalize_symbol, validate_decimals,
    validate_kind,
};

#[derive(Debug, Clone)]
pub struct CatalogPage<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub limit: u32,
    pub offset: u32,
}

#[derive(Debug, Clone)]
pub struct WithUsage<T> {
    pub item: T,
    pub usage_count: i64,
}

pub struct CatalogService {
    categories: Arc<dyn CategoryRepository>,
    custodians: Arc<dyn CustodianRepository>,
    assets: Arc<dyn AssetRepository>,
}

impl CatalogService {
    pub fn new(
        categories: Arc<dyn CategoryRepository>,
        custodians: Arc<dyn CustodianRepository>,
        assets: Arc<dyn AssetRepository>,
    ) -> Self {
        Self {
            categories,
            custodians,
            assets,
        }
    }

    pub async fn list_categories(
        &self,
        filter: CatalogFilter,
    ) -> Result<CatalogPage<Category>, CatalogError> {
        let filter = validate_filter(filter, CatalogKind::Categories)?;
        let items = self.categories.list(&filter).await?;
        let total = self.categories.count(&filter).await?;
        Ok(CatalogPage {
            items,
            total,
            limit: filter.limit,
            offset: filter.offset,
        })
    }

    pub async fn list_categories_admin(
        &self,
        filter: CatalogFilter,
    ) -> Result<CatalogPage<WithUsage<Category>>, CatalogError> {
        let page = self.list_categories(filter).await?;
        let mut items = Vec::with_capacity(page.items.len());
        for item in page.items {
            let usage_count = self.categories.usage_count(item.id).await?;
            items.push(WithUsage { item, usage_count });
        }
        Ok(CatalogPage {
            items,
            total: page.total,
            limit: page.limit,
            offset: page.offset,
        })
    }

    pub async fn create_category(
        &self,
        name: &str,
        counts_as_real_spending: Option<bool>,
    ) -> Result<Category, CatalogError> {
        let name = normalize_name(name)?;
        if self.categories.name_exists(&name, None).await? {
            return Err(CatalogError::DuplicateName);
        }

        let now = Utc::now();
        let category = Category {
            id: Uuid::new_v4(),
            name,
            counts_as_real_spending: counts_as_real_spending.unwrap_or(true),
            created_at: now,
            updated_at: now,
        };
        self.categories.create(&category).await?;
        self.categories
            .find_by_id(category.id)
            .await?
            .ok_or(CatalogError::Internal)
    }

    pub async fn update_category(
        &self,
        id: Uuid,
        name: Option<&str>,
        counts_as_real_spending: Option<bool>,
    ) -> Result<Category, CatalogError> {
        if name.is_none() && counts_as_real_spending.is_none() {
            return Err(CatalogError::Validation(
                "at least one field is required".into(),
            ));
        }

        let current = self
            .categories
            .find_by_id(id)
            .await?
            .ok_or(CatalogError::NotFound)?;

        let name = match name {
            Some(raw) => normalize_name(raw)?,
            None => current.name.clone(),
        };
        if name != current.name && self.categories.name_exists(&name, Some(id)).await? {
            return Err(CatalogError::DuplicateName);
        }

        let updated = Category {
            id: current.id,
            name,
            counts_as_real_spending: counts_as_real_spending
                .unwrap_or(current.counts_as_real_spending),
            created_at: current.created_at,
            updated_at: current.updated_at,
        };
        self.categories.update(&updated).await?;
        self.categories
            .find_by_id(id)
            .await?
            .ok_or(CatalogError::Internal)
    }

    pub async fn delete_category(&self, id: Uuid) -> Result<(), CatalogError> {
        let category = self
            .categories
            .find_by_id(id)
            .await?
            .ok_or(CatalogError::NotFound)?;
        let count = self.categories.usage_count(category.id).await?;
        if count > 0 {
            return Err(CatalogError::InUse { count });
        }
        self.categories.delete(category.id).await
    }

    pub async fn list_custodians(
        &self,
        filter: CatalogFilter,
    ) -> Result<CatalogPage<Custodian>, CatalogError> {
        let filter = validate_filter(filter, CatalogKind::Custodians)?;
        let items = self.custodians.list(&filter).await?;
        let total = self.custodians.count(&filter).await?;
        Ok(CatalogPage {
            items,
            total,
            limit: filter.limit,
            offset: filter.offset,
        })
    }

    pub async fn list_custodians_admin(
        &self,
        filter: CatalogFilter,
    ) -> Result<CatalogPage<WithUsage<Custodian>>, CatalogError> {
        let page = self.list_custodians(filter).await?;
        let mut items = Vec::with_capacity(page.items.len());
        for item in page.items {
            let usage_count = self.custodians.usage_count(item.id).await?;
            items.push(WithUsage { item, usage_count });
        }
        Ok(CatalogPage {
            items,
            total: page.total,
            limit: page.limit,
            offset: page.offset,
        })
    }

    pub async fn create_custodian(
        &self,
        name: &str,
        custodian_type: CustodianType,
        active: Option<bool>,
    ) -> Result<Custodian, CatalogError> {
        let name = normalize_name(name)?;
        if self.custodians.name_exists(&name, None).await? {
            return Err(CatalogError::DuplicateName);
        }

        let now = Utc::now();
        let custodian = Custodian {
            id: Uuid::new_v4(),
            name,
            custodian_type,
            active: active.unwrap_or(true),
            created_at: now,
            updated_at: now,
        };
        self.custodians.create(&custodian).await?;
        self.custodians
            .find_by_id(custodian.id)
            .await?
            .ok_or(CatalogError::Internal)
    }

    pub async fn update_custodian(
        &self,
        id: Uuid,
        name: Option<&str>,
        custodian_type: Option<CustodianType>,
        active: Option<bool>,
    ) -> Result<Custodian, CatalogError> {
        if name.is_none() && custodian_type.is_none() && active.is_none() {
            return Err(CatalogError::Validation(
                "at least one field is required".into(),
            ));
        }

        let current = self
            .custodians
            .find_by_id(id)
            .await?
            .ok_or(CatalogError::NotFound)?;

        let name = match name {
            Some(raw) => normalize_name(raw)?,
            None => current.name.clone(),
        };
        if name != current.name && self.custodians.name_exists(&name, Some(id)).await? {
            return Err(CatalogError::DuplicateName);
        }

        let updated = Custodian {
            id: current.id,
            name,
            custodian_type: custodian_type.unwrap_or(current.custodian_type),
            active: active.unwrap_or(current.active),
            created_at: current.created_at,
            updated_at: current.updated_at,
        };
        self.custodians.update(&updated).await?;
        self.custodians
            .find_by_id(id)
            .await?
            .ok_or(CatalogError::Internal)
    }

    pub async fn delete_custodian(&self, id: Uuid) -> Result<(), CatalogError> {
        let custodian = self
            .custodians
            .find_by_id(id)
            .await?
            .ok_or(CatalogError::NotFound)?;
        let count = self.custodians.usage_count(custodian.id).await?;
        if count > 0 {
            return Err(CatalogError::InUse { count });
        }
        self.custodians.delete(custodian.id).await
    }

    pub async fn list_assets(
        &self,
        filter: CatalogFilter,
    ) -> Result<CatalogPage<Asset>, CatalogError> {
        let filter = validate_filter(filter, CatalogKind::Assets)?;
        let items = self.assets.list(&filter).await?;
        let total = self.assets.count(&filter).await?;
        Ok(CatalogPage {
            items,
            total,
            limit: filter.limit,
            offset: filter.offset,
        })
    }

    pub async fn list_assets_admin(
        &self,
        filter: CatalogFilter,
    ) -> Result<CatalogPage<WithUsage<Asset>>, CatalogError> {
        let page = self.list_assets(filter).await?;
        let mut items = Vec::with_capacity(page.items.len());
        for item in page.items {
            let usage_count = self.assets.usage_count(item.id).await?;
            items.push(WithUsage { item, usage_count });
        }
        Ok(CatalogPage {
            items,
            total: page.total,
            limit: page.limit,
            offset: page.offset,
        })
    }

    pub async fn create_asset(
        &self,
        symbol: &str,
        class: AssetClass,
        kind: Option<AssetKind>,
        decimals: Option<i32>,
    ) -> Result<Asset, CatalogError> {
        let symbol = normalize_symbol(symbol)?;
        validate_kind(class, kind)?;
        let decimals = validate_decimals(class, decimals.unwrap_or(default_decimals(class)))?;

        if self.assets.symbol_exists(&symbol, None).await? {
            return Err(CatalogError::DuplicateSymbol);
        }

        let now = Utc::now();
        let asset = Asset {
            id: Uuid::new_v4(),
            symbol,
            class,
            kind,
            decimals,
            created_at: now,
            updated_at: now,
        };
        self.assets.create(&asset).await?;
        self.assets
            .find_by_id(asset.id)
            .await?
            .ok_or(CatalogError::Internal)
    }

    pub async fn update_asset(
        &self,
        id: Uuid,
        symbol: Option<&str>,
        class: Option<AssetClass>,
        kind: Option<Option<AssetKind>>,
        decimals: Option<i32>,
    ) -> Result<Asset, CatalogError> {
        if symbol.is_none() && class.is_none() && kind.is_none() && decimals.is_none() {
            return Err(CatalogError::Validation(
                "at least one field is required".into(),
            ));
        }

        let current = self
            .assets
            .find_by_id(id)
            .await?
            .ok_or(CatalogError::NotFound)?;

        let symbol = match symbol {
            Some(raw) => normalize_symbol(raw)?,
            None => current.symbol.clone(),
        };
        let class = class.unwrap_or(current.class);
        let kind = kind.unwrap_or(current.kind);
        validate_kind(class, kind)?;
        let decimals = match decimals {
            Some(value) => validate_decimals(class, value)?,
            None => validate_decimals(class, i32::from(current.decimals))?,
        };

        if symbol != current.symbol && self.assets.symbol_exists(&symbol, Some(id)).await? {
            return Err(CatalogError::DuplicateSymbol);
        }

        let updated = Asset {
            id: current.id,
            symbol,
            class,
            kind,
            decimals,
            created_at: current.created_at,
            updated_at: current.updated_at,
        };
        self.assets.update(&updated).await?;
        self.assets
            .find_by_id(id)
            .await?
            .ok_or(CatalogError::Internal)
    }

    pub async fn delete_asset(&self, id: Uuid) -> Result<(), CatalogError> {
        let asset = self
            .assets
            .find_by_id(id)
            .await?
            .ok_or(CatalogError::NotFound)?;
        let count = self.assets.usage_count(asset.id).await?;
        if count > 0 {
            return Err(CatalogError::InUse { count });
        }
        self.assets.delete(asset.id).await
    }
}

fn validate_filter(
    mut filter: CatalogFilter,
    kind: CatalogKind,
) -> Result<CatalogFilter, CatalogError> {
    if let Some(q) = &filter.q {
        let q = q.trim();
        if q.chars().count() > MAX_NAME_CHARS {
            return Err(CatalogError::Validation(format!(
                "q must be at most {MAX_NAME_CHARS} characters"
            )));
        }
        filter.q = if q.is_empty() {
            None
        } else {
            Some(q.to_string())
        };
    }
    if filter.limit > MAX_LIMIT {
        return Err(CatalogError::Validation(format!(
            "limit must be at most {MAX_LIMIT}"
        )));
    }
    if kind != CatalogKind::Custodians && filter.active.is_some() {
        return Err(CatalogError::Validation(
            "active filter only applies to custodians".into(),
        ));
    }
    Ok(filter)
}
