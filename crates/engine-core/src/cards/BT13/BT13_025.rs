//! BT13-025 GaoGamon（ガオガモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / digivolve Blue 2 from Lv.3
//! Traits: Beast · Form Champion · Attribute Data
//! [Effect] [When Digivolving] If you don't have [Thomas H. Norstein], you may play 1
//!   [Thomas H. Norstein] from your hand without paying the cost.
//! [Inherited] [All Turns] While your opponent has 8 or more cards in their hand, this Digimon gets
//!   +1000 DP.
//! [Security] (none)

use crate::card_query::catalog::bt13_025 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_025::PLAY_GATE;

/// "[Thomas H. Norstein]" — the named Tamer (off-field hand read on the printed def is fine).
fn thomas(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && query::NAME_EXACT_1.matches(&d)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let me = ctx.controller;
    // "If you don't have [Thomas H. Norstein]" — no field Tamer named Thomas (instance-aware name).
    let has_thomas = ctx.game.battle(me).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && ctx.matches_name(&inst.iid(), &query::NAME_EXACT_1))
    });
    if has_thomas {
        return Ok(Outcome::Nothing);
    }
    common::play_one_card_from_zones_gated(ctx, &[Zone::Hand], thomas, &PLAY_GATE)
}

/// [Inherited][All Turns] +1000 DP while the opponent holds 8+ cards (static board read).
fn dp_while_opp_hand_8_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    let opp_hand = pctx.game.hand_len(opp);
    opp_hand >= 8
}

pub static CARD: CardDef = CardDef {
    number: "BT13-025",
    name: "ガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If you don't have [Thomas H. Norstein], you may play 1 [Thomas H. Norstein] from your hand without paying the cost.",
            "【進化時】自分の「トーマ・H・ノルシュタイン」がいないなら、自分の手札から、「トーマ・H・ノルシュタイン」1枚をコストを支払わずに登場できる。",
            "【進化時】若場上不存在我方的「托馬・H・諾史丁」，從我方手牌中，1張「托馬・H・諾史丁」不需耗費消耗值即可登場。",
            "【进化时】若我方的场上不存在“托马・H・诺尔修坦”，则可以从我方的手牌中，不支付费用登场1张“托马・H・诺尔修坦”。",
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
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: dp_while_opp_hand_8_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static THOMAS: CardDef = CardDef {
        number: "T-THO",
        name: "トーマ・H・ノルシュタイン",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static HAND: CardDef = CardDef {
        number: "T-H",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // [When Digivolving]: no field Thomas → play one from hand for free.
    #[test]
    fn digivolving_plays_thomas_when_absent() {
        let reg = Registry::new(vec![&CARD, &THOMAS, &BASE3]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-025".into(), "T-THO".into()];
        g.players[0].battle.push(inst(1, &["T-B3"])); // a Lv.3 blue source
        g.players[0].deck = vec!["T-B3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-THO")),
            "Thomas was played from hand"
        );
    }

    // [When Digivolving]: already have a field Thomas → effect does nothing (no offer).
    #[test]
    fn digivolving_skips_when_thomas_present() {
        let reg = Registry::new(vec![&CARD, &THOMAS, &BASE3]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-025".into(), "T-THO".into()];
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].battle.push(inst(2, &["T-THO"])); // already have Thomas
        g.players[0].deck = vec!["T-B3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "have Thomas → no offer");
        // Effect was skipped: the hand Thomas was NOT played (it stays in hand). The hand still
        // holds T-THO; it isn't on the field as a fresh instance. (Hand size also reflects the
        // §8-1-3 digivolve draw-1, so we assert on the card rather than a count.)
        assert!(
            e.committed().players[0].hand.iter().any(|c| c == "T-THO"),
            "the Thomas stayed in hand (effect skipped, not played)"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-THO"))
                .count(),
            1,
            "only the pre-existing field Thomas; no new one played"
        );
    }

    #[test]
    fn inherited_dp_while_opp_hand_8() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &HAND]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT13-025", "T-CAR"]));
        g.players[1].hand = vec!["T-H".into(); 8];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000 + 1000,
            "+1000 while opp hand ≥ 8"
        );
    }
}
