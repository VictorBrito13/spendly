use std::str::FromStr;

use rust_decimal::Decimal;
use uuid::Uuid;

use spendly_backend::features::investments::domain::{
    InvestmentOpType, compute_portfolio, round_money,
};
use spendly_backend::shared::domain::money::{Currency, Money};

use super::support::{BTC, ETH, MXN, OWNER, SOL, USDC, asset, buy, input, op, priced, sell};

fn dec(value: &str) -> Decimal {
    Decimal::from_str(value).unwrap()
}

#[test]
fn given_controlled_60k_80k_90k_case_when_computed_then_wac_realized_and_unrealized_match() {
    let fx = dec("20");
    let date = "2026-01-04";
    let ops = vec![
        priced(
            buy(
                OWNER,
                BTC,
                dec("1"),
                dec("60000"),
                Some(dec("1200000")),
                "2026-01-01",
            ),
            Some(dec("60000")),
            Some(fx),
            None,
        ),
        priced(
            buy(
                OWNER,
                BTC,
                dec("1"),
                dec("80000"),
                Some(dec("1600000")),
                "2026-01-02",
            ),
            Some(dec("80000")),
            Some(fx),
            None,
        ),
        priced(
            sell(
                OWNER,
                BTC,
                dec("1"),
                dec("90000"),
                Some(dec("1800000")),
                "2026-01-03",
            ),
            Some(dec("90000")),
            Some(fx),
            None,
        ),
    ];

    let result = compute_portfolio(input(
        date,
        ops,
        vec![asset(BTC, "BTC", "crypto", Some("coin"))],
        vec![(BTC, dec("75000"))],
        fx,
    ))
    .unwrap();

    assert_eq!(result.summary.net_invested_mxn, dec("1000000"));
    assert_eq!(result.summary.realized_pnl_mxn, dec("400000"));
    assert_eq!(result.summary.unrealized_pnl_mxn, dec("100000"));
    assert_eq!(result.summary.pnl_mxn, dec("500000"));
    assert_eq!(result.summary.return_pct, Some(dec("50")));
    assert_eq!(result.summary.total_value_mxn, dec("1500000"));
    assert_eq!(result.summary.by_asset[0].quantity, dec("1"));
    assert_eq!(
        round_money(result.summary.by_asset[0].wac_usd.unwrap()),
        dec("70000")
    );
}

#[test]
fn given_bonus_and_yield_when_computed_then_quantity_grows_at_zero_cost_and_net_invested_is_unchanged()
 {
    let fx = dec("20");
    let buy_op = buy(
        OWNER,
        BTC,
        dec("1"),
        dec("100"),
        Some(dec("2000")),
        "2026-01-01",
    );
    let bonus = op(OWNER, BTC, InvestmentOpType::Bonus, dec("1"), "2026-01-02");
    let yield_op = op(OWNER, BTC, InvestmentOpType::Yield, dec("1"), "2026-01-03");
    let ops = vec![
        priced(buy_op, Some(dec("100")), Some(fx), None),
        priced(bonus, None, Some(fx), None),
        priced(yield_op, None, Some(fx), None),
    ];
    let result = compute_portfolio(input(
        "2026-01-04",
        ops,
        vec![asset(BTC, "BTC", "crypto", Some("coin"))],
        vec![(BTC, dec("100"))],
        fx,
    ))
    .unwrap();

    assert_eq!(result.summary.by_asset[0].quantity, dec("3"));
    assert_eq!(result.summary.net_invested_mxn, dec("2000"));
    assert_eq!(result.summary.fees_usd_total, Decimal::ZERO);
    let wac = result.summary.by_asset[0].wac_usd.unwrap();
    assert_eq!(round_money(wac), dec("33.33"));
    assert_eq!(result.summary.total_value_mxn, dec("6000"));
    assert_eq!(result.summary.unrealized_pnl_mxn, dec("4000"));
}

#[test]
fn given_signed_adjustment_when_computed_then_position_moves_at_current_wac_without_realized_pnl() {
    let fx = dec("20");
    let buy_op = buy(
        OWNER,
        BTC,
        dec("5"),
        dec("100"),
        Some(dec("10000")),
        "2026-01-01",
    );
    let mut adjustment = op(
        OWNER,
        BTC,
        InvestmentOpType::Adjustment,
        dec("-2"),
        "2026-01-02",
    );
    adjustment.note = Some("broker correction".into());
    let ops = vec![
        priced(buy_op, Some(dec("100")), Some(fx), None),
        priced(adjustment, None, Some(fx), None),
    ];
    let result = compute_portfolio(input(
        "2026-01-03",
        ops,
        vec![asset(BTC, "BTC", "crypto", Some("coin"))],
        vec![(BTC, dec("100"))],
        fx,
    ))
    .unwrap();

    assert_eq!(result.summary.by_asset[0].quantity, dec("3"));
    assert_eq!(result.summary.realized_pnl_mxn, Decimal::ZERO);
    assert_eq!(result.summary.unrealized_pnl_mxn, Decimal::ZERO);
    assert_eq!(result.summary.net_invested_mxn, dec("10000"));
    assert_eq!(result.summary.by_asset[0].wac_usd, Some(dec("100")));
}

#[test]
fn given_conversion_pair_when_computed_then_out_realizes_and_in_takes_the_value_as_basis() {
    let fx = dec("20");
    let conversion_id = Uuid::new_v4();
    let buy_eth = buy(
        OWNER,
        ETH,
        dec("1"),
        dec("2000"),
        Some(dec("40000")),
        "2026-01-01",
    );
    let mut out = op(
        OWNER,
        ETH,
        InvestmentOpType::ConversionOut,
        dec("1"),
        "2026-01-02",
    );
    out.conversion_id = Some(conversion_id);
    let mut incoming = op(
        OWNER,
        SOL,
        InvestmentOpType::ConversionIn,
        dec("20"),
        "2026-01-02",
    );
    incoming.conversion_id = Some(conversion_id);
    let ops = vec![
        priced(buy_eth, Some(dec("2000")), Some(fx), None),
        priced(out, None, Some(fx), Some(dec("3000"))),
        priced(incoming, None, Some(fx), Some(dec("3000"))),
    ];
    let result = compute_portfolio(input(
        "2026-01-03",
        ops,
        vec![
            asset(ETH, "ETH", "crypto", Some("coin")),
            asset(SOL, "SOL", "crypto", Some("coin")),
        ],
        vec![(ETH, dec("0")), (SOL, dec("150"))],
        fx,
    ))
    .unwrap();

    assert_eq!(result.summary.net_invested_mxn, dec("40000"));
    assert_eq!(result.summary.realized_pnl_mxn, dec("20000"));
    assert_eq!(result.summary.unrealized_pnl_mxn, Decimal::ZERO);
    assert_eq!(result.summary.pnl_mxn, dec("20000"));
    let sol = result
        .summary
        .by_asset
        .iter()
        .find(|position| position.symbol == "SOL")
        .unwrap();
    assert_eq!(sol.quantity, dec("20"));
    assert_eq!(round_money(sol.wac_usd.unwrap()), dec("150"));
}

#[test]
fn given_unpaired_and_unpriced_conversion_when_computed_then_warned_and_never_zero_priced() {
    let fx = dec("20");
    let buy_eth = buy(
        OWNER,
        ETH,
        dec("1"),
        dec("2000"),
        Some(dec("40000")),
        "2026-01-01",
    );
    let out = op(
        OWNER,
        ETH,
        InvestmentOpType::ConversionOut,
        dec("1"),
        "2026-01-02",
    );
    let ops = vec![
        priced(buy_eth, Some(dec("2000")), Some(fx), None),
        priced(out, None, Some(fx), None),
    ];
    let result = compute_portfolio(input(
        "2026-01-03",
        ops,
        vec![asset(ETH, "ETH", "crypto", Some("coin"))],
        vec![(ETH, dec("2000"))],
        fx,
    ))
    .unwrap();

    assert!(
        result
            .summary
            .warnings
            .contains(&"unpaired_conversion".to_string())
    );
    assert!(
        result
            .summary
            .warnings
            .contains(&"unpriced_conversion".to_string())
    );
    assert_eq!(result.summary.total_value_mxn, Decimal::ZERO);
    assert!(result.summary.by_asset[0].unpriced);
}

#[test]
fn given_fees_on_several_ops_when_computed_then_totals_are_reported_and_pnl_is_unaffected() {
    let fx = dec("20");
    let mut first = buy(
        OWNER,
        BTC,
        dec("1"),
        dec("100"),
        Some(dec("2000")),
        "2026-01-01",
    );
    first.fee_usd = Money::new(dec("1.5"), Currency::Usd);
    let mut second = buy(
        OWNER,
        BTC,
        dec("1"),
        dec("100"),
        Some(dec("2000")),
        "2026-01-02",
    );
    second.fee_usd = Money::new(dec("2.5"), Currency::Usd);
    let ops = vec![
        priced(first, Some(dec("100")), Some(fx), None),
        priced(second, Some(dec("100")), Some(fx), None),
    ];
    let result = compute_portfolio(input(
        "2026-01-03",
        ops,
        vec![asset(BTC, "BTC", "crypto", Some("coin"))],
        vec![(BTC, dec("100"))],
        fx,
    ))
    .unwrap();

    assert_eq!(result.summary.fees_usd_total, dec("4"));
    assert_eq!(result.summary.fees_mxn_total, dec("80"));
    assert_eq!(result.summary.pnl_mxn, Decimal::ZERO);
    assert_eq!(result.summary.net_invested_mxn, dec("4000"));
}

#[test]
fn given_taxonomy_when_computed_then_fiat_and_stablecoins_are_liquid() {
    let fx = dec("1");
    let ops = vec![
        priced(
            buy(
                OWNER,
                MXN,
                dec("100"),
                dec("1"),
                Some(dec("100")),
                "2026-01-01",
            ),
            Some(dec("1")),
            Some(fx),
            None,
        ),
        priced(
            buy(
                OWNER,
                USDC,
                dec("100"),
                dec("1"),
                Some(dec("100")),
                "2026-01-01",
            ),
            Some(dec("1")),
            Some(fx),
            None,
        ),
        priced(
            buy(
                OWNER,
                BTC,
                dec("100"),
                dec("1"),
                Some(dec("100")),
                "2026-01-01",
            ),
            Some(dec("1")),
            Some(fx),
            None,
        ),
    ];
    let result = compute_portfolio(input(
        "2026-01-02",
        ops,
        vec![
            asset(MXN, "MXN", "fiat", None),
            asset(USDC, "USDC", "crypto", Some("stablecoin")),
            asset(BTC, "BTC", "crypto", Some("coin")),
        ],
        vec![(MXN, dec("1")), (USDC, dec("1")), (BTC, dec("1"))],
        fx,
    ))
    .unwrap();

    assert_eq!(result.summary.liquid_value_mxn, dec("200"));
    assert_eq!(result.summary.volatile_value_mxn, dec("100"));
    assert_eq!(result.summary.liquid_pct, dec("66.67"));
    assert_eq!(result.summary.volatile_pct, dec("33.33"));
}

#[test]
fn given_transfer_when_computed_then_asset_total_and_wac_are_unchanged_and_destination_gains() {
    let fx = dec("20");
    let from = Uuid::new_v4();
    let to = Uuid::new_v4();
    let mut buy_op = buy(
        OWNER,
        BTC,
        dec("2"),
        dec("100"),
        Some(dec("4000")),
        "2026-01-01",
    );
    buy_op.custodian_id = Some(from);
    let mut transfer = op(
        OWNER,
        BTC,
        InvestmentOpType::Transfer,
        dec("1"),
        "2026-01-02",
    );
    transfer.custodian_id = Some(from);
    transfer.custodian_to_id = Some(to);
    let ops = vec![
        priced(buy_op, Some(dec("100")), Some(fx), None),
        priced(transfer, None, Some(fx), None),
    ];
    let result = compute_portfolio(input(
        "2026-01-03",
        ops,
        vec![asset(BTC, "BTC", "crypto", Some("coin"))],
        vec![(BTC, dec("100"))],
        fx,
    ))
    .unwrap();

    assert_eq!(result.summary.by_asset[0].quantity, dec("2"));
    assert_eq!(result.summary.by_asset[0].wac_usd, Some(dec("100")));
    assert_eq!(result.by_custodian.len(), 2);
    let destination = result
        .by_custodian
        .iter()
        .find(|position| position.custodian_id == Some(to))
        .unwrap();
    assert_eq!(destination.value_mxn, dec("2000"));
}

#[test]
#[allow(clippy::type_complexity)]
fn given_workbook_fixture_when_computed_then_plan_numbers_match() {
    let fx = dec("19.66355");
    let as_of = "2026-11-30";

    let rows: Vec<(&str, Uuid, &str, &str, Option<&str>, &str, &str)> = vec![
        ("MXN", MXN, "MXN", "fiat", None, "25133.54", "25133.54152"),
        (
            "USDC",
            USDC,
            "USDC",
            "crypto",
            Some("stablecoin"),
            "49.18401735",
            "967.1323844",
        ),
        (
            "BTC",
            BTC,
            "BTC",
            "crypto",
            Some("coin"),
            "0.00643065",
            "7548.971479",
        ),
        (
            "ETH",
            ETH,
            "ETH",
            "crypto",
            Some("coin"),
            "0.12690215",
            "4145.772121",
        ),
        (
            "TRX",
            Uuid::from_u128(0x7),
            "TRX",
            "crypto",
            Some("coin"),
            "430.06132",
            "2439.819494",
        ),
        (
            "PAXG",
            Uuid::from_u128(0x9),
            "PAXG",
            "commodity",
            Some("metal"),
            "0.09476101",
            "6697.413897",
        ),
        (
            "XLM",
            Uuid::from_u128(0x8),
            "XLM",
            "crypto",
            Some("coin"),
            "1052.100143",
            "2554.577863",
        ),
        (
            "LINK",
            Uuid::from_u128(0xa),
            "LINK",
            "crypto",
            Some("coin"),
            "6.69894421",
            "1169.718217",
        ),
    ];

    let target_net_invested_mxn = dec("53983.90846");

    let btc_cost_usd = dec("0.00643065") * dec("77740.54168");
    let others_value_usd: Decimal = rows
        .iter()
        .filter(|(symbol, _, _, _, _, _, _)| *symbol != "BTC")
        .map(|(_, _, _, _, _, _, value_mxn)| dec(value_mxn) / fx)
        .fold(Decimal::ZERO, |acc, value| acc + value);
    let target_cost_usd = target_net_invested_mxn / fx;
    let scale = (target_cost_usd - btc_cost_usd) / others_value_usd;

    let mut assets = Vec::new();
    let mut prices = Vec::new();
    let mut ops = Vec::new();
    for (symbol, id, _, class, kind, quantity, value_mxn) in &rows {
        let quantity = dec(quantity);
        if quantity.is_zero() {
            continue;
        }
        let value_usd = dec(value_mxn) / fx;
        let current_price = value_usd / quantity;
        let cost_usd = if *symbol == "BTC" {
            btc_cost_usd
        } else {
            value_usd * scale
        };
        let purchase_price = cost_usd / quantity;
        let fiat_amount = cost_usd * fx;
        assets.push(asset(*id, symbol, class, *kind));
        prices.push((*id, current_price));
        ops.push(priced(
            buy(
                OWNER,
                *id,
                quantity,
                purchase_price,
                Some(fiat_amount),
                "2026-01-01",
            ),
            Some(purchase_price),
            Some(fx),
            None,
        ));
    }

    let result = compute_portfolio(input(as_of, ops, assets, prices, fx)).unwrap();

    assert_eq!(result.summary.net_invested_mxn, dec("53983.91"));
    assert_eq!(result.summary.total_value_mxn, dec("50656.95"));
    assert_eq!(result.summary.pnl_mxn, dec("-3326.96"));
    assert_eq!(result.summary.return_pct, Some(dec("-6.16")));
    assert_eq!(result.summary.liquid_value_mxn, dec("26100.67"));
    assert_eq!(result.summary.volatile_value_mxn, dec("24556.27"));
    assert_eq!(result.summary.liquid_pct, dec("51.52"));
    assert_eq!(result.summary.volatile_pct, dec("48.48"));

    let btc = result
        .summary
        .by_asset
        .iter()
        .find(|position| position.symbol == "BTC")
        .unwrap();
    assert_eq!(round_money(btc.wac_usd.unwrap()), dec("77740.54"));
    assert_eq!(btc.share_pct, dec("14.90"));

    let mxn = result
        .summary
        .by_asset
        .iter()
        .find(|position| position.symbol == "MXN")
        .unwrap();
    assert_eq!(mxn.share_pct, dec("49.62"));
}

#[test]
fn given_quantity_without_executed_price_when_computed_then_asset_is_unpriced() {
    let fx = dec("20");
    let buy_op = buy(OWNER, BTC, dec("1"), dec("100"), None, "2026-01-01");
    let mut no_price = buy_op;
    no_price.price_usd = None;
    let ops = vec![priced(no_price, None, Some(fx), None)];
    let result = compute_portfolio(input(
        "2026-01-02",
        ops,
        vec![asset(BTC, "BTC", "crypto", Some("coin"))],
        vec![(BTC, dec("100"))],
        fx,
    ))
    .unwrap();

    assert!(result.summary.by_asset[0].unpriced);
    assert_eq!(result.summary.total_value_mxn, Decimal::ZERO);
    assert_eq!(result.summary.unpriced_assets, vec![BTC]);
}
