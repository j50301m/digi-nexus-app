//! BT6-100 Reinforcing Memory Boost!（リインフォース・メモリーブースト！！） — Yellow Option, play cost 6.
//! Effect: [Main] Reveal the top 2 cards of your deck. Place 1 of them on top of your security stack
//!         face down. Add the remaining card to your hand. Then, place this card in your battle area.
//!         [Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You
//!         can't activate this effect the turn this card enters play.)
//!         ・Gain 3 memory.
//! Inherited: (none)
//! Security: [Security] Place this card in its owner's battle area.
//!
//! Q1486: both cards remain public until the selected one is placed face down.
//! Q1487: reveal as many as possible and continue the remaining processing even with 0/1 cards.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_100::SECURITY_PICK;

fn main_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        2,
        RevealRemainder::Hand,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let selected =
                pick_cards_from_revealed_where(ctx, &reveal, |_| true, 1, 1, &SECURITY_PICK)?;
            let Some(offset) = selected.first().copied() else {
                return add_remaining_then_place(ctx, batch);
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlaceRevealedOnSecurity {
                    batch: batch.clone(),
                    offsets: vec![offset],
                }],
                move |ctx, _| add_remaining_then_place(ctx, batch),
            ))
        },
    ))
}

fn add_remaining_then_place(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    // "The remaining cards": read the slots still held after the actual security placement.
    let offsets: Vec<_> = ctx
        .revealed(&batch.clone())
        .iter()
        .map(|card| card.offset)
        .collect();
    if offsets.is_empty() {
        return finish_reveal_then_place(batch);
    }
    Ok(Outcome::then_sequence(
        vec![Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets,
        }],
        move |_, _| finish_reveal_then_place(batch),
    ))
}

fn finish_reveal_then_place(batch: RevealBatch) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::ReturnRevealed {
            batch,
            to_top_offsets: vec![],
        }],
        |_, _| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
    ))
}

use crate::decision::prompt::catalog::bt6_100::DELAY_GATE;

const DELAY_GAIN_THREE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the
        // run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 3,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT6-100",
    name: "リインフォース・メモリーブースト！！",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(6),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in its owner's battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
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
                "[Main] Reveal the top 2 cards of your deck. Place 1 of them on top of your security stack face down. Add the remaining card to your hand. Then, place this card in your battle area.",
                "【メイン】自分のデッキの上から2枚オープンする。その中の1枚を自分のセキュリティの上に裏向きで置く。残ったカードは手札に加える。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開2張卡片。將其中1張卡片背面朝上放置在我方安全區上。其餘卡片加入手牌。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的2张卡牌。将其中1张正面朝下置于我方安防区的最上方。剩余的卡牌加入手牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You can't activate this effect the turn this card enters play.)・Gain 3 memory.",
                "【メイン】≪ディレイ≫（バトルエリアのこのカードを破棄することで、以下の効果を発揮する。この効果はこのカードを置いたターンには発揮できない）・メモリーを+3する。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・記憶體+3。",
                "【主要】≪延迟≫（可从战斗区中丢弃此卡牌，并发动以下效果。此效果不能在放置此卡牌的回合中发动）\n・内存值+3。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_GAIN_THREE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A YELLOW Digimon on the user's field satisfies the §4-22 colour requirement for this Yellow
    // Option (without it, `use_option` is a legality no-op and the [Main] never runs).
    static USER_YELLOW: CardDef = CardDef {
        number: "T-UYEL",
        name: "Useryellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // The three deck cards the tests route. They used to be bare id strings with no definition
    // behind them; the reveal now resolves every card it turns up, so an id the registry has never
    // heard of is a card the engine cannot reason about and is not revealed at all.
    static SEC: CardDef = CardDef {
        number: "SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HAND: CardDef = CardDef {
        number: "HAND",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DEEP: CardDef = CardDef {
        number: "DEEP",
        name: "Deepmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ONLY: CardDef = CardDef {
        number: "ONLY",
        name: "Onlymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g
    }

    // M4: [Main] reveals 2, places the chosen one FACE DOWN on the security top, adds the other to
    // hand, then places this card in the battle area. Real action: use the Option from hand.
    #[test]
    fn main_routes_one_to_security_one_to_hand_then_places() {
        let reg = Registry::new(vec![&CARD, &USER_YELLOW, &SEC, &HAND, &DEEP, &ONLY]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT6-100".into()];
        g.players[0].battle.push(stack_of(1, &["T-UYEL"])); // §4-22: a yellow Digimon to use the yellow Option
        // deck top→down (2 revealed): "SEC" (offset 0), "HAND" (offset 1), then a deep card.
        g.players[0].deck = vec!["DEEP".into(), "HAND".into(), "SEC".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // the security pick — choose offset 0 ("SEC")
                DecisionKind::ChooseCards { .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.reveal_rest,
                        Some(RevealRemainder::Hand)
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // One card went face down to the security top.
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "1 revealed card → security top"
        );
        let top = c.players[0].security.last().expect("a security card");
        assert_eq!(
            top.card, "SEC",
            "the chosen card was placed on the security top"
        );
        assert!(!top.faceup, "placed FACE DOWN (§3-1-3-5)");
        // The other revealed card went to the hand.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"HAND".to_string()),
            "the other revealed card → hand"
        );
        // The deep card stays in the deck; neither routed card remains in the deck.
        assert_eq!(c.players[0].deck, vec!["DEEP".to_string()]);
        // The Option was placed in the battle area.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-100")),
            "the Option was placed in the battle area"
        );
    }

    // Q1487: with only 1 card in the deck, reveal it, place it on security (no "remaining" hand add),
    // still place this card in the battle area.
    #[test]
    fn main_with_one_card_in_deck() {
        let reg = Registry::new(vec![&CARD, &USER_YELLOW, &SEC, &HAND, &DEEP, &ONLY]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT6-100".into()];
        g.players[0].battle.push(stack_of(1, &["T-UYEL"])); // §4-22: a yellow Digimon to use the yellow Option
        g.players[0].deck = vec!["ONLY".into()]; // a single card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("ONLY"),
            "the sole card → security"
        );
        assert!(c.players[0].deck.is_empty(), "deck emptied");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-100")),
            "still placed in the battle area"
        );
    }

    // ＜Delay＞: a placed Option (a prior turn) → trash it, gain 3.
    #[test]
    fn delay_trashes_and_gains_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = main_game();
        g.turn_count = 3;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-100"]).with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // the ＜Delay＞ gate
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "trashed by ＜Delay＞"
        );
        assert_eq!(c.memory, 3, "gained 3 memory");
    }

    // [Security]: place the Option in the owner's battle area.
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &USER_YELLOW, &SEC, &HAND, &DEEP, &ONLY]);
        let mut g = main_game();
        g.turn = 1;
        g.turn_count = 3;
        // §16-16: `main_game()` leaves memory on p0's side (+6); on p1's turn that means "turn should
        // end", so p1's attack would be illegal (no-op). Reset to 0 so p1 can legally attack.
        g.memory = 0;
        // A real Digimon attacker (an Option can't attack, so it would no-op the whole attack and the
        // security check would never fire). p1 attacks the player → p0 checks its lone security.
        g.players[1].battle.push(stack_of(1, &["T-UYEL"]));
        g.players[0].security = vec!["BT6-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-100")),
            "placed in the battle area from security"
        );
    }

    // §15-7-4: declining the gate leaves the Option in the battle area and pays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = main_game();
        g.turn_count = 3;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-100"]).with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "BT6-100"));
        assert_eq!(c.memory, 0, "no memory gained");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
    #[test]
    fn real_security_lands_before_hand_and_option_on_short_decks() {
        let registry = Registry::new(
            ["BT6-100", "ST3-02", "ST1-03", "ST1-04"]
                .into_iter()
                .map(|number| crate::cards::card(number).unwrap())
                .collect(),
        );
        for available in 0..=2 {
            let mut game = main_game();
            game.players[0].hand.push("BT6-100".into());
            game.players[0].battle.push(stack_of(1, &["ST3-02"]));
            game.players[0].deck = ["ST1-03", "ST1-04"]
                .into_iter()
                .take(available)
                .map(String::from)
                .map(Into::into)
                .collect();
            let mut engine = Engine::new(game, &registry);
            let action = Action::UseOption {
                player: 0,
                hand_idx: 0,
            };
            assert!(
                crate::legal_actions(engine.committed(), &registry)
                    .expect("board query settles")
                    .contains(&action)
            );
            let result = engine.act(action);
            if available == 0 {
                assert_eq!(result, StepResult::Idle);
            } else {
                assert_eq!(result, StepResult::AwaitDecision);
                assert!(engine.events().iter().any(|event| matches!(event,
                    ClientEvent::Revealed { cards, .. } if cards.len() == available)));
                assert_eq!(
                    engine.answer_choice(Answer::Indices(vec![0])),
                    StepResult::Idle
                );
            }
            assert_eq!(
                engine.committed().players[0].security.len(),
                usize::from(available > 0)
            );
            assert_eq!(
                engine.committed().players[0].hand.len(),
                available.saturating_sub(1)
            );
            assert!(
                engine.committed().players[0].battle.iter().any(|card| card
                    .stack()
                    .last()
                    .map(String::as_str)
                    == Some("BT6-100"))
            );
            if available == 2 {
                let security = engine
                    .events()
                    .iter()
                    .position(|event| {
                        matches!(
                            event,
                            ClientEvent::Moved {
                                from: Zone::DeckTop,
                                to: Zone::Security,
                                ..
                            }
                        )
                    })
                    .unwrap();
                let hand = engine
                    .events()
                    .iter()
                    .position(|event| {
                        matches!(
                            event,
                            ClientEvent::Moved {
                                from: Zone::DeckTop,
                                to: Zone::Hand,
                                ..
                            }
                        )
                    })
                    .unwrap();
                assert!(
                    security < hand,
                    "printed security placement precedes hand addition"
                );
                assert_eq!(
                    engine.committed().players[0].security.last().unwrap().card,
                    "ST1-04"
                );
                assert_eq!(engine.committed().players[0].hand, ["ST1-03"]);
            }
        }
    }

    #[test]
    fn blocked_security_placement_leaves_both_revealed_cards_for_hand() {
        let reg = Registry::new(vec![&CARD, &USER_YELLOW, &SEC, &HAND]);
        let mut game = main_game();
        game.no_effect_security_adds_for = Some(0);
        game.players[0].hand.push("BT6-100".into());
        game.players[0].battle.push(stack_of(1, &["T-UYEL"]));
        game.players[0].deck = vec!["HAND".into(), "SEC".into()];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![0])),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].security.is_empty());
        assert_eq!(engine.committed().players[0].hand, ["SEC", "HAND"]);
        assert!(engine.committed().players[0].deck.is_empty());
    }
}
