//! BT5-107 Revive From the Darkness!（ヤミよりの復活！！） — Purple Option, play cost 4.
//! Effect: [Main] Delete 1 of your purple Digimon. Then, you may play 1 level 5 or lower purple
//!           Digimon card from your trash without paying its memory cost. Any [On Play] effects on
//!           Digimon played with this effect don't activate.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - effect[0] `[Main]`: MANDATORY delete 1 of your PURPLE Digimon (`Op::Delete`), then OPTIONALLY
//!   play 1 level-5-or-lower purple Digimon from trash for free with [On Play] SUPPRESSED
//!   (`Op::PlayCardFromZone { Trash, free, trigger_on_play: false }`) — a gated "you may" over a
//!   fresh trash candidate list after the actual deletion. The just-deleted Digimon can be
//!   selected; without a delete target the independent optional play still resolves (Q1380).
//! - effect[1] `[Security]`: add this card to its owner's hand (`Op::ReturnThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_107::DELETE_PICK;
use crate::decision::prompt::catalog::bt5_107::PLAY_PICK;

fn purple_le5_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(5)
        && d.printed_colors().contains(&Color::Purple)
}

fn main_body(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // MANDATORY: delete 1 of your purple Digimon.
    if let Some(del) = ctx.pick_digimon_prompt(
        Filter::your_digimon().color(Color::Purple),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid: del });
    }
    if ops.is_empty() {
        play_from_actual_trash(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            play_from_actual_trash(ctx)
        }))
    }
}

fn play_from_actual_trash(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // OPTIONAL: play 1 Lv.5-or-lower purple Digimon from trash for free, [On Play] suppressed.
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(purple_le5_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&pick) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            && let Some((index, _)) = cands.get(pick).cloned()
        {
            ops.push(Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Trash,
                index,
                trigger_on_play: false,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-107",
    name: "ヤミよりの復活！！",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your purple Digimon. Then, you may play 1 level 5 or lower purple Digimon card from your trash without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate.",
                "【メイン】紫の自分のデジモン1体を消滅させる。その後、自分のトラッシュから、紫のLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【主要】消滅我方1隻紫色數碼寶貝。之後，從我方廢卡區中，使1張紫色Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
                "【主要】消灭我方的1只紫色数码宝贝。此后，可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.5的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE5: CardDef = CardDef {
        number: "T-P5",
        name: "Purple5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static PURPLE4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // box1: delete a purple Digimon, then play a Lv.4 purple from trash for free.
    #[test]
    fn main_deletes_then_plays_from_trash() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &PURPLE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "T-P5")); // a purple Digimon to delete
        g.players[0].hand = vec!["BT5-107".into()];
        g.players[0].trash = vec!["T-P4".into()]; // a Lv.4 purple to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // delete
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                    assert!(e.game().players[0].trash.iter().any(|c| c == "T-P5"));
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Lv.4
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "purple Digimon deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P4")),
            "Lv.4 purple played from trash for free"
        );
    }

    // box #1 [Security]: a checked Option card is added to its owner's hand (not trashed).
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &PURPLE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(on_field(1, "T-P5"));
        g.players[1].security = vec!["BT5-107".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT5-107"));
        assert!(!c.players[1].trash.iter().any(|x| x == "BT5-107"));
    }
    #[test]
    fn actual_trash_is_playable_without_on_play_and_missing_delete_is_independent() {
        static CANARY: CardDef = CardDef {
            number: "T-P51-CANARY",
            name: "Canarymon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 3,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-P51-TAMER",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            ..CardDef::EMPTY
        };
        for (delete_first, accept) in [(true, true), (true, false), (false, true)] {
            let reg = Registry::new(vec![&CARD, &CANARY, &TAMER]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.memory = 4;
            g.next_iid = 20;
            g.players[0].battle.push(on_field(
                1,
                if delete_first {
                    CANARY.number
                } else {
                    TAMER.number
                },
            ));
            g.players[0].hand = vec![CARD.number.into()];
            if !delete_first {
                g.players[0].trash = vec![CANARY.number.into()];
            }
            let mut e = Engine::new(g, &reg);
            let action = Action::UseOption {
                player: 0,
                hand_idx: 0,
            };
            assert!(
                crate::legal_actions(e.committed(), &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut r = e.act(action);
            let mut asked_play = false;
            for _ in 0..8 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                    DecisionKind::ChooseCards {
                        min: 0, options, ..
                    } => {
                        asked_play = true;
                        assert!(e.game().players[0].trash.iter().any(|c| c == CANARY.number));
                        if delete_first {
                            assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                        }

                        let index = options.iter().position(|c| c == CANARY.number).unwrap();
                        e.answer_choice(Answer::Indices(if accept { vec![index] } else { vec![] }))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(asked_play);
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().map(String::as_str) == Some(CANARY.number))
                    .count(),
                usize::from(accept)
            );
            assert_eq!(
                crate::memory_from(e.committed(), 0),
                0,
                "OnPlay must be suppressed"
            );
        }
    }
}
