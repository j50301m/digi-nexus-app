//! BT20-096 Black Sabbath（ブラックサバス） — Option / Purple / play cost 2 / [LIBERATOR].
//! [Effect]
//!   [Trash] [Main] If you have 4 or fewer cards in your hand, by paying 6 cost, return this card to
//!     the bottom of the deck and delete 1 of your opponent's unsuspended Digimon.
//!   [Main] Trash 1 card in your hand. Then, delete 1 of your opponent's level 4 or lower Digimon.
//! [Inherited] (none)
//! [Security] [Security] Delete 1 of your opponent's level 6 or lower Digimon.
//! (no official Q&A for this card)
//!
//! The trash activation pays only memory; return and deletion are ordered benefits.
//! The hand trash is mandatory processing; an empty hand still reaches the delete.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_096::HAND_TRASH_PICK;
use crate::decision::prompt::catalog::bt20_096::MAIN_DELETE_PICK;
use crate::decision::prompt::catalog::bt20_096::SEC_DELETE_PICK;
use crate::decision::prompt::catalog::bt20_096::TRASH_DELETE_PICK;
use crate::decision::prompt::catalog::bt20_096::TRASH_MAIN_GATE;

/// The printed hand condition controls declaration from trash.
fn can_declare_the_trash_main(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    ctx.game.hand_len(ctx.controller) <= 4 && ctx.game.trash(p).iter().any(|c| c == "BT20-096")
}

const TRASH_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let me = ctx.controller;
        // "If you have 4 or fewer cards in your hand."
        if ctx.game.hand_len(ctx.controller) > 4 {
            return false;
        }
        // 「6コスト支払うことで」 — the §15-7 cost is the memory; the return below is the benefit.
        if !ctx.game.trash(me).iter().any(|c| c == "BT20-096") {
            return false; // this card must be in the trash to activate a {Trash} effect
        }
        // §15-7-4: paying the 6 cost is the player's choice, so the gate is the run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_MAIN_GATE),
        payment: CostPlan::One(CostPart::PayMemory { amount: 6 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let me = ctx.controller;

            // The return is a benefit, so its failure cannot gate the following delete.
            if let Some(idx) = ctx.source_trash_index() {
                Ok(Outcome::then_sequence(
                    vec![Op::Simultaneous(Simultaneous::ReturnTrashToDeck {
                        order: PlacementOrder::Choose,
                        selections: vec![(me, vec![idx])],
                        bottom: true,
                    })],
                    |ctx, _| delete_unsuspended(ctx),
                ))
            } else {
                delete_unsuspended(ctx)
            }
        }),
    }),
};

fn delete_unsuspended(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().suspended(false),
            false,
            &TRASH_DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

fn main_use(ctx: &Ctx) -> RunResult {
    let hand = ctx.game.own_hand().to_vec();
    if let Some(&pick) = ctx
        .pick_from_cards_prompt(hand, 1, 1, &HAND_TRASH_PICK)?
        .first()
    {
        Ok(Outcome::then_sequence(
            vec![Op::TrashFromHand {
                player: ctx.controller,
                indices: vec![pick],
            }],
            |ctx, _| delete_level_four(ctx),
        ))
    } else {
        delete_level_four(ctx)
    }
}

fn delete_level_four(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(4),
            false,
            &MAIN_DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// effect[2] `[Security]`: delete 1 opponent ≤Lv.6 Digimon.
fn security(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(6),
        false,
        &SEC_DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-096",
    name: "ブラックサバス",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "trash-main",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [Main]",
                "[トラッシュ]【メイン】",
                "［廢卡區］【主要】",
                "[废弃区]【主要】",
            )),
            text: PromptText::new(
                "[Trash] [Main] If you have 4 or fewer cards in your hand, by paying 6 cost, return this card to the bottom of the deck and delete 1 of your opponent's unsuspended Digimon.",
                "[トラッシュ]【メイン】自分の手札が4枚以下なら、6コスト支払うことで、このカードをデッキの下に戻し、アクティブ状態の相手のデジモン1体を消滅させる。",
                "［廢卡區］【主要】若我方手牌在4張卡片以下，耗費消耗值6，並將這張卡片放回卡組下面，消滅對方1隻活動狀態的數碼寶貝。",
                "[废弃区]【主要】若我方持有的手牌不多于4张，则可支付6费用，并将此卡牌放回到卡组最下方，且消灭对方1只活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "use-main",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trash 1 card in your hand. Then, delete 1 of your opponent's level 4 or lower Digimon.",
                "【メイン】自分の手札1枚を破棄する。その後、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【主要】廢除我方手牌1張。之後，消滅對方1隻Lv.4以下的數碼寶貝。",
                "【主要】丢弃我方的1张手牌。此后，消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-delete",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's level 6 or lower Digimon.",
                "【セキュリティ】Lv.6以下の相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻Lv.6以下的數碼寶貝。",
                "【安防】消灭对方1只等级不高于Lv.6的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(can_declare_the_trash_main)),
                stages: &TRASH_MAIN_STAGES,
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_use(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP3: CardDef = CardDef {
        number: "T-OP3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OP5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OP6",
        name: "Oppsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A purple field Digimon so the purple Option meets its §4-22 colour requirement.
    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &OPP3, &OPP5, &OPP6, &PURPLE, &FILL])
    }

    #[test]
    fn using_a_copy_does_not_activate_the_trash_box_of_another_copy() {
        let registry = reg();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 8;
        game.next_iid = 50;
        game.players[0].battle.push(inst(1, &["T-PUR"]));
        game.players[0].hand = vec![CARD.number.into(), FILL.number.into()];
        game.players[0].trash.push(CARD.number.into());
        game.players[1].battle = vec![inst(2, &["T-OP3"]), inst(3, &["T-OP5"])];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(
                engine.decision().unwrap().kind,
                DecisionKind::ChooseCards { .. }
            ),
            "using the card must ask its hand-trash question, not the trash activation gate"
        );
        assert_eq!(
            engine.decision().unwrap().prompt.effect_ref,
            Some(EffectRef {
                card: CARD.number.into(),
                id: "use-main".into(),
            })
        );
        let result = engine.answer_choice(Answer::Indices(vec![0]));
        if result == StepResult::AwaitDecision {
            let DecisionKind::ChooseDigimon { options, .. } = &engine.decision().unwrap().kind
            else {
                panic!("only the level-four deletion may remain");
            };
            assert_eq!(options, &vec![2]);
            assert_eq!(
                engine.answer_choice(Answer::Iids(vec![2])),
                StepResult::Idle
            );
        } else {
            assert_eq!(result, StepResult::Idle);
        }
        let references: Vec<_> = engine
            .events()
            .iter()
            .filter_map(|event| match event {
                ClientEvent::EffectActivated {
                    source, effect_ref, ..
                } if source.card.as_deref() == Some(CARD.number) => {
                    effect_ref.as_ref().map(|reference| reference.id.as_str())
                }
                _ => None,
            })
            .collect();
        assert_eq!(references, vec!["use-main"]);
        let game = engine.committed();
        assert_eq!(game.memory, 6);
        assert!(game.players[0].hand.is_empty());
        assert_eq!(
            game.players[0]
                .trash
                .iter()
                .filter(|card| *card == CARD.number)
                .count(),
            2
        );
        assert!(game.players[0].trash.iter().any(|card| card == FILL.number));
        assert_eq!(
            game.players[1]
                .battle
                .iter()
                .map(|card| card.iid)
                .collect::<Vec<_>>(),
            vec![3]
        );
        assert_eq!(game.players[1].trash.len(), 1);
    }

    // [Main]: trash 1 hand card, then delete 1 opponent ≤Lv.4 Digimon (a Lv.5 is NOT a legal target).
    #[test]
    fn main_trashes_hand_then_deletes_le_lv4() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PUR"])); // the §4-22 colour requirement
        g.players[0].hand = vec!["BT20-096".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(2, &["T-OP3"])); // ≤Lv.4 → a legal target
        g.players[1].battle.push(inst(3, &["T-OP5"])); // Lv.5 → NOT a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(e.game().players[0].hand.is_empty());
                    assert!(e.game().players[0].trash.iter().any(|c| c == "T-FILL"));
                    assert!(
                        options.contains(&2) && !options.contains(&3),
                        "only the ≤Lv.4 Digimon is targetable"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "a hand card was trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the ≤Lv.4 opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the Lv.5 Digimon survived"
        );
    }

    // [Security]: delete 1 opponent ≤Lv.6 Digimon.
    #[test]
    fn security_deletes_le_lv6() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        // p0 attacks p1's player → p1 (the defender) flips its security; BT20-096's [Security] deletes
        // "1 of your opponent's" (= p0's) ≤Lv.6 Digimon. The deletable target sits on p0's battle.
        g.players[0].battle.push(inst(1, &["T-PUR"])); // p0's attacker
        g.players[0].battle.push(inst(2, &["T-OP6"])); // p0's Lv.6 → the [Security] delete target
        g.players[1].security = vec!["BT20-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 2),
            "the [Security] deleted the ≤Lv.6 opponent (p0) Digimon"
        );
    }

    // M13 retro: the `[Trash][Main]` is now player-DECLARABLE end-to-end —
    // `legal_actions` surfaces `ActivateTrashMain` for the trash copy, and acting it pays 6,
    // returns the card to the deck bottom, and deletes the unsuspended opponent Digimon.
    #[test]
    fn trash_main_is_declarable_via_activate_trash_main() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["T-FILL".into()]; // ≤4 hand
        g.players[0].trash = vec!["BT20-096".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(2, &["T-OP3"])); // an unsuspended opponent Digimon
        let mut suspended = inst(3, &["T-OP3"]);
        suspended.suspended = true;
        g.players[1].battle.push(suspended);
        let action = Action::ActivateTrashMain {
            player: 0,
            trash_idx: 0,
        };
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action),
            "legal_actions surfaces the {{Trash}}[Main] activation"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(action);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![2]);
                    assert_eq!(e.game().memory, 0);
                    assert!(!e.game().players[0].trash.iter().any(|c| c == "BT20-096"));
                    assert_eq!(
                        e.game().players[0].deck.first().map(|card| card.as_str()),
                        Some("BT20-096")
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the activation resolves");
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 3 && i.suspended)
        );
        assert_eq!(c.memory, 0, "paid 6");
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT20-096"),
            "this card left the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT20-096"),
            "…to the bottom of the deck"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the unsuspended opponent Digimon was deleted"
        );
    }

    // REVERT-PROOF for the ≤4-hand condition: 5 cards in hand → the `[Trash][Main]` logic does nothing.
    #[test]
    fn trash_main_skipped_with_more_than_four_in_hand() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.players[0].hand = vec!["T-FILL".into(); 5]; // 5 > 4
        g.players[0].trash = vec!["BT20-096".into()];
        g.players[1].battle.push(inst(2, &["T-OP3"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("BT20-096".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 0 },
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[0].test_run(&ctx).expect("runs"),
                crate::OutcomeData::Nothing
            ),
            "skipped with >4 cards in hand"
        );
    }

    // §15-8-4-4-1: with 5 cards in hand the printed condition fails, so the {Trash}[Main] is not
    // offered at all; dropping to 4 makes it declarable again.
    #[test]
    fn trash_main_is_not_offered_with_more_than_four_in_hand() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["T-FILL".into(); 5]; // 5 > 4
        g.players[0].trash = vec!["BT20-096".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(2, &["T-OP3"]));
        let action = Action::ActivateTrashMain {
            player: 0,
            trash_idx: 0,
        };
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action),
            "not declarable with 5 cards in hand"
        );
        g.players[0].hand.pop(); // 4 cards
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action),
            "declarable at 4 cards in hand"
        );
    }

    // §15-7-4: declining the gate pays no memory and leaves this card in the trash.
    #[test]
    fn declining_the_trash_main_gate_pays_nothing() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].trash = vec!["BT20-096".into()];
        g.players[1].battle.push(inst(2, &["T-OP3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateTrashMain {
            player: 0,
            trash_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the gate
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 6, "no memory was paid");
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT20-096"),
            "the card stayed in the trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "nothing was deleted"
        );
    }

    // §15-7-5: with no unsuspended opponent Digimon the cost is still paid — 6 memory and this
    // card to the bottom of the deck — and only the delete is skipped.
    #[test]
    fn trash_main_pays_and_returns_with_no_unsuspended_target() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].trash = vec!["BT20-096".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut suspended = inst(2, &["T-OP3"]);
        suspended.suspended = true; // the only opponent Digimon is suspended — not a legal target
        g.players[1].battle.push(suspended);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateTrashMain {
            player: 0,
            trash_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the gate
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 0, "6 memory paid (6 → 0)");
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT20-096"),
            "the card left the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT20-096"),
            "it went to the bottom of the deck"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the suspended Digimon is not deleted"
        );
    }
    #[test]
    fn empty_hand_still_deletes_after_option_use() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-PUR"]));
        g.players[0].hand.push("BT20-096".into());
        g.players[1].battle.push(inst(2, &["T-OP3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_delete = false;
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    saw_delete = true;
                    assert_eq!(d.prompt.label.as_ref(), Some(MAIN_DELETE_PICK.text()));
                    assert_eq!(options, vec![2]);
                    assert!(e.game().players[0].hand.is_empty());
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_delete);
        assert!(e.committed().players[1].battle.is_empty());
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == "BT20-096")
        );
    }
}
