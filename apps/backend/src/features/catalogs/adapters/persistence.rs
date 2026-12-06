use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, MySqlPool};
use uuid::Uuid;

use crate::features::catalogs::application::ports::{
    AssetRepository, CatalogFilter, CategoryRepository, CustodianRepository,
};
use crate::features::catalogs::domain::{
    Asset, AssetClass, AssetKind, CatalogError, Category, Custodian, CustodianType,
};

fn map_db_error(err: sqlx::Error, duplicate: CatalogError) -> CatalogError {
    if let Some(db_err) = err.as_database_error() {
        if db_err.is_unique_violation() {
            return duplicate;
        }
    }
    tracing::error!(error = %err, "catalog repository error");
    CatalogError::Internal
}

fn map_read_error(err: sqlx::Error) -> CatalogError {
    if matches!(err, sqlx::Error::RowNotFound) {
        return CatalogError::NotFound;
    }
    tracing::error!(error = %err, "catalog repository error");
    CatalogError::Internal
}

#[derive(FromRow)]
struct CategoryRow {
    id: Uuid,
    name: String,
    counts_as_real_spending: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<CategoryRow> for Category {
    fn from(row: CategoryRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            counts_as_real_spending: row.counts_as_real_spending,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct MySqlCategoryRepository {
    pool: MySqlPool,
}

impl MySqlCategoryRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CategoryRepository for MySqlCategoryRepository {
    async fn list(&self, filter: &CatalogFilter) -> Result<Vec<Category>, CatalogError> {
        let q = filter.q.as_deref().unwrap_or("");
        let rows = sqlx::query_as!(
            CategoryRow,
            r#"SELECT id as "id!: Uuid", name,
                      counts_as_real_spending as "counts_as_real_spending!: bool",
                      created_at as "created_at!: DateTime<Utc>",
                      updated_at as "updated_at!: DateTime<Utc>"
               FROM categories
               WHERE (? = '' OR name LIKE CONCAT('%', ?, '%'))
               ORDER BY name ASC
               LIMIT ? OFFSET ?"#,
            q,
            q,
            filter.limit,
            filter.offset,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_read_error)?;

        Ok(rows.into_iter().map(Category::from).collect())
    }

    async fn count(&self, filter: &CatalogFilter) -> Result<i64, CatalogError> {
        let q = filter.q.as_deref().unwrap_or("");
        sqlx::query_scalar!(
            r#"SELECT CAST(COUNT(*) AS SIGNED)
               FROM categories
               WHERE (? = '' OR name LIKE CONCAT('%', ?, '%'))"#,
            q,
            q,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_read_error)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Category>, CatalogError> {
        let row = sqlx::query_as!(
            CategoryRow,
            r#"SELECT id as "id!: Uuid", name,
                      counts_as_real_spending as "counts_as_real_spending!: bool",
                      created_at as "created_at!: DateTime<Utc>",
                      updated_at as "updated_at!: DateTime<Utc>"
               FROM categories WHERE id = ?"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_read_error)?;

        Ok(row.map(Category::from))
    }

    async fn create(&self, category: &Category) -> Result<(), CatalogError> {
        sqlx::query!(
            "INSERT INTO categories (id, name, counts_as_real_spending) VALUES (?, ?, ?)",
            category.id,
            &category.name,
            category.counts_as_real_spending,
        )
        .execute(&self.pool)
        .await
        .map_err(|err| map_db_error(err, CatalogError::DuplicateName))?;
        Ok(())
    }

    async fn update(&self, category: &Category) -> Result<(), CatalogError> {
        let result = sqlx::query!(
            "UPDATE categories SET name = ?, counts_as_real_spending = ? WHERE id = ?",
            &category.name,
            category.counts_as_real_spending,
            category.id,
        )
        .execute(&self.pool)
        .await
        .map_err(|err| map_db_error(err, CatalogError::DuplicateName))?;

        if result.rows_affected() == 0 {
            return Err(CatalogError::NotFound);
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), CatalogError> {
        let result = sqlx::query!("DELETE FROM categories WHERE id = ?", id)
            .execute(&self.pool)
            .await
            .map_err(map_read_error)?;

        if result.rows_affected() == 0 {
            return Err(CatalogError::NotFound);
        }
        Ok(())
    }

    async fn name_exists(
        &self,
        name: &str,
        exclude_id: Option<Uuid>,
    ) -> Result<bool, CatalogError> {
        let exclude_id = exclude_id.unwrap_or_else(Uuid::nil);
        let count = sqlx::query_scalar!(
            r#"SELECT CAST(COUNT(*) AS SIGNED)
               FROM categories WHERE name = ? AND id <> ?"#,
            name,
            exclude_id,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_read_error)?;

        Ok(count > 0)
    }

    async fn usage_count(&self, id: Uuid) -> Result<i64, CatalogError> {
        sqlx::query_scalar!(
            "SELECT CAST(COUNT(*) AS SIGNED) FROM transactions WHERE category_id = ?",
            id,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_read_error)
    }
}

#[derive(FromRow)]
struct CustodianRow {
    id: Uuid,
    name: String,
    custodian_type: String,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<CustodianRow> for Custodian {
    type Error = CatalogError;

    fn try_from(row: CustodianRow) -> Result<Self, Self::Error> {
        let custodian_type = CustodianType::parse(&row.custodian_type).ok_or_else(|| {
            tracing::error!(value = %row.custodian_type, "unknown custodian type");
            CatalogError::Internal
        })?;
        Ok(Self {
            id: row.id,
            name: row.name,
            custodian_type,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

pub struct MySqlCustodianRepository {
    pool: MySqlPool,
}

impl MySqlCustodianRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CustodianRepository for MySqlCustodianRepository {
    async fn list(&self, filter: &CatalogFilter) -> Result<Vec<Custodian>, CatalogError> {
        let q = filter.q.as_deref().unwrap_or("");
        let active = match filter.active {
            Some(true) => 1_i8,
            Some(false) => 0_i8,
            None => -1_i8,
        };
        let rows = sqlx::query_as!(
            CustodianRow,
            r#"SELECT id as "id!: Uuid", name, type as "custodian_type",
                      active as "active!: bool",
                      created_at as "created_at!: DateTime<Utc>",
                      updated_at as "updated_at!: DateTime<Utc>"
               FROM custodians
               WHERE (? = '' OR name LIKE CONCAT('%', ?, '%'))
                 AND (? = -1 OR active = ?)
               ORDER BY name ASC
               LIMIT ? OFFSET ?"#,
            q,
            q,
            active,
            active,
            filter.limit,
            filter.offset,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_read_error)?;

        rows.into_iter().map(Custodian::try_from).collect()
    }

    async fn count(&self, filter: &CatalogFilter) -> Result<i64, CatalogError> {
        let q = filter.q.as_deref().unwrap_or("");
        let active = match filter.active {
            Some(true) => 1_i8,
            Some(false) => 0_i8,
            None => -1_i8,
        };
        sqlx::query_scalar!(
            r#"SELECT CAST(COUNT(*) AS SIGNED)
               FROM custodians
               WHERE (? = '' OR name LIKE CONCAT('%', ?, '%'))
                 AND (? = -1 OR active = ?)"#,
            q,
            q,
            active,
            active,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_read_error)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Custodian>, CatalogError> {
        let row = sqlx::query_as!(
            CustodianRow,
            r#"SELECT id as "id!: Uuid", name, type as "custodian_type",
                      active as "active!: bool",
                      created_at as "created_at!: DateTime<Utc>",
                      updated_at as "updated_at!: DateTime<Utc>"
               FROM custodians WHERE id = ?"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_read_error)?;

        row.map(Custodian::try_from).transpose()
    }

    async fn create(&self, custodian: &Custodian) -> Result<(), CatalogError> {
        sqlx::query!(
            "INSERT INTO custodians (id, name, type, active) VALUES (?, ?, ?, ?)",
            custodian.id,
            &custodian.name,
            custodian.custodian_type.as_str(),
            custodian.active,
        )
        .execute(&self.pool)
        .await
        .map_err(|err| map_db_error(err, CatalogError::DuplicateName))?;
        Ok(())
    }

    async fn update(&self, custodian: &Custodian) -> Result<(), CatalogError> {
        let result = sqlx::query!(
            "UPDATE custodians SET name = ?, type = ?, active = ? WHERE id = ?",
            &custodian.name,
            custodian.custodian_type.as_str(),
            custodian.active,
            custodian.id,
        )
        .execute(&self.pool)
        .await
        .map_err(|err| map_db_error(err, CatalogError::DuplicateName))?;

        if result.rows_affected() == 0 {
            return Err(CatalogError::NotFound);
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), CatalogError> {
        let result = sqlx::query!("DELETE FROM custodians WHERE id = ?", id)
            .execute(&self.pool)
            .await
            .map_err(map_read_error)?;

        if result.rows_affected() == 0 {
            return Err(CatalogError::NotFound);
        }
        Ok(())
    }

    async fn name_exists(
        &self,
        name: &str,
        exclude_id: Option<Uuid>,
    ) -> Result<bool, CatalogError> {
        let exclude_id = exclude_id.unwrap_or_else(Uuid::nil);
        let count = sqlx::query_scalar!(
            r#"SELECT CAST(COUNT(*) AS SIGNED)
               FROM custodians WHERE name = ? AND id <> ?"#,
            name,
            exclude_id,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_read_error)?;

        Ok(count > 0)
    }

    async fn usage_count(&self, id: Uuid) -> Result<i64, CatalogError> {
        sqlx::query_scalar!(
            r#"SELECT CAST(
                   (SELECT COUNT(*) FROM transactions WHERE custodian_id = ?)
                 + (SELECT COUNT(*) FROM investment_ops WHERE custodian_id = ?)
               AS SIGNED)"#,
            id,
            id,
        )
        .fetch_one(&self.pool)
        .await
        .map(|count| count.unwrap_or(0))
        .map_err(map_read_error)
    }
}

#[derive(FromRow)]
struct AssetRow {
    id: Uuid,
    symbol: String,
    class: String,
    kind: Option<String>,
    decimals: i32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<AssetRow> for Asset {
    type Error = CatalogError;

    fn try_from(row: AssetRow) -> Result<Self, Self::Error> {
        let class = AssetClass::parse(&row.class).ok_or_else(|| {
            tracing::error!(value = %row.class, "unknown asset class");
            CatalogError::Internal
        })?;
        let kind = match row.kind {
            Some(value) => Some(AssetKind::parse(&value).ok_or_else(|| {
                tracing::error!(value = %value, "unknown asset kind");
                CatalogError::Internal
            })?),
            None => None,
        };
        let decimals = u8::try_from(row.decimals).map_err(|_| {
            tracing::error!(value = row.decimals, "invalid asset decimals");
            CatalogError::Internal
        })?;
        Ok(Self {
            id: row.id,
            symbol: row.symbol,
            class,
            kind,
            decimals,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

pub struct MySqlAssetRepository {
    pool: MySqlPool,
}

impl MySqlAssetRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AssetRepository for MySqlAssetRepository {
    async fn list(&self, filter: &CatalogFilter) -> Result<Vec<Asset>, CatalogError> {
        let q = filter.q.as_deref().unwrap_or("");
        let rows = sqlx::query_as!(
            AssetRow,
            r#"SELECT id as "id!: Uuid", symbol, class, kind, decimals,
                      created_at as "created_at!: DateTime<Utc>",
                      updated_at as "updated_at!: DateTime<Utc>"
               FROM assets
               WHERE (? = '' OR symbol LIKE CONCAT('%', ?, '%'))
               ORDER BY symbol ASC
               LIMIT ? OFFSET ?"#,
            q,
            q,
            filter.limit,
            filter.offset,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_read_error)?;

        rows.into_iter().map(Asset::try_from).collect()
    }

    async fn count(&self, filter: &CatalogFilter) -> Result<i64, CatalogError> {
        let q = filter.q.as_deref().unwrap_or("");
        sqlx::query_scalar!(
            r#"SELECT CAST(COUNT(*) AS SIGNED)
               FROM assets
               WHERE (? = '' OR symbol LIKE CONCAT('%', ?, '%'))"#,
            q,
            q,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_read_error)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Asset>, CatalogError> {
        let row = sqlx::query_as!(
            AssetRow,
            r#"SELECT id as "id!: Uuid", symbol, class, kind, decimals,
                      created_at as "created_at!: DateTime<Utc>",
                      updated_at as "updated_at!: DateTime<Utc>"
               FROM assets WHERE id = ?"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_read_error)?;

        row.map(Asset::try_from).transpose()
    }

    async fn create(&self, asset: &Asset) -> Result<(), CatalogError> {
        sqlx::query!(
            "INSERT INTO assets (id, symbol, class, kind, decimals) VALUES (?, ?, ?, ?, ?)",
            asset.id,
            &asset.symbol,
            asset.class.as_str(),
            asset.kind.map(AssetKind::as_str),
            asset.decimals,
        )
        .execute(&self.pool)
        .await
        .map_err(|err| map_db_error(err, CatalogError::DuplicateSymbol))?;
        Ok(())
    }

    async fn update(&self, asset: &Asset) -> Result<(), CatalogError> {
        let result = sqlx::query!(
            "UPDATE assets SET symbol = ?, class = ?, kind = ?, decimals = ? WHERE id = ?",
            &asset.symbol,
            asset.class.as_str(),
            asset.kind.map(AssetKind::as_str),
            asset.decimals,
            asset.id,
        )
        .execute(&self.pool)
        .await
        .map_err(|err| map_db_error(err, CatalogError::DuplicateSymbol))?;

        if result.rows_affected() == 0 {
            return Err(CatalogError::NotFound);
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), CatalogError> {
        let result = sqlx::query!("DELETE FROM assets WHERE id = ?", id)
            .execute(&self.pool)
            .await
            .map_err(map_read_error)?;

        if result.rows_affected() == 0 {
            return Err(CatalogError::NotFound);
        }
        Ok(())
    }

    async fn symbol_exists(
        &self,
        symbol: &str,
        exclude_id: Option<Uuid>,
    ) -> Result<bool, CatalogError> {
        let exclude_id = exclude_id.unwrap_or_else(Uuid::nil);
        let count = sqlx::query_scalar!(
            r#"SELECT CAST(COUNT(*) AS SIGNED)
               FROM assets WHERE symbol = ? AND id <> ?"#,
            symbol,
            exclude_id,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_read_error)?;

        Ok(count > 0)
    }

    async fn usage_count(&self, id: Uuid) -> Result<i64, CatalogError> {
        sqlx::query_scalar!(
            r#"SELECT CAST(
                   (SELECT COUNT(*) FROM investment_ops WHERE asset_id = ?)
                 + (SELECT COUNT(*) FROM price_snapshots WHERE asset_id = ?)
               AS SIGNED)"#,
            id,
            id,
        )
        .fetch_one(&self.pool)
        .await
        .map(|count| count.unwrap_or(0))
        .map_err(map_read_error)
    }
}
