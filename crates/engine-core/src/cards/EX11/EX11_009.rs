//! EX11-009 Tyrannomon（ティラノモン） — Digimon / Red·Green / Lv.4 / DP 6000 / play cost 5 / Champion / Data /
//!   [Dinosaur]/[LIBERATOR].
//! Digivolve: Red/Green Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Reptile] trait: Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Ryutaro Williams] from your
//!     hand without paying the cost.
//! [Inherited Effect]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//! (no official Q&A for this card)

use crate::card_query::catalog::ex11_009 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_009::PLAY_RYUTARO_GATE;

/// "[Ryutaro Williams]" — the [When Digivolving] play target (name-exact, §2-3-1-2).
fn is_ryutaro(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: if ≤1 Tamers, you may play 1 [Ryutaro Williams] from your hand for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "If you have 1 or fewer Tamers" — your battle-area Tamer instances.
    let tamer_count = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_ryutaro, &PLAY_RYUTARO_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX11-009",
    name: "ティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Red/Green Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Reptile] trait: Cost 2 (no colour gate).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["爬虫類型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Ryutaro Williams] from your hand without paying the cost.",
            "【進化時】自分のテイマーが1体以下なら、自分の手札から、「リュウタロー・ウィリアムズ」1枚をコストを支払わずに登場できる。",
            "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「龍太郎・威廉士」不需耗費消耗值即可登場。",
            "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“龙太郎·威廉姆斯”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        // Inherited [All Turns]: the top wearing a buried Tyrannomon gets +1000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    static RYUTARO: CardDef = CardDef {
        number: "T-RYU",
        name: "リュウタロー・ウィリアムズ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "SomeTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.attribute.as_trait(), ["データ種"]);
        // §4-24 two OR lines + the [Reptile]-trait SDC.
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.traits == ["爬虫類型"] && d.cost == 2)
        );
    }

    // [When Digivolving] with 0 Tamers + a [Ryutaro Williams] in hand → offers the free play.
    /// Digivolve p0's [Reptile] Lv.3 (iid 1) into Tyrannomon with `tamers` friendly Tamers out;
    /// `script` answers the `[When Digivolving]` clause. Returns the committed board.
    fn digivolve_with_tamers(tamers: usize, script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &SRC3, &RYUTARO, &OTHER_TAMER, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        for t in 0..tamers {
            g.players[0]
                .battle
                .push(inst(20 + t as crate::Iid, &["T-TAM"]));
        }
        g.players[0].hand = vec!["EX11-009".into(), "T-RYU".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            script,
        );
        e.committed().clone()
    }

    // [When Digivolving] with no Tamers out: [Ryutaro Williams] is played from hand for free.
    #[test]
    fn plays_ryutaro_when_no_tamers() {
        // The source is both Red and [Reptile], so the engine first asks WHICH cost line to use
        // (labels "2" / "3"); take the cost-2 [Reptile] line.
        let c = digivolve_with_tamers(
            0,
            &[
                Answer::Number(0),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            ],
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RYU")),
            "Ryutaro Williams entered play"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-RYU"));
        assert_eq!(
            c.memory,
            8 - 2,
            "only the [Reptile] SDC cost 2 — the Tamer was free"
        );
    }

    // With 2 Tamers already in play the clause is off: nothing is asked and the Tamer stays put.
    #[test]
    fn skipped_when_two_tamers() {
        let c = digivolve_with_tamers(2, &[Answer::Number(0)]);
        assert!(c.players[0].hand.iter().any(|x| x == "T-RYU"));
    }

    // Inherited [All Turns]: +1000 DP to the top wearing a buried Tyrannomon.
    #[test]
    fn inherited_plus_1000_dp() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-009", "T-TOP6"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "inherited +1000 DP"
        );
    }
}
