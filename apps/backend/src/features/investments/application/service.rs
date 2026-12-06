use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use uuid::Uuid;

use super::error::InvestmentApplicationError;
use super::inputs::{
    ConversionPair, CreateConversionInput, CreateOperationInput, CustodianPortfolioView,
    CustodianValue, ImportOperationInput, OperationPage, PortfolioView, UpdateOperationInput,
};
use super::ports::{
    BalanceSnapshotRepository, Clock, InvestmentCatalogReader, InvestmentOpRepository, MAX_LIMIT,
    OpFilter,
};
use crate::features::investments::domain::{
    AssetPrice, InvestmentOp, InvestmentOpType, OpSource, PricedOp, Quantity, compute_portfolio,
    validate_timeline,
};
use crate::shared::application::ports::price_reader::{PriceReader, PriceReaderError};
use crate::shared::domain::money::{Currency, Money};

pub struct InvestmentsService {
    ops: Arc<dyn InvestmentOpRepository>,
    _snapshots: Arc<dyn BalanceSnapshotRepository>,
    catalog: Arc<dyn InvestmentCatalogReader>,
    prices: Arc<dyn PriceReader>,
    clock: Arc<dyn Clock>,
}

impl InvestmentsService {
    pub fn new(
        ops: Arc<dyn InvestmentOpRepository>,
        snapshots: Arc<dyn BalanceSnapshotRepository>,
        catalog: Arc<dyn InvestmentCatalogReader>,
        prices: Arc<dyn PriceReader>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            ops,
            _snapshots: snapshots,
            catalog,
            prices,
            clock,
        }
    }

    pub const fn clock(&self) -> &Arc<dyn Clock> {
        &self.clock
    }

    pub async fn create_operation(
        &self,
        owner_id: Uuid,
        input: CreateOperationInput,
    ) -> Result<InvestmentOp, InvestmentApplicationError> {
        let now = self.clock.now();
        let op = InvestmentOp {
            id: Uuid::new_v4(),
            owner_id,
            date: input.date,
            asset_id: input.asset_id,
            op_type: input.op_type,
            quantity: Quantity::new(input.quantity),
            fiat_amount: input.fiat_amount,
            fiat_currency: input.fiat_currency,
            price_usd: input.price_usd,
            fee_usd: input.fee_usd,
            custodian_id: input.custodian_id,
            custodian_to_id: input.custodian_to_id,
            conversion_id: input.conversion_id,
            note: input.note,
            source: OpSource::Manual,
            external_id: None,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        op.validate()?;
        self.validate_catalog_refs(&op).await?;
        self.validate_with_timeline(owner_id, &op, None).await?;
        self.ops.create(&op).await?;
        Ok(op)
    }

    /// Public application hook for m1.7 imports. Forces `source = import` and
    /// applies the same invariants/timeline checks as manual creation.
    pub async fn create_operation_from_import(
        &self,
        owner_id: Uuid,
        input: ImportOperationInput,
    ) -> Result<InvestmentOp, InvestmentApplicationError> {
        if let Some(existing) = self
            .ops
            .find_by_external_id(owner_id, OpSource::Import, &input.external_id)
            .await?
        {
            return Ok(existing);
        }

        let now = self.clock.now();
        let op = InvestmentOp {
            id: Uuid::new_v4(),
            owner_id,
            date: input.date,
            asset_id: input.asset_id,
            op_type: input.op_type,
            quantity: Quantity::new(input.quantity),
            fiat_amount: input.fiat_amount,
            fiat_currency: input.fiat_currency,
            price_usd: input.price_usd,
            fee_usd: input.fee_usd,
            custodian_id: input.custodian_id,
            custodian_to_id: input.custodian_to_id,
            conversion_id: input.conversion_id,
            note: input.note,
            source: OpSource::Import,
            external_id: Some(input.external_id),
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        op.validate()?;
        self.validate_catalog_refs(&op).await?;
        self.validate_with_timeline(owner_id, &op, None).await?;
        self.ops.create(&op).await?;
        Ok(op)
    }

    pub async fn update_operation(
        &self,
        owner_id: Uuid,
        id: Uuid,
        patch: UpdateOperationInput,
    ) -> Result<InvestmentOp, InvestmentApplicationError> {
        let current = self
            .ops
            .find_live(owner_id, id)
            .await?
            .ok_or(InvestmentApplicationError::NotFound)?;

        if !current.source.is_manual() {
            return Err(InvestmentApplicationError::Forbidden);
        }

        let mut updated = current.clone();
        if let Some(date) = patch.date {
            updated.date = date;
        }
        if let Some(asset_id) = patch.asset_id {
            updated.asset_id = asset_id;
        }
        if let Some(op_type) = patch.op_type {
            updated.op_type = op_type;
        }
        if let Some(quantity) = patch.quantity {
            updated.quantity = Quantity::new(quantity);
        }
        if let Some(fiat_currency) = patch.fiat_currency {
            updated.fiat_currency = fiat_currency;
        }
        if let Some(fiat_amount) = patch.fiat_amount {
            if let Some(money) = &fiat_amount {
                updated.fiat_currency = money.currency;
            }
            updated.fiat_amount = fiat_amount;
        }
        if let Some(price_usd) = patch.price_usd {
            updated.price_usd = price_usd;
        }
        if let Some(fee_usd) = patch.fee_usd {
            updated.fee_usd = fee_usd;
        }
        if let Some(custodian_id) = patch.custodian_id {
            updated.custodian_id = custodian_id;
        }
        if let Some(custodian_to_id) = patch.custodian_to_id {
            updated.custodian_to_id = custodian_to_id;
        }
        if let Some(conversion_id) = patch.conversion_id {
            updated.conversion_id = conversion_id;
        }
        if let Some(note) = patch.note {
            updated.note = note;
        }
        updated.updated_at = self.clock.now();

        updated.validate()?;
        self.validate_catalog_refs(&updated).await?;
        self.validate_with_timeline(owner_id, &updated, Some(&current))
            .await?;
        self.ops.update(&updated).await?;
        Ok(updated)
    }

    pub async fn delete_operation(
        &self,
        owner_id: Uuid,
        id: Uuid,
    ) -> Result<(), InvestmentApplicationError> {
        let current = self
            .ops
            .find_live(owner_id, id)
            .await?
            .ok_or(InvestmentApplicationError::NotFound)?;

        if !current.source.is_manual() {
            return Err(InvestmentApplicationError::Forbidden);
        }

        let timeline = self.ops.timeline(owner_id).await?;
        let remaining: Vec<InvestmentOp> = timeline
            .into_iter()
            .filter(|op| op.id != current.id)
            .collect();
        validate_timeline(&remaining)?;

        self.ops.soft_delete(owner_id, id, self.clock.now()).await?;
        Ok(())
    }

    pub async fn get_operation(
        &self,
        owner_id: Uuid,
        id: Uuid,
    ) -> Result<InvestmentOp, InvestmentApplicationError> {
        self.ops
            .find_live(owner_id, id)
            .await?
            .ok_or(InvestmentApplicationError::NotFound)
    }

    pub async fn list_operations(
        &self,
        owner_id: Uuid,
        mut filter: OpFilter,
    ) -> Result<OperationPage, InvestmentApplicationError> {
        if filter.limit > MAX_LIMIT {
            return Err(InvestmentApplicationError::Validation(format!(
                "limit must be at most {MAX_LIMIT}"
            )));
        }
        filter.limit = filter.limit_or_default();
        if let (Some(from), Some(to)) = (filter.from, filter.to) {
            if from > to {
                return Err(InvestmentApplicationError::Validation(
                    "from must be on or before to".into(),
                ));
            }
        }

        let items = self.ops.list(owner_id, &filter).await?;
        let next_cursor = if items.len() == filter.limit as usize {
            items.last().map(|op| op.id)
        } else {
            None
        };
        Ok(OperationPage { items, next_cursor })
    }

    pub async fn create_conversion(
        &self,
        owner_id: Uuid,
        input: CreateConversionInput,
    ) -> Result<ConversionPair, InvestmentApplicationError> {
        if input.out_asset_id == input.in_asset_id {
            return Err(InvestmentApplicationError::InvalidOperation(
                "conversion assets must differ".into(),
            ));
        }
        if let Some(value) = &input.value_usd {
            if value.currency != Currency::Usd {
                return Err(InvestmentApplicationError::InvalidOperation(
                    "value_usd must be expressed in USD".into(),
                ));
            }
            if value.is_negative() {
                return Err(InvestmentApplicationError::InvalidOperation(
                    "value_usd must be non-negative".into(),
                ));
            }
        }

        let now = self.clock.now();
        let conversion_id = Uuid::new_v4();
        let out_id = Uuid::new_v4();
        let in_id = Uuid::new_v4();

        let out_unit_price = match &input.value_usd {
            Some(value) if !input.out_quantity.is_zero() => value
                .amount
                .checked_div(input.out_quantity)
                .map(|amount| Money::new(amount, Currency::Usd)),
            _ => None,
        };
        let in_unit_price = match &input.value_usd {
            Some(value) if !input.in_quantity.is_zero() => value
                .amount
                .checked_div(input.in_quantity)
                .map(|amount| Money::new(amount, Currency::Usd)),
            _ => None,
        };

        let out = InvestmentOp {
            id: out_id,
            owner_id,
            date: input.date,
            asset_id: input.out_asset_id,
            op_type: InvestmentOpType::ConversionOut,
            quantity: Quantity::new(input.out_quantity),
            fiat_amount: None,
            fiat_currency: Currency::Mxn,
            price_usd: out_unit_price,
            fee_usd: input.fee_usd,
            custodian_id: input.custodian_id,
            custodian_to_id: None,
            conversion_id: Some(conversion_id),
            note: input.note.clone(),
            source: OpSource::Manual,
            external_id: None,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        let incoming = InvestmentOp {
            id: in_id,
            owner_id,
            date: input.date,
            asset_id: input.in_asset_id,
            op_type: InvestmentOpType::ConversionIn,
            quantity: Quantity::new(input.in_quantity),
            fiat_amount: None,
            fiat_currency: Currency::Mxn,
            price_usd: in_unit_price,
            fee_usd: Money::zero(Currency::Usd),
            custodian_id: input.custodian_id,
            custodian_to_id: None,
            conversion_id: Some(conversion_id),
            note: input.note,
            source: OpSource::Manual,
            external_id: None,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        out.validate()?;
        incoming.validate()?;
        self.validate_catalog_refs(&out).await?;
        self.validate_catalog_refs(&incoming).await?;

        let timeline = self.ops.timeline(owner_id).await?;
        let mut proposed = timeline;
        proposed.push(out.clone());
        proposed.push(incoming.clone());
        validate_timeline(&proposed)?;

        self.ops.create_pair(&out, &incoming).await?;
        Ok(ConversionPair {
            conversion_id,
            out,
            in_op: incoming,
        })
    }

    pub async fn get_portfolio(
        &self,
        owner_id: Uuid,
        as_of: Option<NaiveDate>,
        currency: Currency,
    ) -> Result<PortfolioView, InvestmentApplicationError> {
        let as_of = as_of.unwrap_or_else(|| self.clock.today());
        let computation = self.build_portfolio(owner_id, as_of).await?;
        Ok(PortfolioView {
            currency,
            summary: computation.summary,
        })
    }

    pub async fn get_portfolio_by_custodian(
        &self,
        owner_id: Uuid,
        as_of: Option<NaiveDate>,
    ) -> Result<CustodianPortfolioView, InvestmentApplicationError> {
        let as_of = as_of.unwrap_or_else(|| self.clock.today());
        let computation = self.build_portfolio(owner_id, as_of).await?;

        let mut custodians = Vec::with_capacity(computation.by_custodian.len());
        for position in computation.by_custodian {
            let custodian_name = match position.custodian_id {
                Some(id) => self.catalog.custodian(id).await?.map(|item| item.name),
                None => None,
            };
            custodians.push(CustodianValue {
                custodian_id: position.custodian_id,
                custodian_name,
                value_usd: position.value_usd,
                value_mxn: position.value_mxn,
                share_pct: position.share_pct,
            });
        }

        Ok(CustodianPortfolioView {
            as_of: computation.summary.as_of,
            total_value_usd: computation.summary.total_value_usd,
            total_value_mxn: computation.summary.total_value_mxn,
            custodians,
        })
    }

    async fn validate_catalog_refs(
        &self,
        op: &InvestmentOp,
    ) -> Result<(), InvestmentApplicationError> {
        if self.catalog.asset(op.asset_id).await?.is_none() {
            return Err(InvestmentApplicationError::AssetNotFound);
        }
        if let Some(id) = op.custodian_id {
            if self.catalog.custodian(id).await?.is_none() {
                return Err(InvestmentApplicationError::CustodianNotFound);
            }
        }
        if let Some(id) = op.custodian_to_id {
            if self.catalog.custodian(id).await?.is_none() {
                return Err(InvestmentApplicationError::CustodianNotFound);
            }
        }
        Ok(())
    }

    async fn validate_with_timeline(
        &self,
        owner_id: Uuid,
        op: &InvestmentOp,
        replacing: Option<&InvestmentOp>,
    ) -> Result<(), InvestmentApplicationError> {
        let timeline = self.ops.timeline(owner_id).await?;
        let mut proposed: Vec<InvestmentOp> = timeline
            .into_iter()
            .filter(|existing| Some(existing.id) != replacing.map(|old| old.id))
            .collect();
        proposed.push(op.clone());
        validate_timeline(&proposed)?;
        Ok(())
    }

    async fn build_portfolio(
        &self,
        owner_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<
        crate::features::investments::domain::PortfolioComputation,
        InvestmentApplicationError,
    > {
        let mut ops = self.ops.list_live_until(owner_id, as_of).await?;
        ops.sort_by_key(|op| (op.date, op.created_at, op.id));

        let derived_fx = derive_fallback_fx(&ops);
        let as_of_quote = self
            .prices
            .usd_mxn_rate(as_of)
            .await
            .map_err(map_price_error)?;
        let mut estimated_fx = as_of_quote.is_none();
        let as_of_fx = as_of_quote
            .as_ref()
            .map(|quote| quote.usd_mxn)
            .or(derived_fx);

        let mut asset_ids: HashSet<Uuid> = HashSet::new();
        let mut recorded_prices: HashMap<Uuid, (NaiveDate, Decimal)> = HashMap::new();
        for op in &ops {
            asset_ids.insert(op.asset_id);
            if let Some(price) = &op.price_usd {
                recorded_prices.insert(op.asset_id, (op.date, price.amount));
            }
        }

        let mut assets = HashMap::new();
        let mut prices = HashMap::new();
        for asset_id in asset_ids {
            if let Some(asset) = self.catalog.asset(asset_id).await? {
                assets.insert(asset_id, asset);
            }

            let quote = self
                .prices
                .latest_price_usd(asset_id, as_of)
                .await
                .map_err(map_price_error)?;
            if let Some(quote) = quote {
                prices.insert(
                    asset_id,
                    AssetPrice {
                        price_usd: quote.price_usd,
                        date: quote.date,
                        from_recorded: false,
                    },
                );
            } else if let Some((date, price_usd)) = recorded_prices.get(&asset_id) {
                prices.insert(
                    asset_id,
                    AssetPrice {
                        price_usd: *price_usd,
                        date: *date,
                        from_recorded: true,
                    },
                );
            }
        }

        let mut snapshot_cache: HashMap<(Uuid, NaiveDate), Option<Decimal>> = HashMap::new();
        let conversion_values = self
            .resolve_conversion_values(&ops, &mut snapshot_cache)
            .await?;

        let mut fx_cache: HashMap<NaiveDate, Option<Decimal>> = HashMap::new();
        let mut priced_ops = Vec::with_capacity(ops.len());
        for op in ops {
            let fx = self
                .fx_for_date(
                    op.date,
                    &mut fx_cache,
                    derived_fx,
                    as_of_fx,
                    &mut estimated_fx,
                )
                .await?;

            let mut executed_price_usd = op.price_usd.as_ref().map(|price| price.amount);
            if executed_price_usd.is_none() {
                if let (Some(fiat), Some(fx)) = (&op.fiat_amount, fx) {
                    let quantity = op.quantity.decimal().abs();
                    if !quantity.is_zero() {
                        executed_price_usd = fiat
                            .amount
                            .checked_div(fx)
                            .and_then(|usd| usd.checked_div(quantity));
                    }
                }
            }

            let conversion_value_usd = if op.op_type.is_conversion() {
                conversion_values.get(&op.id).copied().flatten()
            } else {
                None
            };

            let needs_snapshot = match op.op_type {
                InvestmentOpType::Buy | InvestmentOpType::Sell => executed_price_usd.is_none(),
                InvestmentOpType::ConversionIn | InvestmentOpType::ConversionOut => {
                    conversion_value_usd.is_none()
                }
                _ => false,
            };
            if needs_snapshot {
                if let Some(price) = self
                    .snapshot_price_for_date(op.asset_id, op.date, &mut snapshot_cache)
                    .await?
                {
                    executed_price_usd = Some(price);
                }
            }

            if op.op_type.is_conversion() && conversion_value_usd.is_none() {
                if let Some(price) = executed_price_usd {
                    let quantity = op.quantity.decimal().abs();
                    if let Some(value) = quantity.checked_mul(price) {
                        priced_ops.push(PricedOp {
                            op,
                            executed_price_usd,
                            fx_mxn_per_usd: fx,
                            conversion_value_usd: Some(value),
                        });
                        continue;
                    }
                }
            }

            priced_ops.push(PricedOp {
                op,
                executed_price_usd,
                fx_mxn_per_usd: fx,
                conversion_value_usd,
            });
        }

        let input = crate::features::investments::domain::PortfolioInput {
            as_of,
            ops: priced_ops,
            assets,
            prices,
            as_of_fx,
            estimated_fx,
        };

        Ok(compute_portfolio(input)?)
    }

    async fn fx_for_date(
        &self,
        date: NaiveDate,
        cache: &mut HashMap<NaiveDate, Option<Decimal>>,
        fallback: Option<Decimal>,
        as_of_rate: Option<Decimal>,
        estimated_fx: &mut bool,
    ) -> Result<Option<Decimal>, InvestmentApplicationError> {
        if let Some(value) = cache.get(&date) {
            return Ok(*value);
        }
        let quote = self
            .prices
            .usd_mxn_rate(date)
            .await
            .map_err(map_price_error)?;
        let value = match quote {
            Some(quote) => Some(quote.usd_mxn),
            None => {
                *estimated_fx = true;
                fallback.or(as_of_rate)
            }
        };
        cache.insert(date, value);
        Ok(value)
    }

    async fn snapshot_price_for_date(
        &self,
        asset_id: Uuid,
        date: NaiveDate,
        cache: &mut HashMap<(Uuid, NaiveDate), Option<Decimal>>,
    ) -> Result<Option<Decimal>, InvestmentApplicationError> {
        if let Some(value) = cache.get(&(asset_id, date)) {
            return Ok(*value);
        }
        let quote = self
            .prices
            .latest_price_usd(asset_id, date)
            .await
            .map_err(map_price_error)?;
        let value = quote.map(|quote| quote.price_usd);
        cache.insert((asset_id, date), value);
        Ok(value)
    }

    async fn resolve_conversion_values(
        &self,
        ops: &[InvestmentOp],
        snapshot_cache: &mut HashMap<(Uuid, NaiveDate), Option<Decimal>>,
    ) -> Result<HashMap<Uuid, Option<Decimal>>, InvestmentApplicationError> {
        let mut values: HashMap<Uuid, Option<Decimal>> = HashMap::new();
        let mut groups: HashMap<Uuid, Vec<usize>> = HashMap::new();
        for (index, op) in ops.iter().enumerate() {
            if op.op_type.is_conversion() {
                if let Some(conversion_id) = op.conversion_id {
                    groups.entry(conversion_id).or_default().push(index);
                }
            }
        }

        for indices in groups.values() {
            let mut value: Option<Decimal> = None;
            for index in indices {
                let op = &ops[*index];
                if op.op_type == InvestmentOpType::ConversionIn {
                    if let Some(price) = &op.price_usd {
                        value = op.quantity.decimal().abs().checked_mul(price.amount);
                        if value.is_some() {
                            break;
                        }
                    }
                }
            }
            if value.is_none() {
                for index in indices {
                    let op = &ops[*index];
                    if op.op_type == InvestmentOpType::ConversionOut {
                        if let Some(price) = &op.price_usd {
                            value = op.quantity.decimal().abs().checked_mul(price.amount);
                            if value.is_some() {
                                break;
                            }
                        }
                    }
                }
            }
            if value.is_none() {
                for index in indices {
                    let op = &ops[*index];
                    if let Some(price) = self
                        .snapshot_price_for_date(op.asset_id, op.date, snapshot_cache)
                        .await?
                    {
                        value = op.quantity.decimal().abs().checked_mul(price);
                        if value.is_some() {
                            break;
                        }
                    }
                }
            }
            for index in indices {
                values.insert(ops[*index].id, value);
            }
        }

        for op in ops {
            if op.op_type.is_conversion() && op.conversion_id.is_none() {
                let mut value = op
                    .price_usd
                    .as_ref()
                    .and_then(|price| op.quantity.decimal().abs().checked_mul(price.amount));
                if value.is_none() {
                    if let Some(price) = self
                        .snapshot_price_for_date(op.asset_id, op.date, snapshot_cache)
                        .await?
                    {
                        value = op.quantity.decimal().abs().checked_mul(price);
                    }
                }
                values.insert(op.id, value);
            }
        }

        Ok(values)
    }
}

fn derive_fallback_fx(ops: &[InvestmentOp]) -> Option<Decimal> {
    let mut best: Option<(NaiveDate, Decimal)> = None;
    for op in ops {
        let quantity = op.quantity.decimal().abs();
        if quantity.is_zero() {
            continue;
        }
        let (Some(fiat), Some(price)) = (&op.fiat_amount, &op.price_usd) else {
            continue;
        };
        let Some(usd) = quantity.checked_mul(price.amount) else {
            continue;
        };
        if usd.is_zero() {
            continue;
        }
        let Some(rate) = fiat.amount.checked_div(usd) else {
            continue;
        };
        if best.is_none_or(|(date, _)| op.date >= date) {
            best = Some((op.date, rate));
        }
    }
    best.map(|(_, rate)| rate)
}

fn map_price_error(error: PriceReaderError) -> InvestmentApplicationError {
    tracing::error!(error = %error, "investment price reader failure");
    InvestmentApplicationError::Internal
}
