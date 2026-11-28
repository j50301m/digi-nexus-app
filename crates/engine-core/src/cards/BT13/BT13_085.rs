//! BT13-085 Crowmon（ヤタガラモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / Mysterious Bird
//! Digivolve: Purple Lv.4 cost 3
//! [Effect]
//!   [When Attacking] If you have a Tamer, this Digimon may digivolve into [Ravemon] in your trash
//!     for the digivolution cost.
//! [Inherited]
//!   [On Deletion] If deleted outside of a battle, you may play 1 level 4 or lower purple Digimon
//!     card from your trash without paying the cost.
//! [Security] (none)
//!
//! References: Q2331.

use crate::card_query::catalog::bt13_085 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_085::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt13_085::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt13_085::RECUR_GATE;

fn purple_le4_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Purple)
        && d.printed_level().matches(|l| l <= 4)
}

// [When Attacking]: if you have a Tamer, digivolve into [Ravemon] in trash for the digivolution cost.
fn when_attacking_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "If you have a Tamer" — any battle-area Tamer of the controller.
    let has_tamer = ctx
        .game
        .battle(p)
        .any(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()));
    if !has_tamer {
        return Ok(Outcome::Nothing);
    }
    // The trash slots this Digimon may reach — the engine's own enumeration, narrowed to the
    // [Ravemon] name this effect prints.
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt13_085::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&trash_index) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: me,
            trash_index,
            payment: Payment::PrintedCost { discount: 0 },
            requirements: crate::effect_evolution::catalog::bt13_085::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

// [Inherited][On Deletion]: if deleted OUTSIDE OF A BATTLE (cause != battle), play 1 Lv≤4 purple
// from trash free (Q2331: an effect deletion during a battle still counts as "outside of a battle").
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    let Some(Deletion { owner, cause, .. }) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    if *owner != ctx.controller || *cause == Cause::Battle {
        return Ok(Outcome::Nothing); // "this card" + "outside of a battle"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_le4_digimon, &RECUR_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT13-085",
    name: "ヤタガラモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::MYSTERIOUS_BIRD],
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have a Tamer, this Digimon may digivolve into [Ravemon] in your trash for the digivolution cost.",
                "【アタック時】自分のテイマーがいるなら、このデジモンを自分のトラッシュの「レイヴモン」に進化コストを支払って進化できる。",
                "【攻擊時】若場上存在我方馴獸師，此數碼寶貝可以耗費進化消耗值進化成我方廢卡區中的「鴉神獸」。",
                "【攻击时】若我方的场上存在驯兽师，则可以支付进化费用，将此数码宝贝进化成我方废弃区中的“渡鸦兽”。",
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
                "[On Deletion] If deleted outside of a battle, you may play 1 level 4 or lower purple Digimon card from your trash without paying the cost.",
                "【消滅時】バトル以外で消滅していたなら、自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】若因對戰之外的原因消滅時，從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】若被战斗以外的方式消灭，则可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_digivolve(ctx),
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

    static RAVEMON: CardDef = CardDef {
        number: "T-RAVE",
        name: "レイヴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE3: CardDef = CardDef {
        number: "T-PUR3",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // [When Attacking] with a Tamer: Crowmon (Lv.5) digivolves into [Ravemon] in trash for cost 4.
    #[test]
    fn when_attacking_digivolves_into_ravemon_from_trash() {
        let reg = Registry::new(vec![&CARD, &RAVEMON, &TAMER, &PURPLE3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-085"])); // a Lv.5 Crowmon attacker
        g.players[0].battle.push(inst(2, &["T-TAM"])); // a Tamer
        g.players[0].trash = vec!["T-RAVE".into()];
        g.players[0].deck = vec!["T-PUR3".into(); 3]; // §8-1-3 draw
        g.players[1].security = vec!["T-PUR3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-RAVE"),
            "Crowmon digivolved into Ravemon"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            6,
            "paid the digivolve cost 4 (10 → 6)"
        );
    }

    // Without a Tamer: no digivolve offered.
    #[test]
    fn no_tamer_no_digivolve() {
        let reg = Registry::new(vec![&CARD, &RAVEMON, &PURPLE3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-085"]));
        g.players[0].trash = vec!["T-RAVE".into()];
        g.players[1].security = vec!["T-PUR3".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // no Tamer → no decision from this card (the attack just resolves into security).
        assert_ne!(r, StepResult::AwaitDecision);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT13-085"),
            "did not digivolve without a Tamer"
        );
    }

    /// A [Ravemon] printing whose only line wants a BLUE Lv.5 — this purple Crowmon never meets it.
    static RAVEMON_BLUE: CardDef = CardDef {
        number: "T-RAVEB",
        name: "レイヴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // §8-1-2-1: "for the digivolution cost" needs a line that accepts the source. With only the
    // blue printing in the trash there is nothing to ask about — no gate.
    #[test]
    fn no_ravemon_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &RAVEMON_BLUE, &TAMER, &PURPLE3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-085"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].trash = vec!["T-RAVEB".into()];
        g.players[0].deck = vec!["T-PUR3".into(); 3];
        g.players[1].security = vec!["T-PUR3".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DIGIVOLVE_GATE) {
                saw_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(!saw_gate, "no [Ravemon] it can reach → no gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT13-085"),
            "the blue line refuses the purple Crowmon"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-RAVEB"));
        assert_eq!(crate::memory_from(c, 0), 10, "nothing was paid");
    }

    // With BOTH printings in the trash only the one whose line accepts this Crowmon is offered.
    #[test]
    fn the_target_pick_offers_only_the_ravemon_the_line_accepts() {
        let reg = Registry::new(vec![&CARD, &RAVEMON, &RAVEMON_BLUE, &TAMER, &PURPLE3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-085"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].trash = vec!["T-RAVEB".into(), "T-RAVE".into()];
        g.players[0].deck = vec!["T-PUR3".into(); 3];
        g.players[1].security = vec!["T-PUR3".into()];
        let mut e = Engine::new(g, &reg);
        let mut offered: Option<Vec<CardId>> = None;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_target_pick = d.prompt.label.as_ref() == Some(&DIGIVOLVE_PICK);
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    if is_target_pick {
                        offered = Some(options);
                    }
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            offered,
            Some(vec!["T-RAVE".to_string()]),
            "the blue printing is not a legal destination"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-RAVE"),
        );
    }

    // Inherited [On Deletion] outside a battle (effect delete): play a Lv≤4 purple from trash.
    #[test]
    fn inherited_recurs_on_effect_deletion() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURPLE3, &DEL]);
        let mut g = base();
        // a field Digimon with Crowmon buried (the inherited carrier), deleted by an effect.
        g.players[0].battle.push(inst(1, &["BT13-085", "T-PUR3"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].trash = vec!["T-PUR3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-PUR3")),
            "a Lv≤4 purple recurred from trash"
        );
    }
}
