//! BT16-063 Shakkoumon（シャッコウモン） — Digimon / Black,Yellow / Lv.5 / DP 8000 / play 8 / Ultimate / Free
//! Traits: Mutant · (Rule) Angel
//! Digivolve: Black,Yellow Lv.4: Cost 4.
//! [Special Digivolution Condition] [DNA Digivolution] Black Lv.4 + yellow Lv.4: Cost 0 — digivolve
//!   unsuspended with the 2 specified Digimon stacked on top of each other.
//! [Effect]
//!   ＜Partition (black Lv.4 & yellow Lv.4)＞
//!   [When Digivolving] Until the end of your opponent's turn, this Digimon isn't affected by the
//!     effects of their Digimon. Then, if DNA digivolving, place 1 of your opponent's Digimon with as
//!     high or lower a level as the number of cards in your or their security stack at the bottom of
//!     their security stack.
//!   (Rule) Trait: Has [Angel] type.
//! [Inherited] ＜Partition (black Lv.4 & yellow Lv.4)＞ (…replay both specified cards on a non-effect /
//!   non-battle leave.)
//! [Security] (none)
//! Q&A: Q2651 — the "isn't affected by their Digimon's effects" part activates even on a non-DNA
//!   digivolve; only the "place at security bottom" part requires DNA digivolving. Q2652 — the level
//!   threshold is the count of EITHER your OR their security stack (not the total). Q2653 — it is
//!   MANDATORY: if an opponent Digimon's level ≤ EITHER count, it must be placed (so the threshold is
//!   the MAX of the two security counts).

use crate::cards::prelude::*;

/// The ＜Partition＞ spec-set — shared by the printed top icon and the inherited
/// keyword grant (one source of truth for both boxes).
static SPECS: [PartitionSpec; 2] = [
    PartitionSpec {
        colors: &[Color::Black],
        level: Some(4),
        name: None,
    },
    PartitionSpec {
        colors: &[Color::Yellow],
        level: Some(4),
        name: None,
    },
];

use crate::decision::prompt::catalog::bt16_063::PLACE_PICK;

/// `[When Digivolving]`: grant SELF immunity to opponent Digimon effects until their turn ends; then,
/// if DNA digivolving, place 1 low-level opponent Digimon at the bottom of their security stack.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::GrantImmunity {
            targets: vec![me],
            immunity: Immunity::OpponentDigimonEffects,
            duration: until_their_turn_end(ctx),
        }],
        |ctx, _| place_after_immunity(ctx),
    ))
}

fn place_after_immunity(ctx: &Ctx) -> RunResult {
    if !matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        return Ok(Outcome::Nothing);
    }
    let threshold = ctx
        .game
        .security_len(ctx.controller)
        .max(ctx.game.security_len(1 - ctx.controller)) as u8;
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(threshold),
        false,
        &PLACE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
        iid,
        top: false,
        face_up: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-063",
    name: "シャッコウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Black),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Yellow),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    rule_traits: &["天使型"],
    properties: &[Property::Partition { specs: &SPECS }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Until the end of your opponent's turn, this Digimon isn't affected by the effects of their Digimon. Then, if DNA digivolving, place 1 of your opponent's Digimon with as high or lower a level as the number of cards in your or their security stack at the bottom of their security stack.",
            "【進化時】相手のターン終了まで、このデジモンは相手のデジモンの効果を受けない。その後、ジョグレス進化していたなら、自分/相手のセキュリティの枚数以下のLv.の相手のデジモン1体を相手のセキュリティの下に置く。",
            "【進化時】在對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響。之後，若進行合體進化，將對方1隻Lv.低於等於我方/對方安全區卡片張數的數碼寶貝放置在對方安全區下面。",
            "【进化时】直到对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响。此后，若进行了合步进化，则将对方1只Lv.数值不高于我方/对方安防卡牌张数的数码宝贝置于对方安防区最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    // [Inherited] ＜Partition＞ — the keyword grant onto the HOST (the same `SPECS` as the
    // printed icon), so the reaction still fires while this card is a digivolution card.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Partition { specs: &SPECS })],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLK4: CardDef = CardDef {
        number: "T-K4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static YEL4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_L3: CardDef = CardDef {
        number: "T-OL3",
        name: "OppL3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_L6: CardDef = CardDef {
        number: "T-OL6",
        name: "OppL6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SECCARD: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_rule_angel_trait() {
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "天使型"),
            "(Rule) [Angel]"
        );
    }

    // DNA digivolve: grant self immunity + place a low-level opp at security bottom. With 3 of my
    // security cards, an opp Lv.3 (≤3) is placed; an opp Lv.6 (>3) is NOT a target.
    #[test]
    fn dna_digivolve_grants_immunity_and_places_low_level_opp() {
        let reg = Registry::new(vec![&CARD, &BLK4, &YEL4, &OPP_L3, &OPP_L6, &SECCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-K4"])); // black Lv.4 source
        g.players[0].battle.push(inst(2, &["T-Y4"])); // yellow Lv.4 source
        g.players[0].hand = vec!["BT16-063".into()];
        g.players[0].deck = vec!["T-K4".into(); 3];
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()]; // my count = 3
        g.players[1].security = vec!["T-SEC".into()]; // their count = 1 → threshold = max(3,1) = 3
        g.players[1].battle.push(inst(9, &["T-OL3"])); // Lv.3 ≤ 3 → a target
        g.players[1].battle.push(inst(10, &["T-OL6"])); // Lv.6 > 3 → NOT a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut offered = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let shakkoumon = e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.stack_top().map(String::as_str) == Some("BT16-063"))
                        .unwrap();
                    assert!(
                        crate::collect_modifiers(e.game(), &reg, shakkoumon.iid)
                            .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
                    );
                    offered = options.clone();
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            offered.contains(&9) && !offered.contains(&10),
            "only the Lv.3 opp (≤ threshold 3) is offered"
        );
        let c = e.committed();
        // §8-2-2: DNA digivolve merges the two sources into a NEW instance at `next_iid` (== 50 here),
        // not reusing a source iid — that fresh Shakkoumon is the one granted the immunity.
        let dna_iid = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT16-063"))
            .expect("Shakkoumon on the field")
            .iid;
        assert_eq!(dna_iid, 50, "the DNA result took next_iid");
        assert!(
            crate::collect_modifiers(c, &reg, dna_iid)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "Shakkoumon is immune to opponent Digimon effects"
        );
        // The Lv.3 opp left the field (placed under their security).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the Lv.3 opp was placed in security"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "placed at the bottom of their security stack"
        );
    }

    // ＜Partition＞ replay on a non-effect / non-battle leave.
    #[test]
    fn partition_replays_both_materials() {
        static BOUNCER: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLK4, &YEL4, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-K4", "T-Y4", "BT16-063"]));
        g.players[1].battle.push(inst(20, &["T-BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().unwrap().kind.selection_kind() {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(kind);
                    e.answer_choice(answer)
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shakkoumon still left"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-K4".to_string()]),
            "black material back"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-Y4".to_string()]),
            "yellow material back"
        );
    }

    // box2 ＜Partition＞ (Inherited): fires the same way when Shakkoumon is buried under another card.
    #[test]
    fn partition_inherited_fires_when_buried() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        static BOUNCER: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLK4, &YEL4, &BOUNCER, &TOP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-K4", "T-Y4", "BT16-063", "T-TOP"]));
        g.players[1].battle.push(inst(20, &["T-BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut partition_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseMaterials { optional: true, .. }
            ) {
                partition_gate_seen = true;
            }
            r = match e.decision().unwrap().kind.selection_kind() {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(kind);
                    e.answer_choice(answer)
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            partition_gate_seen,
            "the ＜Partition＞ replay gate was offered while buried"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-K4".to_string()]),
            "black material back"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-Y4".to_string()]),
            "yellow material back"
        );
    }
    #[test]
    fn ordinary_digivolution_grants_immunity_without_security_placement() {
        let reg = Registry::new(vec![&CARD, &BLK4, &OPP_L3, &SECCARD]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &[BLK4.number]));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![SECCARD.number.into()];
        g.players[0].security = vec![SECCARD.number.into(); 3];
        g.players[1].battle.push(inst(9, &[OPP_L3.number]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 9));
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PBT16063A1",
            name: "PartmonA1",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PBT16063A2",
            name: "PartmonA2",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PBT16063B",
            name: "Partmon3B",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PBT16063F",
            name: "Partmon3F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PBT16063BNC",
            name: "Partbouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PART_A1,
            &PART_A2,
            &PART_B,
            &PART_FILL,
            &PART_BOUNCER,
        ]);
        let mk = |iid: crate::Iid, cards: &[&str]| {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        };
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their effect makes the host leave
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(mk(
            1,
            &[
                "PBT16063F",
                "PBT16063A1",
                "PBT16063A2",
                "PBT16063B",
                "BT16-063",
            ],
        ));
        g.players[1].battle.push(mk(20, &["PBT16063BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options,
                    constraints,
                    min,
                    ..
                } if options.contains(&"PBT16063A1".to_string())
                    && options.contains(&"PBT16063A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| {
                            card.as_str() == "PBT16063A1" || card.as_str() == "PBT16063A2"
                        })
                        .cloned()
                        .collect();
                    let chosen = options
                        .iter()
                        .position(|card| card == "PBT16063A2")
                        .unwrap();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["PBT16063A1".to_string(), "PBT16063A2".to_string()],
            "both cards the slot admits were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16063A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16063A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16063B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }
}
