use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use spendly_backend::features::catalogs::application::CatalogService;
use spendly_backend::features::catalogs::application::ports::{
    AssetRepository, CatalogFilter, CategoryRepository, CustodianRepository,
};
use spendly_backend::features::catalogs::domain::{Asset, CatalogError, Category, Custodian};

#[derive(Default)]
struct FakeCategoryRepository {
    items: Mutex<Vec<Category>>,
    deleted: AtomicBool,
    usage: AtomicI64,
}

impl FakeCategoryRepository {
    fn seed(&self, category: Category) {
        self.items.lock().unwrap().push(category);
    }

    fn set_usage(&self, usage: i64) {
        self.usage.store(usage, Ordering::SeqCst);
    }

    fn was_deleted(&self) -> bool {
        self.deleted.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl CategoryRepository for FakeCategoryRepository {
    async fn list(&self, _filter: &CatalogFilter) -> Result<Vec<Category>, CatalogError> {
        Ok(self.items.lock().unwrap().clone())
    }

    async fn count(&self, _filter: &CatalogFilter) -> Result<i64, CatalogError> {
        Ok(self.items.lock().unwrap().len() as i64)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Category>, CatalogError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|item| item.id == id)
            .cloned())
    }

    async fn create(&self, category: &Category) -> Result<(), CatalogError> {
        self.seed(category.clone());
        Ok(())
    }

    async fn update(&self, category: &Category) -> Result<(), CatalogError> {
        let mut items = self.items.lock().unwrap();
        if let Some(item) = items.iter_mut().find(|item| item.id == category.id) {
            *item = category.clone();
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), CatalogError> {
        self.deleted.store(true, Ordering::SeqCst);
        self.items.lock().unwrap().retain(|item| item.id != id);
        Ok(())
    }

    async fn name_exists(
        &self,
        name: &str,
        exclude_id: Option<Uuid>,
    ) -> Result<bool, CatalogError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .any(|item| item.name.eq_ignore_ascii_case(name) && Some(item.id) != exclude_id))
    }

    async fn usage_count(&self, _id: Uuid) -> Result<i64, CatalogError> {
        Ok(self.usage.load(Ordering::SeqCst))
    }
}

struct EmptyCustodianRepository;

#[async_trait]
impl CustodianRepository for EmptyCustodianRepository {
    async fn list(&self, _filter: &CatalogFilter) -> Result<Vec<Custodian>, CatalogError> {
        Ok(Vec::new())
    }

    async fn count(&self, _filter: &CatalogFilter) -> Result<i64, CatalogError> {
        Ok(0)
    }

    async fn find_by_id(&self, _id: Uuid) -> Result<Option<Custodian>, CatalogError> {
        Ok(None)
    }

    async fn create(&self, _custodian: &Custodian) -> Result<(), CatalogError> {
        Ok(())
    }

    async fn update(&self, _custodian: &Custodian) -> Result<(), CatalogError> {
        Ok(())
    }

    async fn delete(&self, _id: Uuid) -> Result<(), CatalogError> {
        Ok(())
    }

    async fn name_exists(
        &self,
        _name: &str,
        _exclude_id: Option<Uuid>,
    ) -> Result<bool, CatalogError> {
        Ok(false)
    }

    async fn usage_count(&self, _id: Uuid) -> Result<i64, CatalogError> {
        Ok(0)
    }
}

struct EmptyAssetRepository;

#[async_trait]
impl AssetRepository for EmptyAssetRepository {
    async fn list(&self, _filter: &CatalogFilter) -> Result<Vec<Asset>, CatalogError> {
        Ok(Vec::new())
    }

    async fn count(&self, _filter: &CatalogFilter) -> Result<i64, CatalogError> {
        Ok(0)
    }

    async fn find_by_id(&self, _id: Uuid) -> Result<Option<Asset>, CatalogError> {
        Ok(None)
    }

    async fn create(&self, _asset: &Asset) -> Result<(), CatalogError> {
        Ok(())
    }

    async fn update(&self, _asset: &Asset) -> Result<(), CatalogError> {
        Ok(())
    }

    async fn delete(&self, _id: Uuid) -> Result<(), CatalogError> {
        Ok(())
    }

    async fn symbol_exists(
        &self,
        _symbol: &str,
        _exclude_id: Option<Uuid>,
    ) -> Result<bool, CatalogError> {
        Ok(false)
    }

    async fn usage_count(&self, _id: Uuid) -> Result<i64, CatalogError> {
        Ok(0)
    }
}

fn service(categories: Arc<FakeCategoryRepository>) -> CatalogService {
    CatalogService::new(
        categories,
        Arc::new(EmptyCustodianRepository),
        Arc::new(EmptyAssetRepository),
    )
}

fn category(name: &str, counts_as_real_spending: bool) -> Category {
    let now = Utc::now();
    Category {
        id: Uuid::new_v4(),
        name: name.to_string(),
        counts_as_real_spending,
        created_at: now,
        updated_at: now,
    }
}

#[tokio::test]
async fn given_padded_name_when_creating_category_then_name_is_trimmed_and_defaults_hold() {
    let repository = Arc::new(FakeCategoryRepository::default());
    let service = service(repository);

    let created = service.create_category("  Hogar  ", None).await.unwrap();

    assert_eq!(created.name, "Hogar");
    assert!(created.counts_as_real_spending);
}

#[tokio::test]
async fn given_existing_name_in_other_case_when_creating_category_then_duplicate_name() {
    let repository = Arc::new(FakeCategoryRepository::default());
    repository.seed(category("Hogar", true));
    let service = service(repository);

    let result = service.create_category(" hogar ", None).await;

    assert!(matches!(result, Err(CatalogError::DuplicateName)));
}

#[tokio::test]
async fn given_usage_count_above_zero_when_deleting_category_then_in_use_and_not_deleted() {
    let repository = Arc::new(FakeCategoryRepository::default());
    let existing = category("Hogar", true);
    let id = existing.id;
    repository.seed(existing);
    repository.set_usage(3);
    let service = service(repository.clone());

    let result = service.delete_category(id).await;

    assert!(matches!(result, Err(CatalogError::InUse { count: 3 })));
    assert!(!repository.was_deleted());
    assert!(repository.find_by_id(id).await.unwrap().is_some());
}

#[tokio::test]
async fn given_no_usage_when_deleting_category_then_it_is_deleted() {
    let repository = Arc::new(FakeCategoryRepository::default());
    let existing = category("Hogar", true);
    let id = existing.id;
    repository.seed(existing);
    let service = service(repository.clone());

    service.delete_category(id).await.unwrap();

    assert!(repository.was_deleted());
    assert!(repository.find_by_id(id).await.unwrap().is_none());
}

#[tokio::test]
async fn given_empty_patch_when_updating_category_then_validation_error() {
    let service = service(Arc::new(FakeCategoryRepository::default()));

    let result = service.update_category(Uuid::new_v4(), None, None).await;

    assert!(matches!(result, Err(CatalogError::Validation(_))));
}

#[tokio::test]
async fn given_active_filter_when_listing_categories_then_validation_error() {
    let service = service(Arc::new(FakeCategoryRepository::default()));
    let filter = CatalogFilter {
        active: Some(true),
        ..CatalogFilter::default()
    };

    let result = service.list_categories(filter).await;

    assert!(matches!(result, Err(CatalogError::Validation(_))));
}

#[tokio::test]
async fn given_limit_above_the_maximum_when_listing_categories_then_validation_error() {
    let service = service(Arc::new(FakeCategoryRepository::default()));
    let filter = CatalogFilter {
        limit: 501,
        ..CatalogFilter::default()
    };

    let result = service.list_categories(filter).await;

    assert!(matches!(result, Err(CatalogError::Validation(_))));
}
