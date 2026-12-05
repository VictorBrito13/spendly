use std::collections::{BTreeMap, HashMap};

use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use uuid::Uuid;

use super::entities::{AssetInfo, InvestmentOp};
use super::enums::InvestmentOpType;
use super::error::InvestmentError;

#[derive(Debug, Clone)]
pub struct AssetPrice {
    pub price_usd: Decimal,
    pub date: NaiveDate,
    /// True when the price came from an operation's recorded `price_usd`
    /// instead of a `price_snapshots` quote.
    pub from_recorded: bool,
}

#[derive(Debug, Clone)]
pub struct PricedOp {
    pub op: InvestmentOp,
    /// Executed unit price in USD when one can be resolved.
    pub executed_price_usd: Option<Decimal>,
    /// USD/MXN rate for the operation date (resolved/fallback chain).
    pub fx_mxn_per_usd: Option<Decimal>,
    /// Total USD value of a conversion (shared by the in/out pair).
    pub conversion_value_usd: Option<Decimal>,
}

#[derive(Debug, Clone)]
pub struct PortfolioInput {
    pub as_of: NaiveDate,
    pub ops: Vec<PricedOp>,
    pub assets: HashMap<Uuid, AssetInfo>,
    pub prices: HashMap<Uuid, AssetPrice>,
    pub as_of_fx: Option<Decimal>,
    pub estimated_fx: bool,
}

#[derive(Debug, Clone)]
pub struct AssetPosition {
    pub asset_id: Uuid,
    pub symbol: String,
    pub class: String,
    pub kind: Option<String>,
    pub quantity: Decimal,
    pub price_usd: Option<Decimal>,
    pub price_date: Option<NaiveDate>,
    pub value_usd: Decimal,
    pub value_mxn: Decimal,
    pub wac_usd: Option<Decimal>,
    pub net_invested_mxn: Decimal,
    pub pnl_mxn: Decimal,
    pub realized_pnl_mxn: Decimal,
    pub unrealized_pnl_mxn: Decimal,
    pub share_pct: Decimal,
    pub liquid: bool,
    pub unpriced: bool,
}

#[derive(Debug, Clone)]
pub struct ClassPosition {
    pub class: String,
    pub value_mxn: Decimal,
    pub share_pct: Decimal,
}

#[derive(Debug, Clone)]
pub struct CustodianPosition {
    pub custodian_id: Option<Uuid>,
    pub value_usd: Decimal,
    pub value_mxn: Decimal,
    pub share_pct: Decimal,
}

#[derive(Debug, Clone)]
pub struct PortfolioSummary {
    pub as_of: NaiveDate,
    pub priced_at: Option<NaiveDate>,
    pub stale_price_assets: Vec<Uuid>,
    pub unpriced_assets: Vec<Uuid>,
    pub net_invested_mxn: Decimal,
    pub total_value_usd: Decimal,
    pub total_value_mxn: Decimal,
    pub pnl_mxn: Decimal,
    pub realized_pnl_mxn: Decimal,
    pub unrealized_pnl_mxn: Decimal,
    pub return_pct: Option<Decimal>,
    pub fees_usd_total: Decimal,
    pub fees_mxn_total: Decimal,
    pub liquid_value_mxn: Decimal,
    pub volatile_value_mxn: Decimal,
    pub liquid_pct: Decimal,
    pub volatile_pct: Decimal,
    pub estimated_fx: bool,
    pub warnings: Vec<String>,
    pub by_asset: Vec<AssetPosition>,
    pub by_class: Vec<ClassPosition>,
}

#[derive(Debug, Clone)]
pub struct PortfolioComputation {
    pub summary: PortfolioSummary,
    pub by_custodian: Vec<CustodianPosition>,
}

#[derive(Debug, Clone)]
struct AssetState {
    quantity: Decimal,
    cost_usd: Decimal,
    cost_complete: bool,
    pnl_complete: bool,
    realized_mxn: Decimal,
    net_invested_mxn: Decimal,
    custodian_qty: HashMap<Option<Uuid>, Decimal>,
}

impl AssetState {
    fn new() -> Self {
        Self {
            quantity: Decimal::ZERO,
            cost_usd: Decimal::ZERO,
            cost_complete: true,
            pnl_complete: true,
            realized_mxn: Decimal::ZERO,
            net_invested_mxn: Decimal::ZERO,
            custodian_qty: HashMap::new(),
        }
    }
}

pub fn round_money(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

pub fn round_pct(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

fn add(a: Decimal, b: Decimal) -> Result<Decimal, InvestmentError> {
    a.checked_add(b)
        .ok_or_else(|| InvestmentError::InvalidOperation("decimal overflow".into()))
}

fn sub(a: Decimal, b: Decimal) -> Result<Decimal, InvestmentError> {
    a.checked_sub(b)
        .ok_or_else(|| InvestmentError::InvalidOperation("decimal overflow".into()))
}

fn mul(a: Decimal, b: Decimal) -> Result<Decimal, InvestmentError> {
    a.checked_mul(b)
        .ok_or_else(|| InvestmentError::InvalidOperation("decimal overflow".into()))
}

fn div(a: Decimal, b: Decimal) -> Result<Decimal, InvestmentError> {
    if b.is_zero() {
        return Err(InvestmentError::InvalidOperation("division by zero".into()));
    }
    a.checked_div(b)
        .ok_or_else(|| InvestmentError::InvalidOperation("decimal overflow".into()))
}

fn shift_custodian(
    state: &mut AssetState,
    custodian_id: Option<Uuid>,
    delta: Decimal,
) -> Result<(), InvestmentError> {
    let entry = state
        .custodian_qty
        .entry(custodian_id)
        .or_insert(Decimal::ZERO);
    *entry = add(*entry, delta)?;
    Ok(())
}

fn resolve_avg(state: &AssetState) -> Option<Decimal> {
    if state.quantity.is_zero() {
        return None;
    }
    state.cost_usd.checked_div(state.quantity)
}

pub fn compute_portfolio(input: PortfolioInput) -> Result<PortfolioComputation, InvestmentError> {
    let mut states: HashMap<Uuid, AssetState> = HashMap::new();
    let mut fees_usd = Decimal::ZERO;
    let mut has_unpaired_conversion = false;
    let mut has_unpriced_conversion = false;

    let mut ops = input.ops;
    ops.sort_by_key(|priced| (priced.op.date, priced.op.created_at, priced.op.id));

    for priced in &ops {
        let op = &priced.op;
        let abs_quantity = op.quantity.decimal().abs();
        let state = states.entry(op.asset_id).or_insert_with(AssetState::new);

        fees_usd = add(fees_usd, op.fee_usd.amount)?;

        if op.op_type.is_conversion() && op.conversion_id.is_none() {
            has_unpaired_conversion = true;
        }

        if op.op_type.is_buy_or_sell() {
            if let Some(fiat) = &op.fiat_amount {
                let signed = if op.op_type == InvestmentOpType::Buy {
                    fiat.amount
                } else {
                    -fiat.amount
                };
                state.net_invested_mxn = add(state.net_invested_mxn, signed)?;
            }
        }

        match op.op_type {
            InvestmentOpType::Buy => {
                shift_custodian(state, op.custodian_id, abs_quantity)?;
                state.quantity = add(state.quantity, abs_quantity)?;
                match priced.executed_price_usd {
                    Some(price) => {
                        let cost = mul(abs_quantity, price)?;
                        state.cost_usd = add(state.cost_usd, cost)?;
                    }
                    None => {
                        state.cost_complete = false;
                        state.pnl_complete = false;
                    }
                }
            }
            InvestmentOpType::Sell => {
                shift_custodian(state, op.custodian_id, -abs_quantity)?;
                let avg = resolve_avg(state);
                match (avg, priced.executed_price_usd) {
                    (Some(avg), Some(price)) => {
                        let removed = mul(avg, abs_quantity)?;
                        let realized = mul(abs_quantity, sub(price, avg)?)?;
                        match priced.fx_mxn_per_usd {
                            Some(fx) => {
                                state.realized_mxn = add(state.realized_mxn, mul(realized, fx)?)?;
                            }
                            None => state.pnl_complete = false,
                        }
                        state.cost_usd = sub(state.cost_usd, removed)?;
                        if state.cost_usd < Decimal::ZERO {
                            state.cost_usd = Decimal::ZERO;
                        }
                    }
                    _ => {
                        state.pnl_complete = false;
                    }
                }
                state.quantity = sub(state.quantity, abs_quantity)?;
                if state.quantity < Decimal::ZERO {
                    return Err(InvestmentError::InsufficientPosition);
                }
                if state.quantity.is_zero() {
                    state.cost_usd = Decimal::ZERO;
                }
            }
            InvestmentOpType::Transfer => {
                let (Some(from), Some(to)) = (op.custodian_id, op.custodian_to_id) else {
                    return Err(InvestmentError::InvalidTransfer(
                        "transfer requires both custodians".into(),
                    ));
                };
                shift_custodian(state, Some(from), -abs_quantity)?;
                shift_custodian(state, Some(to), abs_quantity)?;
            }
            InvestmentOpType::Bonus | InvestmentOpType::Yield => {
                shift_custodian(state, op.custodian_id, abs_quantity)?;
                state.quantity = add(state.quantity, abs_quantity)?;
            }
            InvestmentOpType::Adjustment => {
                let signed = op.quantity.decimal();
                shift_custodian(state, op.custodian_id, signed)?;
                let avg = resolve_avg(state);
                if let Some(avg) = avg {
                    let delta_cost = mul(signed, avg)?;
                    state.cost_usd = add(state.cost_usd, delta_cost)?;
                    if state.cost_usd < Decimal::ZERO {
                        state.cost_usd = Decimal::ZERO;
                    }
                }
                state.quantity = add(state.quantity, signed)?;
                if state.quantity < Decimal::ZERO {
                    return Err(InvestmentError::InsufficientPosition);
                }
                if state.quantity.is_zero() {
                    state.cost_usd = Decimal::ZERO;
                }
            }
            InvestmentOpType::ConversionOut => {
                shift_custodian(state, op.custodian_id, -abs_quantity)?;
                let avg = resolve_avg(state);
                let proceeds = match priced.conversion_value_usd {
                    Some(value) => Some(value),
                    None => match priced.executed_price_usd {
                        Some(price) => Some(mul(abs_quantity, price)?),
                        None => None,
                    },
                };
                match (avg, proceeds) {
                    (Some(avg), Some(proceeds)) => {
                        let removed = mul(avg, abs_quantity)?;
                        let realized = sub(proceeds, removed)?;
                        match priced.fx_mxn_per_usd {
                            Some(fx) => {
                                state.realized_mxn = add(state.realized_mxn, mul(realized, fx)?)?;
                            }
                            None => state.pnl_complete = false,
                        }
                        state.cost_usd = sub(state.cost_usd, removed)?;
                        if state.cost_usd < Decimal::ZERO {
                            state.cost_usd = Decimal::ZERO;
                        }
                    }
                    _ => {
                        state.pnl_complete = false;
                        has_unpriced_conversion = true;
                    }
                }
                state.quantity = sub(state.quantity, abs_quantity)?;
                if state.quantity < Decimal::ZERO {
                    return Err(InvestmentError::InsufficientPosition);
                }
                if state.quantity.is_zero() {
                    state.cost_usd = Decimal::ZERO;
                }
            }
            InvestmentOpType::ConversionIn => {
                shift_custodian(state, op.custodian_id, abs_quantity)?;
                state.quantity = add(state.quantity, abs_quantity)?;
                match priced.conversion_value_usd {
                    Some(value) => {
                        state.cost_usd = add(state.cost_usd, value)?;
                    }
                    None => {
                        state.cost_complete = false;
                        state.pnl_complete = false;
                        has_unpriced_conversion = true;
                    }
                }
            }
        }
    }

    let as_of_fx = input.as_of_fx;
    let mut unpriced_assets = Vec::new();
    let mut stale_price_assets = Vec::new();
    let mut priced_at: Option<NaiveDate> = None;
    let mut total_value_usd = Decimal::ZERO;
    let mut total_value_mxn = Decimal::ZERO;
    let mut realized_total_mxn = Decimal::ZERO;
    let mut unrealized_total_mxn = Decimal::ZERO;
    let mut liquid_value_mxn = Decimal::ZERO;
    let mut volatile_value_mxn = Decimal::ZERO;
    let mut positions: Vec<AssetPosition> = Vec::new();
    let mut class_values: BTreeMap<String, Decimal> = BTreeMap::new();

    for (asset_id, state) in &states {
        let asset = input.assets.get(asset_id);
        let price = input.prices.get(asset_id);
        let quantity = state.quantity;
        let complete = as_of_fx.is_some()
            && state.cost_complete
            && state.pnl_complete
            && (quantity.is_zero() || price.is_some());

        if let Some(price) = price {
            if let Some(current) = priced_at {
                if price.date > current {
                    priced_at = Some(price.date);
                }
            } else {
                priced_at = Some(price.date);
            }
            if price.date < input.as_of || price.from_recorded {
                stale_price_assets.push(*asset_id);
            }
        }

        let wac_usd = if quantity > Decimal::ZERO {
            state.cost_usd.checked_div(quantity)
        } else {
            None
        };

        let (value_usd, value_mxn, realized_mxn, unrealized_mxn, unpriced) = if complete {
            let price_usd = price.map(|p| p.price_usd).unwrap_or_default();
            let fx = as_of_fx.unwrap_or_default();
            let value_usd = mul(quantity, price_usd)?;
            let value_mxn = mul(value_usd, fx)?;
            let unrealized_usd = sub(value_usd, state.cost_usd)?;
            let unrealized_mxn = mul(unrealized_usd, fx)?;
            total_value_usd = add(total_value_usd, value_usd)?;
            total_value_mxn = add(total_value_mxn, value_mxn)?;
            realized_total_mxn = add(realized_total_mxn, state.realized_mxn)?;
            unrealized_total_mxn = add(unrealized_total_mxn, unrealized_mxn)?;
            if asset.is_some_and(AssetInfo::is_liquid) {
                liquid_value_mxn = add(liquid_value_mxn, value_mxn)?;
            } else {
                volatile_value_mxn = add(volatile_value_mxn, value_mxn)?;
            }
            (
                value_usd,
                value_mxn,
                state.realized_mxn,
                unrealized_mxn,
                false,
            )
        } else {
            unpriced_assets.push(*asset_id);
            (
                Decimal::ZERO,
                Decimal::ZERO,
                Decimal::ZERO,
                Decimal::ZERO,
                true,
            )
        };

        let class = asset
            .map(|a| a.class.clone())
            .unwrap_or_else(|| "unknown".to_string());
        if complete {
            let entry = class_values.entry(class.clone()).or_insert(Decimal::ZERO);
            *entry = add(*entry, value_mxn)?;
        }

        positions.push(AssetPosition {
            asset_id: *asset_id,
            symbol: asset
                .map(|a| a.symbol.clone())
                .unwrap_or_else(|| asset_id.to_string()),
            class,
            kind: asset.and_then(|a| a.kind.clone()),
            quantity,
            price_usd: price.map(|p| p.price_usd),
            price_date: price.map(|p| p.date),
            value_usd,
            value_mxn,
            wac_usd,
            net_invested_mxn: state.net_invested_mxn,
            pnl_mxn: add(realized_mxn, unrealized_mxn)?,
            realized_pnl_mxn: realized_mxn,
            unrealized_pnl_mxn: unrealized_mxn,
            share_pct: Decimal::ZERO,
            liquid: asset.is_some_and(AssetInfo::is_liquid),
            unpriced,
        });
    }

    positions.sort_by(|a, b| a.symbol.cmp(&b.symbol));
    for position in &mut positions {
        if !total_value_mxn.is_zero() {
            position.share_pct = round_pct(div(
                mul(position.value_mxn, Decimal::from(100))?,
                total_value_mxn,
            )?);
        }
        position.value_usd = round_money(position.value_usd);
        position.value_mxn = round_money(position.value_mxn);
        position.net_invested_mxn = round_money(position.net_invested_mxn);
        position.pnl_mxn = round_money(position.pnl_mxn);
        position.realized_pnl_mxn = round_money(position.realized_pnl_mxn);
        position.unrealized_pnl_mxn = round_money(position.unrealized_pnl_mxn);
    }

    let mut by_class = Vec::with_capacity(class_values.len());
    for (class, value_mxn) in class_values {
        let share_pct = if total_value_mxn.is_zero() {
            Decimal::ZERO
        } else {
            round_pct(div(mul(value_mxn, Decimal::from(100))?, total_value_mxn)?)
        };
        by_class.push(ClassPosition {
            class,
            value_mxn: round_money(value_mxn),
            share_pct,
        });
    }

    let mut custodian_totals: BTreeMap<Option<Uuid>, (Decimal, Decimal)> = BTreeMap::new();
    for (asset_id, state) in &states {
        let complete = as_of_fx.is_some()
            && state.cost_complete
            && state.pnl_complete
            && (state.quantity.is_zero() || input.prices.contains_key(asset_id));
        if !complete {
            continue;
        }
        let price_usd = input
            .prices
            .get(asset_id)
            .map(|p| p.price_usd)
            .unwrap_or_default();
        let fx = as_of_fx.unwrap_or_default();
        for (custodian_id, quantity) in &state.custodian_qty {
            if quantity.is_zero() {
                continue;
            }
            let value_usd = mul(*quantity, price_usd)?;
            let value_mxn = mul(value_usd, fx)?;
            let entry = custodian_totals
                .entry(*custodian_id)
                .or_insert((Decimal::ZERO, Decimal::ZERO));
            entry.0 = add(entry.0, value_usd)?;
            entry.1 = add(entry.1, value_mxn)?;
        }
    }

    let mut by_custodian: Vec<CustodianPosition> = Vec::with_capacity(custodian_totals.len());
    for (custodian_id, (value_usd, value_mxn)) in custodian_totals {
        let share_pct = if total_value_mxn.is_zero() {
            Decimal::ZERO
        } else {
            round_pct(div(mul(value_mxn, Decimal::from(100))?, total_value_mxn)?)
        };
        by_custodian.push(CustodianPosition {
            custodian_id,
            value_usd: round_money(value_usd),
            value_mxn: round_money(value_mxn),
            share_pct,
        });
    }
    by_custodian.sort_by(|a, b| {
        b.value_mxn
            .cmp(&a.value_mxn)
            .then_with(|| a.custodian_id.cmp(&b.custodian_id))
    });

    let net_invested_mxn = states
        .values()
        .try_fold(Decimal::ZERO, |acc, state| add(acc, state.net_invested_mxn))?;
    let pnl_mxn = add(realized_total_mxn, unrealized_total_mxn)?;
    let return_pct = if net_invested_mxn > Decimal::ZERO {
        Some(round_pct(div(
            mul(pnl_mxn, Decimal::from(100))?,
            net_invested_mxn,
        )?))
    } else {
        None
    };

    let fees_usd_total = round_money(fees_usd);
    let fees_mxn_total = match as_of_fx {
        Some(fx) => round_money(mul(fees_usd, fx)?),
        None => Decimal::ZERO,
    };

    let liquid_pct = if total_value_mxn.is_zero() {
        Decimal::ZERO
    } else {
        round_pct(div(
            mul(liquid_value_mxn, Decimal::from(100))?,
            total_value_mxn,
        )?)
    };
    let volatile_pct = if total_value_mxn.is_zero() {
        Decimal::ZERO
    } else {
        round_pct(div(
            mul(volatile_value_mxn, Decimal::from(100))?,
            total_value_mxn,
        )?)
    };

    let mut warnings = Vec::new();
    if has_unpaired_conversion {
        warnings.push("unpaired_conversion".to_string());
    }
    if has_unpriced_conversion {
        warnings.push("unpriced_conversion".to_string());
    }
    if !unpriced_assets.is_empty() {
        warnings.push("unpriced_assets".to_string());
    }
    if input.estimated_fx {
        warnings.push("estimated_fx".to_string());
    }
    if as_of_fx.is_none() {
        warnings.push("fx_unavailable".to_string());
    }

    unpriced_assets.sort();
    stale_price_assets.sort();
    stale_price_assets.dedup();

    let summary = PortfolioSummary {
        as_of: input.as_of,
        priced_at,
        stale_price_assets,
        unpriced_assets,
        net_invested_mxn: round_money(net_invested_mxn),
        total_value_usd: round_money(total_value_usd),
        total_value_mxn: round_money(total_value_mxn),
        pnl_mxn: round_money(pnl_mxn),
        realized_pnl_mxn: round_money(realized_total_mxn),
        unrealized_pnl_mxn: round_money(unrealized_total_mxn),
        return_pct,
        fees_usd_total,
        fees_mxn_total,
        liquid_value_mxn: round_money(liquid_value_mxn),
        volatile_value_mxn: round_money(volatile_value_mxn),
        liquid_pct,
        volatile_pct,
        estimated_fx: input.estimated_fx,
        warnings,
        by_asset: positions,
        by_class,
    };

    Ok(PortfolioComputation {
        summary,
        by_custodian,
    })
}
