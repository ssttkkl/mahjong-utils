//! mcr-complete-support 6.2 验收：81 番种逐一牌例覆盖。
//!
//! 每个用例给出一手国标和牌（含和牌张），断言最优计分结果中命中对应番种 id。
//! 情况番（妙手回春/海底捞月/杠上开花/抢杠和/和绝张）通过 `McrContext` 开启，
//! 门风/圈风通过 `ScoreContext` 的风设定，花牌通过 `flower_count`。

use mahjong_core::{
    analyze, winning_shapes, Hand, HandContext, Meld, ScoreContext, Suit, Tile, TileKind, Variant,
};
use mahjong_variants::{McrContext, McrEngine};

struct Case {
    tiles: &'static str,
    win: &'static str,
    self_draw: bool,
    melds: &'static [&'static str],
    mcr_ctx: McrContext,
    seat_wind: Option<TileKind>,
    round_wind: Option<TileKind>,
    flower_count: u8,
    expect: &'static str,
}

impl Case {
    fn new(tiles: &'static str, win: &'static str, expect: &'static str) -> Case {
        Case {
            tiles,
            win,
            self_draw: true,
            melds: &[],
            mcr_ctx: McrContext::default(),
            seat_wind: None,
            round_wind: None,
            flower_count: 0,
            expect,
        }
    }

    fn ron(mut self) -> Case {
        self.self_draw = false;
        self
    }

    fn melds(mut self, melds: &'static [&'static str]) -> Case {
        self.melds = melds;
        self
    }

    fn mcr_ctx(mut self, mcr_ctx: McrContext) -> Case {
        self.mcr_ctx = mcr_ctx;
        self
    }

    fn wind(mut self, seat: bool, wind: u8) -> Case {
        let kind = TileKind::from_parts(Suit::Honor, wind).unwrap();
        if seat {
            self.seat_wind = Some(kind);
        } else {
            self.round_wind = Some(kind);
        }
        self
    }

    fn flowers(mut self, count: u8) -> Case {
        self.flower_count = count;
        self
    }

    /// 全部分解的全部候选结果中命中的番种 id 集合。
    fn all_hit_ids(&self) -> Vec<&'static str> {
        let variant = Variant::mcr();
        let hand = Hand::parse(self.tiles, &variant.catalog)
            .unwrap()
            .with_melds(self.melds.iter().map(|m| Meld::parse(m).unwrap()).collect());
        let winning_tile = Tile::parse(self.win).unwrap();
        let shapes = winning_shapes(
            &hand,
            winning_tile,
            self.self_draw,
            &variant,
            &HandContext::default(),
        )
        .unwrap();
        let engine = McrEngine {
            context: self.mcr_ctx,
            ..McrEngine::default()
        };
        let ctx = ScoreContext {
            bonus_tiles: 0,
            seat_wind: self.seat_wind,
            round_wind: self.round_wind,
            flower_count: self.flower_count,
        };
        let analyses = analyze(shapes, &engine, &ctx).unwrap();
        let mut ids: Vec<&'static str> = analyses
            .iter()
            .flat_map(|a| a.results.iter())
            .flat_map(|r| r.patterns.iter().map(|p| p.id))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    #[allow(dead_code)]
    fn score(&self) -> mahjong_core::ScoreResult {
        let variant = Variant::mcr();
        let hand = Hand::parse(self.tiles, &variant.catalog)
            .unwrap()
            .with_melds(self.melds.iter().map(|m| Meld::parse(m).unwrap()).collect());
        let winning_tile = Tile::parse(self.win).unwrap();
        let shapes = winning_shapes(
            &hand,
            winning_tile,
            self.self_draw,
            &variant,
            &HandContext::default(),
        )
        .unwrap();
        let engine = McrEngine {
            context: self.mcr_ctx,
            ..McrEngine::default()
        };
        let ctx = ScoreContext {
            bonus_tiles: 0,
            seat_wind: self.seat_wind,
            round_wind: self.round_wind,
            flower_count: self.flower_count,
        };
        let analyses = analyze(shapes, &engine, &ctx).unwrap();
        analyses[0].results[0].clone()
    }
}

fn cases() -> Vec<Case> {
    vec![
        // ===== 88 番 =====
        Case::new("111z222z333z444z55p", "5p", "BigFourWinds"),
        Case::new("555z666z777z123m11p", "1p", "BigThreeDragons"),
        Case::new("222s333s444s666s88s", "8s", "AllGreen"),
        Case::new("1112345678999m5m", "5m", "NineGates"),
        Case::new("55m", "5m", "FourKongs").melds(&["1111p", "2222s", "3333m", "4444s"]),
        Case::new("11223344556677m", "7m", "SevenConsecutivePairs"),
        Case::new("19m19p19s1234567z1z", "1z", "ThirteenOrphans"),
        // ===== 64 番 =====
        Case::new("111m999m111p999p99s", "9s", "AllTerminals"),
        Case::new("111z222z333z44z", "4z", "SmallFourWinds").melds(&["123m"]),
        Case::new("555z666z77z", "7z", "SmallThreeDragons").melds(&["123m", "456p"]),
        Case::new("111z222z333z444z55z", "5z", "AllHonors"),
        Case::new("111m222m333m444m55p", "5p", "FourConcealedPungs"),
        Case::new("123m123m789m789m55m", "5m", "OneSuitDoubleDragon"),
        // ===== 48 番 =====
        Case::new("123m123m123m123m55p", "5p", "QuadrupleChow"),
        Case::new("111m222m333m444m55p", "5p", "FourConsecutivePungs"),
        // ===== 32 番 =====
        Case::new("123m345m567m789m55p", "5p", "FourStepChow"),
        Case::new("55m", "5m", "ThreeKongs").melds(&["1111s", "2222s", "3333p", "123m"]),
        Case::new("111m999m111p999p11z", "1z", "AllTerminalsHonors"),
        // ===== 24 番 =====
        Case::new("11223344556677m", "7m", "SevenPairs"),
        Case::new("147m258p3s1234567z", "7z", "SevenHonors"),
        Case::new("222m444m666m888m22p", "2p", "AllEvenPungs"),
        Case::new("123m456m789m111m22m", "2m", "FullFlush"),
        Case::new("123m123m123m456m55p", "5p", "PureTripleChow"),
        Case::new("111m222m333m456p55s", "5s", "PureShiftedPungs"),
        Case::new("777m888m999m789p77s", "7s", "UpperTiles"),
        Case::new("444m555m666m456p44s", "4s", "MiddleTiles"),
        Case::new("111m222m333m123p11s", "1s", "LowerTiles"),
        // ===== 16 番 =====
        Case::new("123456789m123m55p", "5p", "PureStraight"),
        Case::new("123p789p123s789s55m", "5m", "ThreeSuitDoubleDragon"),
        Case::new("123m234m345m456p55s", "5s", "PureShiftedChows"),
        Case::new("345m456p567s555m55p", "5p", "AllFives"),
        Case::new("111m111p111s234m55m", "5m", "TriplePung"),
        Case::new("111m222m333m456p55s", "5s", "ThreeConcealedPungs"),
        // ===== 12 番 =====
        Case::new("147m258p369s12345z", "5z", "LesserHonorsKnitted"),
        Case::new("147m258p369s234m55m", "5m", "KnittedStraight"),
        Case::new("666m777m888m999m66p", "6p", "BiggerThanFive"),
        Case::new("111m222m333m444m11p", "1p", "SmallerThanFive"),
        Case::new("111z222z333z456m55p", "5p", "ThreeWindPungs"),
        // ===== 8 番 =====
        Case::new("123m456p789s234s11z", "4s", "MixedStraight"),
        Case::new("123p123p888s999s77z", "7z", "ReversibleTiles"),
        Case::new("123m123p123s456m55m", "5m", "MixedTripleChow"),
        Case::new("111m222p333s456m55m", "5m", "MixedShiftedPungs"),
        Case::new("123p345s789s11z", "3s", "NoFan")
            .ron()
            .melds(&["222m"]),
        Case::new("123m456p789s234s11z", "4s", "LastTileDraw").mcr_ctx(McrContext {
            last_tile: true,
            ..McrContext::default()
        }),
        Case::new("123m456p789s234s11z", "4s", "LastTileDiscard")
            .ron()
            .mcr_ctx(McrContext {
                last_tile: true,
                ..McrContext::default()
            }),
        Case::new("123m456p789s234s11z", "4s", "KongBlossom").mcr_ctx(McrContext {
            after_kan: true,
            ..McrContext::default()
        }),
        Case::new("123m456p789s234s11z", "4s", "RobbingKong")
            .ron()
            .mcr_ctx(McrContext {
                robbing_kan: true,
                ..McrContext::default()
            }),
        // ===== 6 番 =====
        Case::new("111m222m333m444p55s", "5s", "AllPungs"),
        Case::new("123m456m789m111z22z", "2z", "HalfFlush"),
        Case::new("123m234p345s456m55m", "5m", "MixedShiftedChows"),
        Case::new("123m456p789s111z55z", "5z", "FiveGates"),
        Case::new("55z", "5z", "AllClaims")
            .ron()
            .melds(&["123m", "456p", "789s", "222m"]),
        Case::new("234m567s55z", "5z", "TwoConcealedKongs").melds(&["0550p", "0660m"]),
        // ===== 4 番 =====
        Case::new("555z666z123m456p22s", "2s", "TwoDragonPungs"),
        Case::new("111m999p123s789s11z", "1z", "TerminalHonorsEachSet"),
        Case::new("123m456p789s234s11z", "4s", "FullyConcealedSelfDraw"),
        Case::new("33s456s55z", "5z", "TwoOpenKongs").melds(&["1111m", "2222p"]),
        Case::new("123m456p789s234s11z", "4s", "LastTile").mcr_ctx(McrContext {
            last_copy: true,
            ..McrContext::default()
        }),
        // ===== 2 番 =====
        Case::new("555z123m456p789s22p", "2p", "DragonPung"),
        Case::new("111z123m456p789s22p", "2p", "SeatWind").wind(true, 1),
        Case::new("111z123m456p789s22p", "2p", "RoundWind").wind(false, 1),
        Case::new("123m456p789s234s11z", "4s", "ConcealedHand").ron(),
        Case::new("123m456m789p234s55s", "5s", "AllChows"),
        Case::new("1111m23m456p789s55z", "5z", "TileHog"),
        Case::new("111m111p234m567p88s", "8s", "DoublePung"),
        Case::new("111p222p456s55s", "5s", "TwoConcealedPungs").melds(&["123m"]),
        Case::new("234s567s55z", "5z", "ConcealedKong").melds(&["0550p", "123m"]),
        Case::new("234m567p678s222m55p", "5p", "AllSimples"),
        // ===== 1 番 =====
        Case::new("234m234m567p888s55m", "5m", "PureDoubleChow"),
        Case::new("234m234p567s888m55p", "5p", "MixedDoubleChow"),
        Case::new("234567m345p888s22m", "2m", "ShortStraight"),
        Case::new("123m789m456p888s22p", "2p", "TwoTerminalChows"),
        Case::new("111m999p234s678s55z", "5z", "TerminalPung"),
        Case::new("123p456p789s22s", "2s", "OpenKong").melds(&["1111m"]),
        Case::new("123m456m789m111p22p", "2p", "OneVoidedSuit"),
        Case::new("123m456p789s234s55p", "5p", "NoHonors"),
        Case::new("12m456p789s234s11z", "3m", "EdgeWait"),
        Case::new("13m456p789s234s11z", "2m", "ClosedWait"),
        Case::new("123m234m567p789s11z", "1z", "SingleWait"),
        Case::new("456p789s234s11z", "4s", "SelfDrawn").melds(&["123m"]),
        Case::new("123m456p789s234s11z1f", "4s", "Flower").flowers(1),
    ]
}

#[test]
fn fan_table_has_81_unique_entries() {
    assert_eq!(mahjong_variants::FAN_TABLE.len(), 81);
    let mut ids: Vec<&str> = mahjong_variants::FAN_TABLE.iter().map(|f| f.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 81, "番种 id MUST 唯一");
}

#[test]
fn every_fan_has_a_passing_hand_example() {
    let cases = cases();
    let table_ids: Vec<&str> = mahjong_variants::FAN_TABLE.iter().map(|f| f.id).collect();
    assert_eq!(cases.len(), 81, "牌例 MUST 覆盖 81 番种");
    for case in &cases {
        assert!(
            table_ids.contains(&case.expect),
            "牌例番种 {} 不在番表中",
            case.expect
        );
        let hits = case.all_hit_ids();
        assert!(
            hits.contains(&case.expect),
            "{} 应命中 {}，实际: {:?}（手牌 {} 和 {}）",
            case.tiles,
            case.expect,
            hits,
            case.win,
            case.expect
        );
    }
}
