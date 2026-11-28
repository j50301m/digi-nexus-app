//! BT15-099 Venom Infusion（ヴェノムインフューズ） — Option / Purple / play 6
//! [Effect]
//!   [Main] By trashing 1 Digimon card in your hand, delete 1 of your opponent's Digimon whose level
//!     is less than or equal to the trashed card's level. When a card with [Myotismon] in its text is
//!     trashed by this effect, ＜Draw 2＞.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect.
//! Q&A: Q2596 — a Lv.- (no-level) Digimon card can't be USED for the comparison (its level can't bound
//!   anything), and a Lv.- opponent Digimon can't be a target (level conditions exclude unlevelled
//!   cards, §2-9). So the trashed card must be a LEVELLED Digimon, and the target must be a levelled
//!   opponent Digimon at ≤ that level.
//!
//! Whole-card ownership: `[Main]` (`ActiveAt::Hand`) and `[Security]` share one body.
//! - §15-7 cost: trash 1 LEVELLED Digimon card from hand (Q2596 excludes Lv.- cards). Labeled gate
//!   (offered only when such a card exists), then a labeled hand pick → `Op::TrashFromHand`.
//! - Then delete 1 opponent Digimon at level ≤ the trashed card's level (`Filter::opponent_digimon().
//!   max_level(lvl)` — `Filter`'s `max_level` already treats an unlevelled target as level 0, but a
//!   Lv.- opponent must NOT qualify under "level conditions"; so the level read uses printed level and
//!   the `max_level` excludes only by number — to honour Q2596 we additionally require the target be
//!   levelled via `min_level(1)`-equivalent: an unlevelled opponent is never offered).
//! - "When a card with [Myotismon] in its text is trashed by this effect, ＜Draw 2＞" — the §15-7
//!   trashed card has [Myotismon] anywhere in its print (Q5846) → `Op::Draw { 2 }`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_099::COST_GATE;
use crate::decision::prompt::catalog::bt15_099::DELETE_PICK;
use crate::decision::prompt::catalog::bt15_099::TRASH_PICK;

/// A LEVELLED Digimon card (the §15-7 hand-trash candidate; Q2596 excludes Lv.- cards).
fn levelled_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().exists()
}

/// "[Myotismon] in its text" (Q5846) — §4-23-1 counts the whole printed card, the name included.
fn myotismon_in_text(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt15_099::TEXT_MYOTISMON.matches(&d)
}

static MAIN_BODY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| levelled_digimon(d),
        count: CostCardCount::Exact(1),
        auto_single: true,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let p = ctx.controller;
        let Some(trashed) = input
            .paid()
            .and_then(|paid| paid.trashed_hand_cards(ctx.registry).next())
        else {
            return Ok(Outcome::Nothing);
        };
        let lvl = trashed.printed_level();
        {
            let mut ops: Vec<Op> = Vec::new();
            // "delete 1 of your opponent's Digimon whose level ≤ the trashed card's level" (Q2596: a Lv.-
            // opponent can't be targeted → require min_level(1) so unlevelled opponents are never offered).

            if lvl.exists()
                && let Some(target) = ctx.pick_digimon_prompt(
                    Filter::opponent_digimon().min_level(1).max_level(lvl),
                    false,
                    &DELETE_PICK,
                )?
            {
                ops.push(Op::Delete { iid: target });
            }
            // "When a card with [Myotismon] in its text is trashed by this effect, ＜Draw 2＞."
            if myotismon_in_text(trashed) {
                ops.push(Op::Draw { player: p, n: 2 });
            }
            Ok(ops_or_nothing(ops))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT15-099",
    name: "ヴェノムインフューズ",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(6),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] By trashing 1 Digimon card in your hand, delete 1 of your opponent's Digimon whose level is less than or equal to the trashed card's level. When a card with [Myotismon] in its text is trashed by this effect, ＜Draw 2＞.",
                "【メイン】自分の手札から、デジモンカード1枚を破棄することで、破棄したカードのLv.以下の相手のデジモン1体を消滅させる。この効果で「ヴァンデモン」の記述があるカードを破棄したとき、≪2ドロー≫。",
                "【主要】從我方手牌中，廢除1張數碼寶貝卡，並消滅對方1隻Lv.低於等於已廢除卡片的數碼寶貝。以此效果廢除有記載「吸血魔獸」的卡片時，《2抽》。",
                "【主要】可从我方的手牌中，丢弃1张数码宝贝卡牌，并消灭对方1只等级不高于被丢弃卡牌Lv.的数码宝贝。当通过此效果丢弃记述有“吸血魔兽”的卡牌时，《抽2张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_BODY_STAGES,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN_BODY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MYOTISMON: CardDef = CardDef {
        number: "T-MYO",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static PLAIN_L5: CardDef = CardDef {
        number: "T-P5",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static PURP3: CardDef = CardDef {
        number: "T-P3",
        name: "Purpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_L4: CardDef = CardDef {
        number: "T-FL4",
        name: "FoeL4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_L6: CardDef = CardDef {
        number: "T-FL6",
        name: "FoeL6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: trash a Lv.5 Myotismon → delete an opp ≤Lv.5 (the Lv.4 legal, Lv.6 not) → ＜Draw 2＞.
    #[test]
    fn trash_myotismon_deletes_le_level_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &MYOTISMON, &PURP3, &FOE_L4, &FOE_L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-P3")); // purple §4-22
        g.players[0].hand = vec!["BT15-099".into(), "T-MYO".into()]; // Lv.6 Myotismon to trash
        g.players[0].deck = vec!["T-P3".into(), "T-P3".into()]; // draw fuel
        g.players[1].battle.push(inst(10, "T-FL4")); // Lv.4 — ≤6 legal
        g.players[1].battle.push(inst(11, "T-FL6")); // Lv.6 — ≤6 legal too
        let hand_before = 1; // after using the option (BT15-099 consumed), Myotismon also gone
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
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min.max(1))).collect()))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MYO"),
            "the Myotismon was trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤level opponent deleted"
        );
        // hand: started with [BT15-099, T-MYO]; both consumed; then drew 2 → 2 cards.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "＜Draw 2＞ fired (Myotismon trashed)"
        );
    }

    // [Security]: activate this card's [Main] effect (shares the same handler as [Main]).
    #[test]
    fn security_activates_main_delete() {
        let reg = Registry::new(vec![&CARD, &PLAIN_L5, &FOE_L4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FL4")); // attacker, Lv.4 — ≤5 legal
        g.players[0].hand = vec!["T-P5".into()]; // Lv.5 hand card to trash (the cost)
        g.players[0].security = vec!["BT15-099".into()];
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
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min.max(1))).collect()))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-P5"),
            "the Lv.5 hand card was trashed (cost) via the [Security] activation"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the ≤level attacker deleted"
        );
    }

    // [Main]: trash a non-Myotismon Lv.5 → delete ≤Lv.5 (the Lv.6 not legal) but NO draw.
    #[test]
    fn trash_non_myotismon_no_draw_and_level_bound() {
        let reg = Registry::new(vec![&CARD, &PLAIN_L5, &PURP3, &FOE_L4, &FOE_L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-P3"));
        g.players[0].hand = vec!["BT15-099".into(), "T-P5".into()]; // Lv.5 non-Myotismon
        g.players[0].deck = vec!["T-P3".into(), "T-P3".into()];
        g.players[1].battle.push(inst(10, "T-FL4")); // ≤5 legal
        g.players[1].battle.push(inst(11, "T-FL6")); // Lv.6 — NOT legal at cap 5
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
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min.max(1))).collect()))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "≤Lv.5 only"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤5 opponent deleted"
        );
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "no draw (non-Myotismon trashed); hand empty"
        );
    }
    #[test]
    fn draw_checks_the_actual_trashed_cards_text_including_a_text_only_match() {
        let text_only = crate::cards::card("EX10-047").expect("Arukenimon");
        assert!(!crate::test_name_contains(text_only, "ヴァンデモン"));
        let reg = Registry::new(vec![&CARD, text_only, &PLAIN_L5, &PURP3, &FOE_L4]);
        for (card, draws) in [("EX10-047", 2), ("T-P5", 0)] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 10;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, "T-P3"));
            g.players[0].hand = vec!["BT15-099".into(), card.into()];
            g.players[0].deck = vec!["T-P3".into(); 4];
            g.players[1].battle.push(inst(10, "T-FL4"));
            let mut engine = Engine::new(g, &reg);
            common::act_scripted(
                &mut engine,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
                &[Answer::Indices(vec![0]), Answer::Iids(vec![10])],
            );
            let final_board = engine.committed();
            assert!(final_board.players[0].trash.iter().any(|id| id == card));
            assert!(final_board.players[1].battle.is_empty());
            assert_eq!(final_board.players[0].hand.len(), draws);
            assert_eq!(final_board.players[0].deck.len(), 4 - draws);
        }
    }
}
