//! 川麻单局支付：`total` 旧语义不变，新增付款人数与实际总收款。

use mahjong_variants::{payment, SichuanRules};

#[test]
fn ron_reports_single_payer_and_receives_total() {
    let rules = SichuanRules::default();
    let pay = payment(3, &rules, false);

    // 旧字段语义不变：荣和全额 8，放炮者支付。
    assert_eq!(pay.total, 8);
    assert_eq!(pay.from_discarder, 8);
    assert_eq!(pay.from_each, 0);
    // 新增字段：一名付款方，实收即全额。
    assert_eq!(pay.payer_count, 1);
    assert_eq!(pay.total_received, pay.total);
}

#[test]
fn self_draw_reports_three_payers_and_triples_total() {
    let rules = SichuanRules::default();
    let pay = payment(2, &rules, true);

    // 旧字段语义不变：自摸时 `total` 是每家应付 4。
    assert_eq!(pay.total, 4);
    assert_eq!(pay.from_each, 4);
    assert_eq!(pay.from_discarder, 0);
    // 新增字段：三家付款，实收为每家 × 3。
    assert_eq!(pay.payer_count, 3);
    assert_eq!(pay.total_received, pay.from_each * 3);
}

#[test]
fn total_received_saturates_instead_of_wrapping() {
    let rules = SichuanRules {
        base: u32::MAX,
        ..SichuanRules::default()
    };
    let pay = payment(62, &rules, true);

    assert!(pay.total > 0);
    assert_eq!(pay.total_received, u64::MAX);
}
