//! EX7-055 Punkmon（パンクモン） — Purple/Red Digimon, Lv.4, DP 6000, play cost 6, Champion, Virus,
//!   [Dark Dragon]/[LIBERATOR].
//! Digivolve: Purple/Red Lv.3: Cost 3 (§4-24 dual-colour = TWO single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[Evil] trait: Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Yuuki] from your hand without
//!     paying the cost.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::ex7_055 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_055::PLAY_YUUKI_GATE;

/// "1 [Yuuki]" — a bare-bracket name reference (alias-aware).
fn is_yuuki(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: if you have 1 or fewer Tamers, you may play 1 [Yuuki] from hand for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let tamer_count = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_yuuki, &PLAY_YUUKI_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-055",
    name: "パンクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Evil] trait: Cost 2 (colour-agnostic).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["小悪魔型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON, crate::TypeTrait::LIBERATOR],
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
            "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Yuuki] from your hand without paying the cost.",
            "【進化時】自分のテイマーが1体以下なら、自分の手札から、「ユウキ」1枚をコストを支払わずに登場できる。",
            "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「優希」不需耗費消耗值即可登場。",
            "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“优希”。",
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
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The [Yuuki] Tamer this plays from hand.
    static YUUKI: CardDef = CardDef {
        number: "EX7-065",
        name: "ユウキ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Tamer for the "1 or fewer Tamers" gate count (trait-agnostic).
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.3 [Evil] source (satisfies the special digivolve line).
    static EVIL3: CardDef = CardDef {
        number: "T-EV3",
        name: "Evilmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::EVIL],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // REVERT-PROOF: with ≤1 Tamer, the gate offers a free [Yuuki] play from hand.
    #[test]
    fn plays_yuuki_with_few_tamers() {
        let reg = Registry::new(vec![&CARD, &YUUKI, &TAMER, &EVIL3]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-EV3"])); // the [Evil] Lv.3 special line (cost 2)
        g.players[0].hand = vec!["EX7-055".into(), "EX7-065".into()];
        g.players[0].deck = vec!["T-EV3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["EX7-065".to_string()]),
            "[Yuuki] entered the field"
        );
        assert_eq!(
            c.memory,
            8 - 2,
            "only the [Evil] special line's cost 2 was paid"
        );
    }

    // Two Tamers → the gate is closed, no play and no prompt.
    #[test]
    fn blocked_by_two_tamers() {
        let reg = Registry::new(vec![&CARD, &YUUKI, &TAMER, &EVIL3]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-EV3"]));
        g.players[0].battle.push(inst(2, &["T-TM"]));
        g.players[0].battle.push(inst(3, &["T-TM"]));
        g.players[0].hand = vec!["EX7-055".into(), "EX7-065".into()];
        g.players[0].deck = vec!["T-EV3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(
            e.committed().players[0].hand,
            vec!["EX7-065".to_string(), "T-EV3".to_string()],
            "Yuuki stayed in hand (plus the §8-1-3 draw)"
        );
    }

    // Inherited [Your Turn] +2000 DP (and OFF on the opponent's turn).
    #[test]
    fn inherited_your_turn_dp() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-055", "T-HOST"]));
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000 + 2000,
            "[Your Turn] +2000"
        );
        g.turn = 1;
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "no boost on the opponent's turn"
        );
    }
}
