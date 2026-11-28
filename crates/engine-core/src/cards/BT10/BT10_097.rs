//! BT10-097 Blazing Memory Boost!（ブレイジング・メモリーブースト！！） — Blue Option, play cost 5, [Blue Flare].
//! Effect: [Main] Reveal the top 6 cards of your deck. You may add 2 cards with [Blue Flare] in their
//!         traits among them to your hand, and play 1 [Kiriha Aonuma] among them without paying its
//!         memory cost. Place the rest at the bottom of your deck in any order. Then, place this card
//!         in your Battle Area.
//!         [Main] ＜Delay＞ (By trashing this card in your battle area, activate the effect below. You
//!         can't activate this effect the turn this card enters play.)
//!         ・Gain 2 memory.
//! Inherited: (none)
//! Security: [Security] Place this card in its owner's battle area.
//!
//! A8 ＜Delay＞ (ST12-15 shape). Boxes:
//!
//! - The public batch routes the selected adds to hand, plays Kiriha directly after Would,
//!   returns the remainder, then places this Option. Public cards never pass through a fake hand.
//!
//! References: Q2032, Q2033, Q2111, §15-10-2-1, §15-10-2-2, §15-9-2-2.

use crate::card_query::catalog::bt10_097 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_097::GROUP_BLUE_FLARE_ADD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_097::GROUP_PLAY_KIRIHA;

// The counts live in the pick window, not here: §15-10-2-1 fixes them at as many as possible, and a
// gate that names "2" makes a player with 1 legal card decline an effect that would still work.
// The play is stated as conditional for the same reason it is one: Kiriha is itself [Blue Flare],
// so a reveal holding no more than the add takes leaves nothing to play (Q2032), and a gate that
// promised it would be selling something the board cannot deliver.

use crate::decision::prompt::catalog::bt10_097::ADD_PICK;
use crate::decision::prompt::catalog::bt10_097::DELAY_GATE;
use crate::decision::prompt::catalog::bt10_097::PLAY_KIRIHA_PICK;

/// "a card with [Blue Flare] in its traits" — the add predicate (rule-trait view, A7-aware).
fn blue_flare(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt10_097::TRAIT_EXACT_1.matches(&d)
}
/// "1 [Kiriha Aonuma]" — alias-aware name.
fn kiriha(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn reveal_blaze(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        6,
        RevealRemainder::DeckBottom,
        route_blaze,
    ))
}

fn route_blaze(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    // "You may add 2 …, and play 1 [Kiriha Aonuma]" — ONE yes/no over both processings
    // (§15-9-2-2); past it each count is fixed at as many as possible (§15-10-2-1, Q2033: do as
    // much as it can). Kiriha is itself [Blue Flare], so an empty add pool is an empty play pool.
    // ONE window carries the two roles over the same reveal, and Q2032 is its
    // cross-role exclusion: a Kiriha taken by the add cannot also be played. The play role's
    // min is drained with the pool, so taking the last Kiriha into the hand leaves it empty.
    let add_eligible = revealed_offsets_where(&reveal, blue_flare);
    let kiriha_eligible = revealed_offsets_where(&reveal, kiriha);
    let add_cap = add_eligible.len().min(2) as u8;
    // The gate is the point where the effect is spent, and it is asked ABOUT the reveal — so the
    // reveal rides with it. Asked bare, the player answered before seeing a single one of the six
    // cards they were being asked about.
    let sets = ctx.for_play_role(
        ctx.controller,
        CardZone::Deck,
        1,
        ctx.pick_optional_roles_from_revealed_prompt(
            &reveal,
            vec![
                RevealRoleSpec {
                    label: ADD_PICK.clone(),
                    groups: vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_BLUE_FLARE_ADD.clone()),
                        eligible: add_eligible,
                        min: add_cap,
                        max: add_cap,
                    }],
                },
                RevealRoleSpec {
                    label: PLAY_KIRIHA_PICK.clone(),
                    groups: vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_PLAY_KIRIHA.clone()),
                        eligible: kiriha_eligible,
                        min: 1,
                        max: 1,
                    }],
                },
            ],
            &REVEAL_ROLES_WINDOW,
        ),
    )?;
    let add_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
    let play_kiriha_offset: Option<DeckOffset> = sets.get(1).and_then(|s| s.first().copied());

    let mut ops = Vec::new();
    if !add_offsets.is_empty() {
        ops.push(Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: add_offsets,
        });
    }
    if let Some(offset) = play_kiriha_offset {
        ops.push(Op::PlayRevealedCard {
            batch: batch.clone(),
            offset,
            trigger_on_play: true,
            enters_suspended: false,
        });
    }
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: Vec::new(),
    });
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// In-battle ＜Delay＞ payload: trash this Option (the cost), then gain 2 memory.
const DELAY_PAYLOAD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: "by trashing this card" is optional — the gate is the run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
};

/// `[Security]`: place this card in the owner's battle area.
fn security_place(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-097",
    name: "ブレイジング・メモリーブースト！！",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::BLUE_FLARE],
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
                "【安防】此卡牌置于战斗区。",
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
                "[Main] Reveal the top 6 cards of your deck. You may add 2 cards with [Blue Flare] in their traits among them to your hand, and play 1 [Kiriha Aonuma] among them without paying its memory cost. Place the rest at the bottom of your deck in any order. Then, place this card in your Battle Area.",
                "【メイン】自分のデッキの上から6枚オープンする。その中の特徴に「ブルーフレア」を持つカード2枚を手札に加え、「蒼沼キリハ」1枚をコストを支払わずに登場できる。残りは好きな順番でデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開6張卡片。將其中2張擁有「Blue Flare」特徵的卡片加入手牌、1張「蒼沼桐葉」不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的6张卡牌。可以将其中2张拥有“蓝色闪耀”特征的卡牌加入手牌，不支付费用登场1张“苍沼切羽”。剩余的卡牌可自选顺序放回卡组最下方。此后，此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞ (By trashing this card in your battle area, activate the effect below. You can't activate this effect the turn this card enters play.)・Gain 2 memory.",
                "【メイン】≪ディレイ≫（バトルエリアのこのカードを破棄することで、以下の効果を発揮する。この効果はこのカードを置いたターンには発揮できない）・メモリー+2。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・記憶體+2。",
                "【主要】《延迟》（可从战斗区中丢弃此卡牌并发动以下效果。此效果无法在放置此卡牌的回合中发动）\n・内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_blaze(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PAYLOAD_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    static TEST_ACTIVATION: crate::PromptText =
        crate::PromptText::new("Draw?", "ドロー？", "抽牌？", "抽卡？");
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Blue Flare]-trait card (an add candidate).
    static BF: CardDef = CardDef {
        number: "T-BF",
        name: "Blueフレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    // [Kiriha Aonuma] — a [Blue Flare] Tamer (playable).
    static KIRIHA: CardDef = CardDef {
        number: "T-KIRIHA",
        name: "蒼沼キリハ",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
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

    /// The board both `[Main]` tests use: the Option in hand and a deck whose top six are
    /// Kiriha, two [Blue Flare] cards and three blanks.
    fn reveal_board() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-BLU")); // §4-22 colour source
        g.players[0].hand = vec!["BT10-097".into()];
        // deck top (tail) → offset0 = KIRIHA, offset1 = BF, offset2 = BF, then 3 OTHER (deck bottom).
        g.players[0].deck = vec![
            "T-OTH".into(),
            "T-OTH".into(),
            "T-OTH".into(),
            "T-BF".into(),
            "T-BF".into(),
            "T-KIRIHA".into(),
        ];
        g
    }

    // [Main]: add 2 [Blue Flare] cards, play 1 [Kiriha Aonuma], rest to deck bottom, place self.
    #[test]
    fn main_adds_two_plays_kiriha_places_self() {
        let reg = Registry::new(vec![&CARD, &BLUE, &BF, &KIRIHA, &OTHER]);
        let g = reveal_board();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ONE window: ADD the two BF cards (NOT Kiriha) and PLAY the Kiriha.
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    let adds: Vec<usize> = options
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| *c == "T-BF")
                        .map(|(i, _)| i)
                        .collect();
                    let kiriha = options
                        .iter()
                        .position(|c| c == "T-KIRIHA")
                        .expect("Kiriha revealed");
                    e.answer_choice(Answer::RoleIndices(vec![adds, vec![kiriha]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Two BF cards added to hand.
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-BF").count(),
            2,
            "added 2 [Blue Flare]"
        );
        // Kiriha was played to the field (entered as a Tamer).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-KIRIHA")),
            "[Kiriha Aonuma] played free"
        );
        // The Option lands in the battle area (＜Delay＞ carrier).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-097")),
            "the Option is the ＜Delay＞ carrier"
        );
    }

    // The gate spends the effect and is asked ABOUT the reveal, so the six cards must ride with
    // it — bare, the player answers before seeing one of them.
    #[test]
    fn the_gate_shows_the_cards_it_is_asked_about() {
        let reg = Registry::new(vec![&CARD, &BLUE, &BF, &KIRIHA, &OTHER]);
        let g = reveal_board();
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut on_screen: Option<usize> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseRevealedRoles {
                    roles, optional, ..
                } => {
                    assert!(optional);
                    on_screen = Some(d.prompt.revealed.len());
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "public slots are held, not drawable"
                    );
                    assert!(e.game().players[0].hand.is_empty());
                    resume_with_reveal_order(
                        &mut e,
                        Answer::RoleIndices(roles.iter().map(|_| vec![]).collect()),
                    ) // declining ends the run here
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            on_screen,
            Some(6),
            "the gate must carry the six revealed cards it is asked about"
        );
    }

    // ＜Delay＞: a card placed on a prior turn can be trashed to gain 2 memory.
    #[test]
    fn delay_gains_two_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        let mut opt = inst(1, "BT10-097").with_effect_placement();
        opt.entered_turn = 1; // ＜Delay＞ unlocked next turn
        g.players[0].battle.push(opt);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // ＜Delay＞ gate
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Option trashed"
        );
        assert_eq!(crate::memory_from(c, 0), 2, "gained 2 memory");
    }

    // [Security]: places the Option in the owner's battle area.
    #[test]
    fn security_places_self() {
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-BLU"));
        g.players[0].security = vec!["BT10-097".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-097")),
            "[Security] placed the Option in p0's battle area"
        );
    }

    // §15-7-4: declining the ＜Delay＞ gate trashes nothing and gains no memory.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        let mut opt = inst(1, "BT10-097").with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option is still in the battle area"
        );
        assert_eq!(crate::memory_from(c, 0), 0, "no memory gained");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ is still declarable"
        );
    }
    #[test]
    fn owned_play_keeps_remainder_until_would_finishes_and_parks_on_play() {
        static DRAWING_KIRIHA: CardDef = CardDef {
            number: "T-KIRIHA",
            name: "蒼沼キリハ",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            traits: &[crate::TypeTrait::BLUE_FLARE],
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static WATCHER: CardDef = CardDef {
            number: "T-58-WATCH",
            name: "Would observer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !matches!(ctx.event.single_play(), Some((_, card)) if card == "T-KIRIHA")
                        {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        if !ctx.activation_gate(&PromptRef::fixture((TEST_ACTIVATION).clone()))? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE, &BF, &DRAWING_KIRIHA, &OTHER, &WATCHER]);
        let mut g = reveal_board();
        g.players[0].battle.push(inst(2, WATCHER.number));
        g.players[0].deck.insert(0, BLUE.number.into());
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(action);
        let mut saw_would = false;
        for _ in 0..30 {
            if r == StepResult::Idle {
                break;
            }
            let d = e.decision().unwrap().clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    let adds = options
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| c.as_str() == "T-BF")
                        .map(|(i, _)| i)
                        .collect();
                    let play = options.iter().position(|c| c == "T-KIRIHA").unwrap();
                    e.answer_choice(Answer::RoleIndices(vec![adds, vec![play]]))
                }
                DecisionKind::YesNo if d.prompt.source.as_deref() == Some(WATCHER.number) => {
                    saw_would = true;
                    assert_eq!(e.game().players[0].hand, ["T-BF", "T-BF"]);
                    assert_eq!(e.game().players[0].deck, ["T-BLU"]);
                    assert!(
                        !e.game().players[0]
                            .battle
                            .iter()
                            .any(|i| i.stack_top().is_some_and(|c| c == "T-KIRIHA"))
                    );
                    let before = e.game().clone();
                    assert_eq!(
                        e.answer_choice(Answer::Iids(vec![999])),
                        StepResult::AwaitDecision
                    );
                    assert!(e.game().board_equals(&before));
                    assert_eq!(e.decision().unwrap(), &d);
                    e = Engine::restore(e.snapshot(), &reg);
                    assert!(e.game().board_equals(&before));
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_would);
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand,
            ["T-BF", "T-BF", "T-BLU", "T-OTH"]
        );
        assert_eq!(e.committed().players[0].deck, ["T-OTH", "T-OTH"]);
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().is_some_and(|c| c == "T-KIRIHA"))
                .count(),
            1
        );
        let events = e.events();
        let draws: Vec<_> = events
            .iter()
            .enumerate()
            .filter_map(|(i, e)| matches!(e, ClientEvent::Drew { player: 0, .. }).then_some(i))
            .collect();
        let played = events.iter().position(|e| matches!(e, ClientEvent::Played { card, .. } if card.card.as_deref() == Some("T-KIRIHA"))).unwrap();
        let rest = events
            .iter()
            .position(|e| {
                matches!(
                    e,
                    ClientEvent::Moved {
                        from: Zone::DeckTop,
                        to: Zone::DeckBottom,
                        ..
                    }
                )
            })
            .unwrap();
        assert_eq!(draws.len(), 2);
        assert!(draws[0] < played && played < rest && rest < draws[1]);
    }
}
