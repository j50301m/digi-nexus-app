//! BT21-087 Zenith（ゼニス） — Tamer / Black / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [On Play] Reveal the top 3 cards of your deck. Among them, play 1 [Vemmon] without paying the
//!     cost or add 1 card with [Vemmon] in its text to the hand. Trash the rest.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q4601.

use crate::card_query::catalog::bt21_087 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_087::ADD_PICK;
use crate::decision::prompt::catalog::bt21_087::MODE_ADD_VEMMON_TEXT;
use crate::decision::prompt::catalog::bt21_087::MODE_PLAY_VEMMON;
use crate::decision::prompt::catalog::bt21_087::MODE_PROMPT;
use crate::decision::prompt::catalog::bt21_087::PLAY_PICK;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let has_play_cand = reveal
                .iter()
                .any(|r| r.matches_name(&query::NAME_EXACT_VEMMON));
            let has_add_cand = reveal.iter().any(|candidate| {
                crate::card_query::catalog::bt21_087::TEXT_VEMMON.matches(candidate)
            });
            if !has_play_cand && !has_add_cand {
                return Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }]));
            }
            let play_branch = has_play_cand
                && ctx.with_revealed(
                    &reveal,
                    ctx.pick_mode_prompt(&[&MODE_PLAY_VEMMON, &MODE_ADD_VEMMON_TEXT], &MODE_PROMPT),
                )? == 0;
            let mut ops = Vec::new();
            if play_branch {
                if let Some(&offset) = ctx
                    .for_play(
                        ctx.controller,
                        CardZone::Deck,
                        pick_cards_from_revealed_where(
                            ctx,
                            &reveal,
                            |d| d.matches_name(&query::NAME_EXACT_VEMMON),
                            1,
                            1,
                            &PLAY_PICK,
                        ),
                    )?
                    .first()
                {
                    ops.push(Op::PlayRevealedCard {
                        batch: batch.clone(),
                        offset,
                        trigger_on_play: true,
                        enters_suspended: false,
                    });
                }
            } else {
                let offsets = pick_cards_from_revealed_where(
                    ctx,
                    &reveal,
                    |candidate| {
                        crate::card_query::catalog::bt21_087::TEXT_VEMMON.matches(candidate)
                    },
                    1,
                    1,
                    &ADD_PICK,
                )?;
                ops.push(Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets,
                });
            }
            ops.push(Op::TrashRevealed { batch });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-087",
    name: "ゼニス",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Among them, play 1 [Vemmon] without paying the cost or add 1 card with [Vemmon] in its text to the hand. Trash the rest.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「ベムモン」1枚をコストを支払わずに登場させるか、「ベムモン」の記述があるカード1枚を手札に加える。残りは破棄する。",
                "【登場時】從我方卡組最上面翻開3張卡片。其中1張「異眼獸」不需耗費消耗值即可登場、或將其中1張有記載「異眼獸」的卡片加入手牌。廢除其餘卡片。",
                "【登场时】翻开我方卡组最上方的3张卡牌。不支付费用登场其中的1张“贝姆兽”，或将其中1张记述有“贝姆兽”的卡牌加入手牌。剩余的卡牌丢弃。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEMMON: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Vemmon]-text card whose EXACT name is NOT "Vemmon" (add-only branch, never the play branch):
    // `has_vemmon_in_text` matches it via name-contains "Vemmon", while `name_is(d, "ベムモン")` is false.
    static SNATCH: CardDef = CardDef {
        number: "T-SNATCH",
        name: "Darkベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: 2 memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-087"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3 (was ≤ 2)");
    }

    // [On Play] play branch: a revealed [Vemmon] is played for free; the rest are trashed.
    #[test]
    fn on_play_plays_vemmon_and_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &SNATCH, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-087".into()];
        // top → bottom of reveal: VEMMON (offset 0), SNATCH (1), PLAIN (2).
        g.players[0].deck = vec!["T-PLAIN".into(), "T-SNATCH".into(), "T-VEM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseMode { .. } => {
                    assert!(e.game().players[0].deck.is_empty());
                    assert!(e.game().players[0].trash.is_empty());
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Vemmon
                // Resolve pending effects in order.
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VEM")),
            "the [Vemmon] was played for free"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SNATCH".to_string())
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PLAIN".to_string())
        );
        assert!(
            c.players[0].deck.is_empty(),
            "all 3 revealed cards left the deck"
        );
    }

    // [On Play] add branch: only a non-Vemmon [Vemmon]-text card revealed → add it to hand (forced).
    #[test]
    fn on_play_adds_vemmon_text_when_no_vemmon() {
        let reg = Registry::new(vec![&CARD, &SNATCH, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-087".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-SNATCH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in order.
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
                .hand
                .iter()
                .any(|card| card.number() == &"T-SNATCH".to_string()),
            "the [Vemmon]-text card was added"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| *x == "T-PLAIN")
                .count(),
            2,
            "the rest trashed"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["BT21-087".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-087")),
            "Zenith played from security for free"
        );
    }
    #[test]
    fn empty_or_unmatched_reveal_finishes_without_a_choice() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        for count in [0, 3] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.turn_count = 5;
            g.players[0].hand = vec!["BT21-087".into()];
            g.players[0].deck = vec!["T-PLAIN".into(); count];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::Idle
            );
            assert_eq!(e.committed().players[0].trash.len(), count);
            assert!(e.committed().players[0].deck.is_empty());
            assert!(e.committed().players[0].hand.is_empty());
        }
    }
}
