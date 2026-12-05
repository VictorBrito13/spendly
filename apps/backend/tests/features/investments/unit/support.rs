use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use spendly_backend::features::investments::application::ports::{
    BalanceSnapshotRepository, Clock, InvestmentCatalogReader, InvestmentOpRepository, OpFilter,
};
use spendly_backend::features::investments::domain::{
    AssetInfo, AssetPrice, BalanceSnapshot, CustodianInfo, InvestmentError, InvestmentOp,
    InvestmentOpType, OpSource, PortfolioInput, PricedOp, Quantity,
};
use spendly_backend::shared::application::ports::price_reader::{
    FxQuote, PriceQuote, PriceReader, PriceReaderError,
};
use spendly_backend::shared::domain::money::{Currency, Money};

pub fn fixed_clock(date: &str) -> Arc<dyn Clock> {
    let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap();
    let now = Utc
        .with_ymd_and_hms(date.year(), date.month(), date.day(), 12, 0, 0)
        .unwrap();
    Arc::new(FixedClock { now })
}

struct FixedClock {
    now: DateTime<Utc>,
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.now
    }

    fn today(&self) -> NaiveDate {
        self.now.date_naive()
    }
}

#[derive(Default)]
pub struct FakePriceReader {
    prices: Mutex<HashMap<(Uuid, NaiveDate), Decimal>>,
    fx: Mutex<HashMap<NaiveDate, Decimal>>,
    default_fx: Mutex<Option<Decimal>>,
}

impl FakePriceReader {
    pub fn set_price(&self, asset_id: Uuid, date: NaiveDate, price_usd: Decimal) {
        self.prices
            .lock()
            .unwrap()
            .insert((asset_id, date), price_usd);
    }

    pub fn set_default_fx(&self, rate: Decimal) {
        *self.default_fx.lock().unwrap() = Some(rate);
    }
}

#[async_trait]
impl PriceReader for FakePriceReader {
    async fn latest_price_usd(
        &self,
        asset_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<Option<PriceQuote>, PriceReaderError> {
        let prices = self.prices.lock().unwrap();
        let found = prices
            .iter()
            .filter(|((id, date), _)| *id == asset_id && *date <= as_of)
            .max_by_key(|((_, date), _)| *date)
            .map(|((_, date), price)| PriceQuote {
                asset_id,
                date: *date,
                price_usd: *price,
                provider: "test".into(),
            });
        Ok(found)
    }

    async fn usd_mxn_rate(&self, as_of: NaiveDate) -> Result<Option<FxQuote>, PriceReaderError> {
        let rates = self.fx.lock().unwrap();
        if let Some((date, rate)) = rates
            .iter()
            .filter(|(date, _)| **date <= as_of)
            .max_by_key(|(date, _)| **date)
        {
            return Ok(Some(FxQuote {
                date: *date,
                usd_mxn: *rate,
                provider: "test".into(),
            }));
        }
        Ok(self.default_fx.lock().unwrap().map(|rate| FxQuote {
            date: as_of,
            usd_mxn: rate,
            provider: "test".into(),
        }))
    }
}

#[derive(Default)]
pub struct FakeCatalog {
    pub assets: HashMap<Uuid, AssetInfo>,
    pub custodians: HashMap<Uuid, CustodianInfo>,
}

#[async_trait]
impl InvestmentCatalogReader for FakeCatalog {
    async fn asset(&self, id: Uuid) -> Result<Option<AssetInfo>, InvestmentError> {
        Ok(self.assets.get(&id).cloned())
    }

    async fn custodian(&self, id: Uuid) -> Result<Option<CustodianInfo>, InvestmentError> {
        Ok(self.custodians.get(&id).cloned())
    }
}

#[derive(Default)]
pub struct FakeOpRepository {
    pub items: Mutex<Vec<InvestmentOp>>,
}

impl FakeOpRepository {
    pub fn push(&self, op: InvestmentOp) {
        self.items.lock().unwrap().push(op);
    }
}

#[async_trait]
impl InvestmentOpRepository for FakeOpRepository {
    async fn list(
        &self,
        owner_id: Uuid,
        _filter: &OpFilter,
    ) -> Result<Vec<InvestmentOp>, InvestmentError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .filter(|op| op.owner_id == owner_id && op.is_live())
            .cloned()
            .collect())
    }

    async fn find_live(
        &self,
        owner_id: Uuid,
        id: Uuid,
    ) -> Result<Option<InvestmentOp>, InvestmentError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|op| op.owner_id == owner_id && op.id == id && op.is_live())
            .cloned())
    }

    async fn find_by_external_id(
        &self,
        owner_id: Uuid,
        source: OpSource,
        external_id: &str,
    ) -> Result<Option<InvestmentOp>, InvestmentError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .find(|op| {
                op.owner_id == owner_id
                    && op.source == source
                    && op.external_id.as_deref() == Some(external_id)
            })
            .cloned())
    }

    async fn list_live_until(
        &self,
        owner_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<Vec<InvestmentOp>, InvestmentError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .filter(|op| op.owner_id == owner_id && op.is_live() && op.date <= as_of)
            .cloned()
            .collect())
    }

    async fn timeline(&self, owner_id: Uuid) -> Result<Vec<InvestmentOp>, InvestmentError> {
        Ok(self
            .items
            .lock()
            .unwrap()
            .iter()
            .filter(|op| op.owner_id == owner_id && op.is_live())
            .cloned()
            .collect())
    }

    async fn create(&self, op: &InvestmentOp) -> Result<(), InvestmentError> {
        self.push(op.clone());
        Ok(())
    }

    async fn create_pair(
        &self,
        first: &InvestmentOp,
        second: &InvestmentOp,
    ) -> Result<(), InvestmentError> {
        self.push(first.clone());
        self.push(second.clone());
        Ok(())
    }

    async fn update(&self, op: &InvestmentOp) -> Result<(), InvestmentError> {
        let mut items = self.items.lock().unwrap();
        let Some(existing) = items.iter_mut().find(|item| item.id == op.id) else {
            return Err(InvestmentError::NotFound);
        };
        *existing = op.clone();
        Ok(())
    }

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), InvestmentError> {
        let mut items = self.items.lock().unwrap();
        let Some(op) = items
            .iter_mut()
            .find(|op| op.id == id && op.owner_id == owner_id)
        else {
            return Err(InvestmentError::NotFound);
        };
        op.deleted_at = Some(deleted_at);
        Ok(())
    }
}

#[derive(Default)]
pub struct EmptySnapshotRepository;

#[async_trait]
impl BalanceSnapshotRepository for EmptySnapshotRepository {
    async fn create(&self, _snapshot: &BalanceSnapshot) -> Result<(), InvestmentError> {
        Ok(())
    }

    async fn list_for_owner(
        &self,
        _owner_id: Uuid,
        _from: NaiveDate,
        _to: NaiveDate,
    ) -> Result<Vec<BalanceSnapshot>, InvestmentError> {
        Ok(Vec::new())
    }
}

pub fn asset(id: Uuid, symbol: &str, class: &str, kind: Option<&str>) -> AssetInfo {
    AssetInfo {
        id,
        symbol: symbol.to_string(),
        class: class.to_string(),
        kind: kind.map(str::to_string),
        decimals: 8,
    }
}

pub fn op(
    owner: Uuid,
    asset_id: Uuid,
    op_type: InvestmentOpType,
    quantity: Decimal,
    date: &str,
) -> InvestmentOp {
    let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap();
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    InvestmentOp {
        id: Uuid::new_v4(),
        owner_id: owner,
        date,
        asset_id,
        op_type,
        quantity: Quantity::new(quantity),
        fiat_amount: None,
        fiat_currency: Currency::Mxn,
        price_usd: None,
        fee_usd: Money::zero(Currency::Usd),
        custodian_id: None,
        custodian_to_id: None,
        conversion_id: None,
        note: None,
        source: OpSource::Manual,
        external_id: None,
        created_at: now,
        updated_at: now,
        deleted_at: None,
    }
}

pub fn buy(
    owner: Uuid,
    asset_id: Uuid,
    quantity: Decimal,
    price_usd: Decimal,
    fiat_amount: Option<Decimal>,
    date: &str,
) -> InvestmentOp {
    let mut op = op(owner, asset_id, InvestmentOpType::Buy, quantity, date);
    op.price_usd = Some(Money::new(price_usd, Currency::Usd));
    op.fiat_amount = fiat_amount.map(|amount| Money::new(amount, Currency::Mxn));
    op
}

pub fn sell(
    owner: Uuid,
    asset_id: Uuid,
    quantity: Decimal,
    price_usd: Decimal,
    fiat_amount: Option<Decimal>,
    date: &str,
) -> InvestmentOp {
    let mut op = op(owner, asset_id, InvestmentOpType::Sell, quantity, date);
    op.price_usd = Some(Money::new(price_usd, Currency::Usd));
    op.fiat_amount = fiat_amount.map(|amount| Money::new(amount, Currency::Mxn));
    op
}

pub fn priced(
    op: InvestmentOp,
    executed_price_usd: Option<Decimal>,
    fx_mxn_per_usd: Option<Decimal>,
    conversion_value_usd: Option<Decimal>,
) -> PricedOp {
    PricedOp {
        op,
        executed_price_usd,
        fx_mxn_per_usd,
        conversion_value_usd,
    }
}

pub fn input(
    as_of: &str,
    ops: Vec<PricedOp>,
    assets: Vec<AssetInfo>,
    prices: Vec<(Uuid, Decimal)>,
    fx: Decimal,
) -> PortfolioInput {
    let as_of = NaiveDate::parse_from_str(as_of, "%Y-%m-%d").unwrap();
    PortfolioInput {
        as_of,
        ops,
        assets: assets.into_iter().map(|asset| (asset.id, asset)).collect(),
        prices: prices
            .into_iter()
            .map(|(asset_id, price_usd)| {
                (
                    asset_id,
                    AssetPrice {
                        price_usd,
                        date: as_of,
                        from_recorded: false,
                    },
                )
            })
            .collect(),
        as_of_fx: Some(fx),
        estimated_fx: false,
    }
}

pub fn token_custodian(id: Uuid, name: &str) -> CustodianInfo {
    CustodianInfo {
        id,
        name: name.to_string(),
    }
}

pub fn catalog_with(assets: Vec<AssetInfo>, custodians: Vec<CustodianInfo>) -> FakeCatalog {
    FakeCatalog {
        assets: assets.into_iter().map(|asset| (asset.id, asset)).collect(),
        custodians: custodians
            .into_iter()
            .map(|custodian| (custodian.id, custodian))
            .collect(),
    }
}

pub const OWNER: Uuid = Uuid::from_u128(1);
pub const BTC: Uuid = Uuid::from_u128(0xb7c);
pub const ETH: Uuid = Uuid::from_u128(0xe7);
pub const SOL: Uuid = Uuid::from_u128(0x501);
pub const USDC: Uuid = Uuid::from_u128(0x05dc);
pub const MXN: Uuid = Uuid::from_u128(0x1111);
