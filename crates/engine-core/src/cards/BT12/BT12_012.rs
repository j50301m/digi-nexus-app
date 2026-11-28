//! BT12-012 Agunimon（アグニモン） — Red Digimon, Lv.4, DP 5000, play cost 6, Hybrid, [Wizard], Variable.
//! Digivolve: Red Lv.3: Cost 2.
//! [Effect] [Special Digivolution Condition] [Digivolve] 1 from [BurningGreymon]
//!          You may digivolve this card from your hand onto one of your [Takuya Kanbara]s as if that
//!            card is a level 3 red Digimon.
//!          [On Deletion] You may play 1 [Flamemon] from your hand suspended without paying the cost.
//! [Inherited] [On Deletion] You may play 1 [Takuya Kanbara] from your hand without paying the cost.
//! [Security] (none)
//!
//! - digivolve: printed Red Lv.3 cost 2 PLUS the special line `[Digivolve] 1 from [BurningGreymon]`
//!   (`name_exact`, alias-aware) — the special-digivolution between Agunimon ⇄ BurningGreymon.
//! - E2 name-keyed spirit (Q4651/Q6536): `digivolve_onto_tamer: Some(SpiritEvolution { name:
//!   Some("神原拓也"), level: 3 })` — onto your [Takuya Kanbara] (name-gated, NOT colour), as a
//!   Lv.3 red Digimon for the printed Lv.3 line cost. Q6538: it can't attack the turn it's played onto.
//! - `[On Deletion]`: play 1 [Flamemon] from hand SUSPENDED, free (gated yes/no, then a pick).
//! - inherited `[On Deletion]`: play 1 [Takuya Kanbara] from hand, free (gated yes/no, then a pick).

use crate::card_query::catalog::bt12_012 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_012::PLAY_FLAMEMON_GATE;
use crate::decision::prompt::catalog::bt12_012::PLAY_FLAMEMON_PICK;
use crate::decision::prompt::catalog::bt12_012::PLAY_TAKUYA_GATE;

fn is_flamemon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}
fn is_takuya(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_TAKUYA_KANBARA.matches(&d)
}

/// `[On Deletion]`: play 1 [Flamemon] from hand SUSPENDED, free.
fn on_deletion_play_flamemon(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_flamemon))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_FLAMEMON_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        let Some(&choice) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_FLAMEMON_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(choice) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: true,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[On Deletion]`: play 1 [Takuya Kanbara] from hand, free.
fn inherited_on_deletion_play_takuya(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_takuya, &PLAY_TAKUYA_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT12-012",
    name: "アグニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    // §2 "Variable" (Frontier Hybrid) has no engine Attribute enum → Unknown, like every spirit card.
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Digivolve] 1 from [BurningGreymon] (name-exact, alias-aware).
        DigivolveReq {
            cost: 1,
            name_exact: Some("ヴリトラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        names: &["神原拓也"],

        cost: SpiritCost::PrintedLine,

        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[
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
                "[On Deletion] You may play 1 [Takuya Kanbara] from your hand without paying the cost.",
                "【消滅時】自分の手札から、「神原拓也」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張「神原拓也」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张“神原拓也”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Flamemon] from your hand suspended without paying the cost.",
                "【消滅時】自分の手札から、「フレイモン」1枚をコストを支払わずにレスト状態で登場できる。",
                "【消滅時】從我方手牌中，1張「野火獸」不需耗費消耗值即可以休息狀態登場。",
                "【消灭时】可以从我方的手牌中，不支付费用以休息状态登场1张“野火兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_flamemon(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion_play_takuya(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAKUYA: CardDef = CardDef {
        number: "T-TK",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FLAMEMON: CardDef = CardDef {
        number: "T-FL",
        name: "フレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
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

    // E2 name-keyed spirit: Agunimon digivolves from hand onto a [Takuya Kanbara] (Lv.3 line cost 2).
    #[test]
    fn spirit_evolves_onto_takuya() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TK"])); // a [Takuya Kanbara] Tamer
        g.players[0].hand = vec!["BT12-012".into()];
        g.players[0].deck = vec!["T-R3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let stacked = e.committed().players[0].battle.iter().find(|i| i.iid == 1);
        assert_eq!(
            stacked.and_then(|i| i.stack_top()).map(String::as_str),
            Some("BT12-012"),
            "Agunimon spirit-evolved onto the Takuya Tamer"
        );
    }

    // [On Deletion]: play [Flamemon] from hand SUSPENDED.
    #[test]
    fn on_deletion_plays_flamemon_suspended() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
        let reg = Registry::new(vec![&CARD, &FLAMEMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        // Memory on the turn player's (p1) side so the turn does NOT auto-pass after the Main —
        // otherwise p0's unsuspend phase would (correctly) unsuspend the just-played Flamemon
        // before we can observe that it entered suspended. (p1's turn: memory > 0 ends the turn.)
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-012"]));
        g.players[0].hand = vec!["T-FL".into()];
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let flame = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-FL"))
            .expect("Flamemon played");
        assert!(flame.suspended, "[Flamemon] entered suspended");
    }

    // effect[1] inherited [On Deletion]: play [Takuya Kanbara] from hand free.
    #[test]
    fn inherited_on_deletion_plays_takuya_free() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
        let reg = Registry::new(vec![&CARD, &TAKUYA, &RED3, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 30;
        // ActiveAt::Inherited fires only for a BURIED digivolution card (per-card position in the
        // stack, not "buried under any top") — Agunimon must NOT be the top of its own stack.
        g.players[0].battle.push(inst(1, &["BT12-012", "T-R3"]));
        g.players[0].hand = vec!["T-TK".into()];
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TK")),
            "[Takuya Kanbara] played free from the inherited [On Deletion]"
        );
    }
}
