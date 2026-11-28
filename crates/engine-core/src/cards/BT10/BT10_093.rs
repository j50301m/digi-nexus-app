//! BT10-093 Yuu Amano（天野ユウ） — Purple Tamer, play cost 3, [General]/[Bagra Army].
//! Effect:
//!   [All Turns][Once Per Turn] When a purple card is placed under this Tamer, ＜Draw 1＞ and gain 1
//!     memory.
//!   [Your Turn][Once Per Turn] When you would play a level 4 or higher Digimon card with [Bagra Army]
//!     in its traits, by placing up to 3 purple Digimon cards from under your Tamers in the played
//!     Digimon card's digivolution cards, reduce the play cost of that Digimon by 2 for each card
//!     placed.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_093::STAGE_PROMPT;

fn placed_under_tamer(ctx: &Ctx) -> RunResult {
    let Event::PlacedUnderTamer { cards, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // Face-down cards have no colour to reference (§4-7-9).
    if !cards.iter().any(|card| {
        ctx.registry
            .get(card)
            .is_some_and(|d| d.printed_colors().contains(&Color::Purple))
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
    ]))
}

/// "a level 4 or higher Digimon card with [Bagra Army] in its traits".
fn bagra_lv4_plus(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l >= 4)
        && crate::card_query::catalog::bt10_093::TRAIT_EXACT_1.matches(&d)
}

static PLAY_STAGE: UnderTamerStage = UnderTamerStage {
    clause: CostClauseId::By(0),
    turn: TurnScope::YourTurn,
    played: bagra_lv4_plus,
    material: |d| {
        d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Purple)
    },
    max: 3,
    reduction_per_card: 2,
    prompt: &STAGE_PROMPT,
};

pub static CARD: CardDef = CardDef {
    number: "BT10-093",
    name: "天野ユウ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::GENERAL, crate::TypeTrait::BAGRA_ARMY],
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
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When a purple card is placed under this Tamer, ＜Draw 1＞ (Draw 1 card from your deck), and gain 1 memory.",
                "【お互いのターン】[ターンに1回]このテイマーの下に紫のカードが置かれたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）し、メモリー+1。",
                "【雙方回合】［每回合1次］此馴獸師的下面有放置紫色卡片時，《1抽》（從我方的卡組中抽取1張卡片），記憶體+1。",
                "【双方的回合】[每回合1次]当此驯兽师的下方放置了紫色卡牌时，《抽1张卡》（从我方的卡组上方抽取1张卡牌），且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you would play a level 4 or higher Digimon card with [Bagra Army] in its traits, by placing up to 3 purple Digimon cards from under your Tamers in the played Digimon card's digivolution cards, reduce the play cost of that Digimon by 2 for each card placed.",
                "【自分のターン】[ターンに1回]特徴に「バグラ軍」を持つLv.4以上の自分のデジモンカード1枚を登場させるとき、自分のテイマーの下の紫のデジモンカード3枚までをそのデジモンカードの進化元に置くことで、置いた1枚ごとに、支払う登場コスト-2。",
                "【我方回合】［每回合1次］使我方1張擁有「巴古拉軍」特徵Lv.4以上的數碼寶貝卡登場時，將我方馴獸師下面的紫色數碼寶貝卡至多3張放置在該數碼寶貝的進化元，每放置1張，耗費登場消耗值-2。",
                "【我方的回合】[每回合1次]当我方1张拥有“巴格拉军”特征且Lv.4或更高等级的数码宝贝卡牌将要登场时，可将我方驯兽师下方的最多3张紫色数码宝贝卡牌置于该数码宝贝卡牌的进化源中，每放置1张，使需支付的登场费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::PlacedUnderTamer,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| placed_under_tamer(ctx),
            },
        ),
        Effect::under_tamer_play(TurnScope::YourTurn, &PLAY_STAGE, 1, None),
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

    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        inst_stack(iid, &[card])
    }

    fn inst_stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // Drive M10: place a card under Yuu via Op::PlaceUnderTamer (the engine emits PlacedUnderTamer).
    // The op handler is `pub(super)` to `sim`, so we drive it via a tiny [Main] placer card.
    static PLACER: CardDef = CardDef {
        number: "T-PLACER",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                // place a fixed purple card (or red, set by the test trash) under the Tamer at iid 1.
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardUnderTamer {
                            player: ctx.controller,
                            trash_index: ctx.game.trash(ctx.controller).len().saturating_sub(1),
                            tamer: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn purple_placed_under_yuu_draws_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &RED, &FILLER, &PLACER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT10-093")); // Yuu
        g.players[0].battle.push(on_field(2, "T-PLACER")); // the placer
        g.players[0].trash = vec!["T-PUR".into()]; // the purple card the placer places
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // something for the M10 draw
        let before_hand = g.players[0].hand.len();
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // The placer placed T-PUR (top) under Yuu; M10 fires → draw 1 + gain 1.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .iter()
                .any(|x| x == "T-PUR"),
            "the purple card is under Yuu"
        );
        assert_eq!(c.players[0].hand.len(), before_hand + 1, "drew 1 (M10)");
        assert_eq!(
            crate::memory_from(c, 0) - before_mem,
            1,
            "gained 1 memory (M10)"
        );
    }

    #[test]
    fn non_purple_placed_does_not_fire() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &RED, &PLACER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT10-093"));
        g.players[0].battle.push(on_field(2, "T-PLACER"));
        g.players[0].trash = vec!["T-RED".into()]; // a RED card for the placer to place
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "a non-purple placement did not fire the draw"
        );
    }

    // A [Main] placer that stores the deck top FACE DOWN under the Tamer at iid 1 — the ST23
    // `Op::PlaceUnderTamerFacedownFromDeckTop` route (`under_cards.rs`, the face-down twin of the
    // op the PLACER above drives).
    static FD_PLACER: CardDef = CardDef {
        number: "T-FDPLACER",
        name: "Facedownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceUnderTamerFacedownFromDeckTop {
                            tamer: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    /// §4-7-9/10 + ruling ㉟ (round 4, lens 1 F4): a PURPLE card stored FACE DOWN under Yuu
    /// is not "a purple card placed under this Tamer" the effect can reference — the box does not
    /// fire, AND no `[Once Per Turn]` use is spent, so a face-up purple placement later in the same
    /// turn still fires. End-to-end through the engine and the real face-down op.
    ///
    #[test]
    fn a_purple_card_stored_face_down_is_not_referenceable_and_spends_no_use() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &FILLER, &PLACER, &FD_PLACER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT10-093")); // Yuu
        g.players[0].battle.push(on_field(2, "T-PLACER")); // face-up placer
        g.players[0].battle.push(on_field(3, "T-FDPLACER")); // face-down placer
        // Deck top (the Vec tail) is the purple card FD_PLACER stores face down; the trash holds
        // the one PLACER puts under face up afterwards. Filler below so a draw has a source.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-PUR".into()];
        g.players[0].trash = vec!["T-PUR".into()];
        let before_hand = g.players[0].hand.len();
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let yuu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Yuu is still on the field");
        assert_eq!(
            yuu.stored_facedown(),
            &["T-PUR".to_string()],
            "the purple card really is the one stored face down"
        );
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "§4-7-9/10: the stored card has no card information, so \"a purple card\" cannot be \
             answered and the box does not draw"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem,
            "and does not gain memory"
        );
        assert_eq!(
            c.used_counts()
                .iter()
                .find(|((_, card, index), _)| card == "BT10-093" && *index == 0)
                .map(|(_, count)| count)
                .copied()
                .unwrap_or(0),
            0,
            "a box that did not fire spent no [Once Per Turn] use (§15-14-1: the subject is an \
             activation)"
        );
        // Same turn, a FACE-UP purple placement: the use is still available, so it fires.
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            before_hand + 1,
            "the face-up purple placement fires: the earlier face-down one left the use unspent"
        );
        assert_eq!(
            c.used_counts()
                .iter()
                .find(|((_, card, index), _)| card == "BT10-093" && *index == 0)
                .map(|(_, count)| count)
                .copied()
                .unwrap_or(0),
            1,
            "now the one use is spent"
        );
    }

    // A level 4+ [Bagra Army] Digimon (the box1 play trigger).
    static BAGRA4: CardDef = CardDef {
        number: "T-BG4",
        name: "バグラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        ..CardDef::EMPTY
    };

    #[test]
    fn staging_selection_sets_order_and_pays_for_actual_copies_in_one_answer() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &FILLER, &BAGRA4, &TAMER]);
        let mut g = game();
        g.memory = 10;
        g.players[0].battle = vec![
            on_field(1, CARD.number),
            inst_stack(2, &[PURPLE.number, FILLER.number, TAMER.number]),
            inst_stack(3, &[PURPLE.number, TAMER.number]),
        ];
        g.players[0].hand = vec![BAGRA4.number.into()];
        let mut e = Engine::new(g, &reg);
        let copy_id = |slot: &crate::StackCard| {
            serde_json::to_value(&slot.card).unwrap()["identity"]["cid"].clone()
        };
        let first = copy_id(&e.committed().players[0].battle[1].slots()[0]);
        let second = copy_id(&e.committed().players[0].battle[2].slots()[0]);
        assert_ne!(
            first, second,
            "same-number materials are distinct physical copies"
        );
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap();
        assert!(matches!(
            decision.kind.selection_kind(),
            DecisionKind::ChooseCards { min: 0, max: 3, .. }
        ));
        assert_eq!(decision.prompt.selection_order, vec![0, 1, 2]);
        assert_eq!(e.game().players[0].battle[1].slots().len(), 3);
        assert_eq!(e.game().players[0].battle[2].slots().len(), 2);
        let snapshot = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&snapshot).unwrap(), &reg);
        for engine in [&mut e, &mut restored] {
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![2, 0])),
                StepResult::Idle,
                "material selection also supplies order; no second question"
            );
            let state = engine.committed();
            let played = state.players[0]
                .battle
                .iter()
                .find(|inst| inst.stack_top().map(String::as_str) == Some(BAGRA4.number))
                .unwrap();
            assert_eq!(
                played
                    .slots()
                    .iter()
                    .take(2)
                    .map(copy_id)
                    .collect::<Vec<_>>(),
                vec![first.clone(), second.clone()],
                "selected top-to-bottom, stored bottom-to-top"
            );
            assert_eq!(
                state.players[0].battle[1].stack(),
                vec![FILLER.number, TAMER.number]
            );
            assert_eq!(state.players[0].battle[2].stack(), vec![TAMER.number]);
            assert_eq!(state.memory, 8, "pay 6 minus 2 per staged card");
            assert_eq!(
                state
                    .used_counts()
                    .iter()
                    .find(|((_, card, index), _)| card == CARD.number && *index == 1)
                    .map(|(_, count)| *count),
                Some(1)
            );
        }
        assert_eq!(
            serde_json::to_value(e.committed()).unwrap(),
            serde_json::to_value(restored.committed()).unwrap()
        );
    }

    // box1 M9e: playing a Lv.4+ [Bagra Army] Digimon stages purple under-Tamer cards into its stack and
    // reduces the play cost by 2 each.
    #[test]
    fn would_play_stages_under_tamer_and_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &BAGRA4, &TAMER]);
        let mut g = game();
        g.memory = 10; // deep on p0 side so paying never flips the turn
        g.players[0].battle.push(on_field(1, "BT10-093")); // Yuu (the WouldBePlayed responder)
        // A Tamer storing two purple Digimon (under-Tamer staging candidates).
        g.players[0]
            .battle
            .push(inst_stack(2, &["T-PUR", "T-PUR", "T-TAM"]));
        g.players[0].hand = vec!["T-BG4".into()]; // play cost 6
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // stage both stored purple cards (offsets 0,1).
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Played Bagramon with the 2 staged purple cards as its bottom digivolution cards.
        let bagra = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-BG4"))
            .expect("Bagramon played");
        assert_eq!(
            bagra.stack().len(),
            3,
            "2 staged under-cards + the played top"
        );
        // The Tamer lost its 2 stored cards.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TAM".to_string()],
            "staged cards removed from under the Tamer"
        );
        // Cost 6 − 2*2 = 2 paid.
        assert_eq!(
            before - c.memory,
            2,
            "play cost reduced by 2 per staged card"
        );
    }

    #[test]
    fn security_plays_yuu_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT10-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-093")),
            "Yuu played from security for free"
        );
    }
}
