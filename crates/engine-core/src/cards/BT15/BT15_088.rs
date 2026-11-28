//! BT15-088 Wings of Love（愛情の双翼） — Option / Red / play 2
//! [Effect]
//!   [Main] You may play 1 red Tamer card with a play cost of 4 or less from your hand without paying
//!     the cost. Then, if you have a Tamer with [Sora Takenouchi] in its name, return 1 red Digimon
//!     card from your trash to the hand.
//! [Inherited] (none)
//! [Security] You may play 1 [Biyomon] from your hand or trash without paying the cost. Then, add this
//!     card to the hand.
//! Q&A: Q2586 — the "return 1 red Digimon from trash" fires even when the played Tamer is itself the
//!   [Sora Takenouchi] Tamer (the check is "if you HAVE a [Sora Takenouchi] Tamer", evaluated AFTER the
//!   optional play — a just-played Sora satisfies it).
//!
//! - `[Security]`: optional "you may play 1 [Biyomon] from hand/trash free" then add this card to hand.

use crate::card_query::catalog::bt15_088 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_088::RETURN_RED_DIGIMON;

/// A red Tamer card with a play cost of 4 or less (the `[Main]` play candidate).
fn red_tamer_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors().contains(&Color::Red)
        && d.is_play_cost_at_most(4)
}

/// A [Biyomon] (alias-aware, the `[Security]` play candidate — exact-name bracket).
fn biyomon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
}

/// Whether the controller has a battle-area Tamer with [Sora Takenouchi] in its name.
fn controls_sora(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
            && ctx.matches_name(&i.iid(), &query::NAME_CONTAINS_2)
    })
}

fn main_play_then_return(ctx: &Ctx) -> RunResult {
    match pick_free_play_from_zones_step(ctx, &[Zone::Hand], red_tamer_le4)? {
        Some(play) => Ok(Outcome::then_sequence(vec![play], |ctx, _| {
            return_red_after_play(ctx)
        })),
        None => return_red_after_play(ctx),
    }
}

fn return_red_after_play(ctx: &Ctx) -> RunResult {
    if !controls_sora(ctx) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_colors().contains(&Color::Red)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let opts = cands.iter().map(|(_, c)| c.clone()).collect();
    let chosen = ctx.pick_from_cards_prompt(opts, 1, 1, &RETURN_RED_DIGIMON)?;
    Ok(match chosen.first().and_then(|&j| cands.get(j)) {
        Some((idx, _)) => Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![*idx],
        }]),
        None => Outcome::Nothing,
    })
}

fn security_play_biyomon_add_self(ctx: &Ctx) -> RunResult {
    match pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], biyomon)? {
        Some(play) => Ok(Outcome::then_sequence(vec![play], |_ctx, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        })),
        None => Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT15-088",
    name: "愛情の双翼",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Biyomon] from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札かトラッシュから、「ピヨモン」1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方的手牌或廢卡區中，1張「比丘獸」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张“比丘兽”。此后，此卡牌加入手牌。",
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
                "[Main] You may play 1 red Tamer card with a play cost of 4 or less from your hand without paying the cost. Then, if you have a Tamer with [Sora Takenouchi] in its name, return 1 red Digimon card from your trash to the hand.",
                "【メイン】自分の手札から、赤の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。その後、名称に「武之内空」を含む自分のテイマーがいるなら、自分のトラッシュから、赤のデジモンカード1枚を手札に戻す。",
                "【主要】從我方手牌中，1張紅色登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。之後，若場上存在我方名稱包含「武之内空」的馴獸師，從我方廢卡區中，將1張紅色數碼寶貝卡放回手牌。",
                "【主要】可以从我方的手牌中，不支付费用登场1张登场费用不高于4的红色驯兽师卡牌。此后，若我方场上存在名称中包含“武之内空”的驯兽师，则从我方的废弃区中，将1张红色数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_then_return(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_biyomon_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SORA: CardDef = CardDef {
        number: "T-SORA",
        name: "武之内空",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "太刀川ミミ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_DIGI: CardDef = CardDef {
        number: "T-RD",
        name: "Reddigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BIYOMON: CardDef = CardDef {
        number: "T-BIYO",
        name: "ピヨモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_FIELD: CardDef = CardDef {
        number: "T-RF",
        name: "Redfieldmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: play the Sora Tamer from hand → the post-play check sees it → return a red Digimon from
    // trash (Q2586 — even the just-played Sora satisfies the condition).
    #[test]
    fn main_plays_sora_then_returns_red_digimon() {
        let reg = Registry::new(vec![&CARD, &SORA, &RED_DIGI, &RED_FIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-RF")); // red §4-22 colour
        g.players[0].hand = vec!["BT15-088".into(), "T-SORA".into()];
        g.players[0].trash = vec!["T-RD".into()]; // a red Digimon to return
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&RETURN_RED_DIGIMON) {
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().map(String::as_str) == Some(SORA.number)),
                    "Sora is really on the field before the return question"
                );
                assert!(!e.game().players[0].hand.iter().any(|c| c == SORA.number));
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SORA")),
            "Sora played from hand for free"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RD".to_string()),
            "a red Digimon returned from trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-RD"),
            "it left the trash"
        );
    }

    // [Main]: play a non-Sora Tamer → no [Sora Takenouchi] in play → NO return.
    #[test]
    fn main_no_sora_no_return() {
        let reg = Registry::new(vec![&CARD, &OTHER_TAMER, &RED_DIGI, &RED_FIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-RF"));
        g.players[0].hand = vec!["BT15-088".into(), "T-OT".into()];
        g.players[0].trash = vec!["T-RD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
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
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OT")),
            "the non-Sora Tamer played"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-RD"),
            "no Sora ⇒ no return (still in trash)"
        );
    }

    // [Security]: play a [Biyomon] from hand for free, then add Wings of Love to hand.
    #[test]
    fn security_plays_biyomon_and_adds_self() {
        let reg = Registry::new(vec![&CARD, &BIYOMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-BIYO")); // p1 attacker
        g.players[0].hand = vec!["T-BIYO".into()];
        g.players[0].security = vec!["BT15-088".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BIYO")),
            "a [Biyomon] played for free from hand"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT15-088".to_string()),
            "Wings of Love added to hand"
        );
    }
    #[test]
    fn declining_play_still_returns_for_an_existing_sora() {
        let reg = Registry::new(vec![&CARD, &SORA, &OTHER_TAMER, &RED_DIGI]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, SORA.number));
        g.players[0].hand = vec![CARD.number.into(), OTHER_TAMER.number.into()];
        g.players[0].trash = vec![RED_DIGI.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(RETURN_RED_DIGIMON.text())
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|c| c == OTHER_TAMER.number)
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|c| c == RED_DIGI.number)
        );
    }

    #[test]
    fn security_returns_itself_after_declined_or_empty_play() {
        for candidate in [false, true] {
            let reg = Registry::new(vec![&CARD, &BIYOMON]);
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.next_iid = 30;
            g.players[1].battle.push(inst(1, BIYOMON.number));
            g.players[0]
                .security
                .push(SecCard::down(CARD.number.into()));
            if candidate {
                g.players[0].hand.push(BIYOMON.number.into());
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            for _ in 0..10 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(vec![]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(e.committed().players[0].battle.is_empty());
            assert_eq!(
                e.committed().players[0]
                    .hand
                    .iter()
                    .filter(|c| c.as_str() == CARD.number)
                    .count(),
                1
            );
            assert!(
                !e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == CARD.number)
            );
            assert_eq!(
                e.committed().players[0]
                    .hand
                    .iter()
                    .any(|c| c == BIYOMON.number),
                candidate
            );
        }
    }
}
