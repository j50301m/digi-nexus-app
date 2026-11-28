//! BT14-073 Ogremon（オーガモン） — Digimon / Purple / Lv.4 / DP 5000 / play 5 / digivolve Purple 2 from Lv.3.
//! Traits: Demon · Form Champion · Attribute Virus
//! [Effect] [Your Turn][Once Per Turn] When one of your effects trashes a card in your hand, gain 1
//!   memory.
//! [Inherited] [Your Turn][Once Per Turn] When one of your effects trashes a card in your hand, gain
//!   1 memory.
//! [Security] (none)
//! Q&A: Q2443 — when an effect trashes THIS card from hand and then plays it from trash, the
//!   `[Your Turn]` reactor does NOT fire (the card isn't in the battle area at the trash timing).
//!   That is automatic: the reactor lives on a FIELD instance's effects, never on a card in hand.
//!
//! Both boxes are the same `When::HandTrashedByEffect` `[Your Turn][Once Per Turn]` reactor — one
//! printed top-box (`ActiveAt::Top`), one inherited (`ActiveAt::Inherited`). Whole-card ownership:
//! both are authored here. Each carries its own §15-14-1 OPT key, so a top + inherited copy on one
//! board can each gain once.

use crate::cards::prelude::*;

/// "[Your Turn] when one of YOUR effects trashes a card in your hand" → +1 memory.
fn hand_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-073",
    name: "オーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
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
    traits: &[crate::TypeTrait::DEMON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your effects trashes a card in your hand, gain 1 memory.",
                "【自分のターン】［ターンに1回］自分の効果で自分の手札が破棄されたとき、メモリー+1。",
                "【我方回合】［每回合1次］因我方效果廢除我方手牌時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方手牌因我方的效果被丢弃时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your effects trashes a card in your hand, gain 1 memory.",
                "【自分のターン】［ターンに1回］自分の効果で自分の手札が破棄されたとき、メモリー+1。",
                "【我方回合】［每回合1次］因我方效果廢除我方手牌時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方手牌因我方的效果被丢弃时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| hand_trashed_gain_memory(ctx),
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| hand_trashed_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Main] Digimon that trashes 1 chosen hand card by effect (→ HandTrashedByEffect).
    static TRASHER: CardDef = CardDef {
        number: "T-TRA",
        name: "Trashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let ix = ctx.pick_cards(ctx.controller, CardZone::Hand, 1, 1)?;
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: ix,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed top-box: Ogremon on the field gains 1 memory when an effect trashes a hand card.
    #[test]
    fn printed_box_hand_trash_gains_one_memory() {
        let reg = Registry::new(vec![&CARD, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-073"])); // Ogremon on the field
        g.players[0].battle.push(inst(2, &["T-TRA"]));
        g.players[0].hand = vec!["T-TRA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "effect-driven hand trash → +1 memory (printed OPT)"
        );
    }

    static HOST: CardDef = CardDef {
        number: "T-HOST73",
        name: "Hostmon73",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // Inherited box: Ogremon BURIED under a host still gains 1 memory when an effect trashes a hand card.
    #[test]
    fn inherited_box_hand_trash_gains_one_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 10;
        // Ogremon buried under a top Digimon — the inherited reactor is live.
        g.players[0].battle.push(inst(1, &["BT14-073", "T-HOST73"]));
        g.players[0].battle.push(inst(2, &["T-TRA"]));
        g.players[0].hand = vec!["T-TRA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "effect-driven hand trash → +1 memory (inherited OPT)"
        );
    }
}
