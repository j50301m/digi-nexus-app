//! EX4-055 Peckmon（ペックモン） — Purple Digimon, Lv.4, DP 5000, play cost 5, Champion, [Avian], Vaccine.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: [When Digivolving] If you don't have [Keenan Crier] in play, you may play 1 [Keenan Crier]
//!         from your hand without paying the cost.
//! Inherited: [On Deletion] If deleted outside of a battle, your opponent trashes 1 card in their hand.
//! Security: (none)
//! Q&A: Q3497 — for the inherited box, the OPPONENT chooses which card to trash.
//!
//! - effect[0] `[When Digivolving]`: gated on "you don't have [Keenan Crier] in play" — then the
//!   optional "you may play 1 [Keenan Crier] from hand for free" (`common::play_one_card_from_zones_gated`
//!   labeled gate → pick; skipped if none in hand; plays `free`).
//! - effect[1] inherited `[On Deletion]` (shared with EX4-053): if deleted OUTSIDE a battle, the
//!   opponent trashes 1 of their own hand cards of their choice (BT4-088 idiom).

use crate::card_query::catalog::ex4_055 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_055::OPP_TRASH_PICK;
use crate::decision::prompt::catalog::ex4_055::PLAY_GATE;

fn keenan_crier(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    // "If you don't have [Keenan Crier] in play" — no field card of that name.
    if controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| keenan_crier(d)) {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], |card| (keenan_crier)(&card), &PLAY_GATE)
}

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    let Some(Deletion { owner, cause, .. }) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    if *owner != ctx.controller || *cause == Cause::Battle {
        return Ok(Outcome::Nothing); // "this card" + "outside of a battle"
    }
    let opp = 1 - ctx.controller;
    let indices = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 1, 1, &OPP_TRASH_PICK)?;
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
        player: opp,
        indices,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-055",
    name: "ペックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AVIAN],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] If you don't have [Keenan Crier] in play, you may play 1 [Keenan Crier] from your hand without paying the cost.",
                "【進化時】自分の「イクト」がいないなら、自分の手札から、「イクト」1枚をコストを支払わずに登場できる。",
                "【進化時】若場上不存在我方的「郁人」，從我方手牌中，1張「郁人」不需耗費消耗值即可登場。",
                "【进化时】若我方的场上不存在“郁人”，则可以从我方的手牌中，不支付费用登场1张“郁人”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If deleted outside of a battle, your opponent trashes 1 card in their hand.",
                "【消滅時】このデジモンがバトル以外で消滅していたなら、相手は相手の手札を1枚破棄する。",
                "【消滅時】若此數碼寶貝因對戰之外的原因消滅時，對方廢除對方手牌1張。",
                "【消灭时】若此数码宝贝被战斗以外的方式消灭，则对方丢弃其1张手牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PECK3: CardDef = CardDef {
        number: "T-PECK3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KEENAN: CardDef = CardDef {
        number: "T-KEEN",
        name: "イクト",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with no [Keenan Crier] in play: opt in, play a [Keenan Crier] from hand free.
    // A Tamer whose [Main] deletes instance 1 — an EFFECT deletion (outside of a battle).
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Inherited [On Deletion] (effect index 1): a non-battle deletion makes the OPPONENT trash 1
    // card from their hand — and they pick it (Q3497).
    #[test]
    fn inherited_non_battle_deletion_makes_opponent_trash() {
        let reg = Registry::new(vec![&CARD, &PECK3, &KEENAN, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-055", "T-PECK3"])); // the carrier wearing the box
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[1].hand = vec!["T-PECK3".into(), "T-KEEN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Indices(vec![1])], // the OPPONENT chooses (Q3497)
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted outside of a battle"
        );
        assert_eq!(
            c.players[1].hand,
            vec!["T-PECK3".to_string()],
            "the opponent trashed the card they chose"
        );
        assert_eq!(c.players[1].trash, vec!["T-KEEN".to_string()]);
    }

    #[test]
    fn digivolving_plays_keenan_crier_free() {
        let reg = Registry::new(vec![&CARD, &PECK3, &KEENAN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PECK3"]));
        g.players[0].hand = vec!["EX4-055".into(), "T-KEEN".into()];
        g.players[0].deck = vec!["T-PECK3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-KEEN")),
            "Keenan Crier played as a Tamer for free"
        );
    }

    // Already have [Keenan Crier] in play → the box does nothing (no play offered).
    #[test]
    fn does_nothing_when_keenan_already_in_play() {
        let reg = Registry::new(vec![&CARD, &PECK3, &KEENAN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PECK3"]));
        g.players[0].battle.push(inst(2, &["T-KEEN"])); // Keenan already in play
        g.players[0].hand = vec!["EX4-055".into(), "T-KEEN".into()];
        g.players[0].deck = vec!["T-PECK3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle,
            "no decision — the box is gated off when Keenan Crier is already in play"
        );
        // The hand Keenan Crier stays in hand.
        assert!(e.committed().players[0].hand.iter().any(|x| x == "T-KEEN"));
    }
}
