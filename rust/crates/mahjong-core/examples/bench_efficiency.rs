use mahjong_core::{hand_efficiency, Hand, HandContext, Variant};
use std::time::Instant;

fn main() {
    let variant = Variant::riichi();
    let hands = [
        "34568m235p68s",
        "112233p44556s127z",
        "123456789m123p1s",
        "19m19p19s1234567z",
        "11122233344455m",
    ];
    let parsed: Vec<Hand> = hands
        .iter()
        .map(|t| Hand::parse(t, &variant.catalog).unwrap())
        .collect();

    // 预热
    for hand in &parsed {
        let _ = hand_efficiency(hand, &variant, &HandContext::default()).unwrap();
    }

    // 枚举全部手牌形后单次耗时上升，迭代数下调到 200 以内保持基准可运行。
    let iterations = 200;
    let start = Instant::now();
    for _ in 0..iterations {
        for hand in &parsed {
            std::hint::black_box(hand_efficiency(hand, &variant, &HandContext::default()).unwrap());
        }
    }
    let elapsed = start.elapsed();
    let total = iterations * parsed.len();
    println!(
        "{total} 次分析，耗时 {:?}，平均 {:.1} µs/次",
        elapsed,
        elapsed.as_secs_f64() * 1e6 / total as f64
    );
}
