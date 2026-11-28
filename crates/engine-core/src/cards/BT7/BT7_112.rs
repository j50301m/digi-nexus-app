//! BT7-112 Susanoomon（スサノオモン） — White Digimon, Lv.7, DP 15000, play cost 15, Mega, [Shaman], Vaccine.
//! Digivolve: (Multicolor) Lv.6: Cost 7.
//! Effect: You may digivolve this card from your hand onto one of your Tamers as if the Tamer is a
//!         level 6 Digimon by placing 10 Tamer cards and/or cards with [Hybrid] in their traits from
//!         your hand and/or trash at the bottom of your deck in any order.
//!         ＜Security Attack +2＞ (This Digimon checks 2 additional security cards.)
//!         [When Digivolving] Delete 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - M2 Spirit Evolution (PLACE-CARDS cost + as-if-Lv.6 + ANY colour): `digivolve_onto_tamer` with
//!   `color: None` (ANY-colour Tamer), `level: 6` (treat the Tamer as a Lv.6 Digimon), and
//!   `SpiritCost::PlaceCards { count: 10, pred = Tamer-or-[Hybrid] }`. The cost is paid at the
//!   digivolve choke: the controller places EXACTLY 10 (Q1684 all-or-none) matching cards from
//!   hand+trash (Q1682-1683 any mix) at the deck bottom, REVEALED (Q1691); the printed memory cost
//!   still applies after the Would window. The
//!   line is legal only when ≥10 eligible cards exist. The whole standard digivolve machinery is
//!   reused (Q1681 mandatory once declared; §8-1-3 draw; Q1689 a Tamer played this turn can't attack).
//! - `properties` ＜Security Attack +2＞: a printed always-on keyword.
//! - effect[0] `[When Digivolving]`: a mandatory labeled delete of 1 opponent Digimon (skip if none).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_112::DELETE_PICK;

/// "Tamer cards and/or cards with [Hybrid] in their traits" — the spirit place-cost predicate
/// (printed traits; a hand/trash card has no instance, so the printed `traits` are the truth).
fn tamer_or_hybrid(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        || crate::card_query::catalog::bt7_112::TRAIT_EXACT_1.matches(&d)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT7-112",
    name: "スサノオモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    // The printed Lv.6 line is "Multicolor" (no specific colour) — modelled as an unconstrained
    // colour line (`colors: &[]`). Spirit Evolution pays its permission cost, then uses this line.
    digivolve: &[DigivolveReq {
        colors: &[],
        level: Some(6),
        cost: 7,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SHAMAN],
    properties: &[Property::SecurityAttack(2)],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 6 },
        color: None, // ANY-colour Tamer

        cost: SpiritCost::PlaceCards {
            count: 10,
            pred: tamer_or_hybrid,
        },
        names: &[],

        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Delete 1 of your opponent's Digimon.",
            "【進化時】相手のデジモン1体を消滅させる。",
            "【進化時】消滅對方1隻數碼寶貝。",
            "【进化时】消灭对方的1只数码宝贝。",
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Anytamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue], // A non-white Tamer still meets the unrestricted-colour condition.
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M2: spirit-evolve Susanoomon onto a (blue) Tamer by placing 10 Tamer/[Hybrid] cards from
    // hand+trash at the deck bottom, then paying the printed memory cost before When Digivolving.
    #[test]
    fn spirit_evolves_by_placing_ten_then_deletes() {
        let reg = Registry::new(vec![&CARD, &TAMER, &HYBRID, &FILLER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TMR"])); // the Tamer to spirit-evolve onto
        // 7 [Hybrid] in hand + 1 Susanoomon; 5 Tamers in trash → 12 eligible (a REAL 10-of-12 pick).
        g.players[0].hand = vec![
            "BT7-112".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
        ];
        g.players[0].trash = vec![
            "T-TMR".into(),
            "T-TMR".into(),
            "T-TMR".into(),
            "T-TMR".into(),
            "T-TMR".into(),
        ];
        g.players[0].deck = vec!["T-FIL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"])); // delete target
        let deck_before = g.players[0].deck.len();
        let hand_before = g.players[0].hand.len();
        let trash_before = g.players[0].trash.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut placed = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => {
                    // The place-10 cost: choose EXACTLY 10 of the 12 eligible candidates (Q1684).
                    assert_eq!((min, max), (10, 10), "place EXACTLY 10 (Q1684)");
                    assert_eq!(
                        options.len(),
                        12,
                        "12 eligible Tamer/[Hybrid] across hand+trash"
                    );
                    placed = true;
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices((0..10).collect()),
                    ) // first 10 (7 hand Hybrid + 3 trash)
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert!(placed, "the place-10 cost was charged");
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let stacked = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("stack");
        assert_eq!(
            stacked.stack(),
            vec!["T-TMR".to_string(), "BT7-112".to_string()],
            "Susanoomon stacked onto the Tamer"
        );
        // Returning ten cards permits this evolution; its printed memory cost still applies.
        assert_eq!(
            crate::memory_from(c, 0),
            -3,
            "the printed cost of seven is paid"
        );
        // 10 cards left hand+trash to the deck bottom; the deck grew by 10 (minus the 1 drawn).
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 10 - 1,
            "10 placed, 1 drawn"
        );
        // hand_before included the played Susanoomon (1) + 7 Hybrid; 7 Hybrid placed → hand has the
        // §8-1-3-drawn filler only; 3 of the 5 trash Tamers placed → 2 remain.
        assert_eq!(
            c.players[0].hand.len() + c.players[0].trash.len(),
            (hand_before - 1) + trash_before - 10 + 1, // −played, −10 placed, +1 drawn
            "net hand+trash change = −10 placed + 1 drawn (minus the played Susanoomon)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "foe deleted [When Digivolving]"
        );
    }

    #[test]
    fn spirit_materials_are_paid_before_the_would_window() {
        static OBSERVER: CardDef = CardDef {
            number: "T-SPIRIT-WOULD",
            name: "Spirit window observer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if ctx.pick_yesno_prompt(&DELETE_PICK)? {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: ctx.controller,
                                    delta: 1,
                                },
                            ]))
                        } else {
                            Ok(crate::OutcomeData::Nothing)
                        }
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &HYBRID, &FILLER, &OBSERVER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.players[0].battle = vec![inst(1, &[TAMER.number]), inst(2, &[OBSERVER.number])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![HYBRID.number.into(); 10];
        g.players[0].deck = vec![FILLER.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }
            ),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            &e.decision().unwrap().kind,
            DecisionKind::ChooseDigimon { options, .. } if options == &vec![1, 2]
        ));
        assert!(
            e.game().players[0].trash.is_empty(),
            "all ten materials moved before Would asks"
        );
        assert_eq!(e.game().players[0].deck.len(), 11);
        assert_eq!(
            e.game().players[0].battle[0].stack(),
            &[TAMER.number.to_string()]
        );
        assert_eq!(e.game().memory, 10, "memory payment has not happened yet");
        assert_eq!(
            crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert!(matches!(e.decision().unwrap().kind, DecisionKind::YesNo));
        assert!(e.game().players[0].trash.is_empty());
        assert_eq!(e.game().memory, 10);
        assert_eq!(
            crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 3);
        assert_eq!(
            e.committed().players[0].hand,
            vec![FILLER.number.to_string()]
        );
    }

    #[test]
    fn placement_permission_keeps_normal_source_and_effect_fixed_source_choices() {
        let reg = Registry::new(vec![&CARD, &TAMER, &HYBRID, &FILLER, &FOE]);
        let initial = || {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 10;
            game.players[0].battle = vec![inst(1, &[TAMER.number]), inst(2, &[FOE.number])];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].trash = vec![HYBRID.number.into(); 10];
            game.players[0].deck = vec![FILLER.number.into()];
            game
        };
        // Q1685: paying the ten-card permission still allows the normal Digimon source.
        // Declining that permission leaves the ordinary source available without moving costs.
        for pay in [false, true] {
            let mut engine = Engine::new(initial(), &reg);
            assert_eq!(
                crate::cards::common::act_with_placement_order(
                    &mut engine,
                    Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1
                    }
                ),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                engine.decision().unwrap().kind,
                DecisionKind::YesNo
            ));
            let result =
                crate::cards::common::resume_with_placement_order(&mut engine, Answer::Bool(pay));
            if pay {
                assert_eq!(result, StepResult::AwaitDecision);
                assert!(matches!(&engine.decision().unwrap().kind,
                    DecisionKind::ChooseDigimon { options, .. } if options == &vec![1, 2]));
                assert!(engine.game().players[0].trash.is_empty());
                assert_eq!(
                    crate::cards::common::resume_with_placement_order(
                        &mut engine,
                        Answer::Iids(vec![2])
                    ),
                    StepResult::Idle
                );
            } else {
                assert_eq!(result, StepResult::Idle);
            }
            assert_eq!(engine.committed().memory, 3);
            assert_eq!(
                engine.committed().players[0].trash.len(),
                if pay { 0 } else { 10 }
            );
            assert_eq!(
                engine.committed().players[0].battle[0].stack(),
                &[TAMER.number.to_string()]
            );
            assert_eq!(
                engine.committed().players[0].battle[1].stack(),
                &[FOE.number.to_string(), CARD.number.to_string()]
            );
        }
        // Q1686/1687: an effect's source is binding even though another source exists.
        static FIXED: CardDef = CardDef {
            number: "T-FIXED-SPIRIT",
            name: "Fixed source enabler",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::EffectDigivolveFromHand {
                                controller: 0,
                                target: ctx.game.test_reference(1),
                                hand_index: 0,
                                payment: Payment::FULL,
                                requirements: RequirementMode::test_respect(),
                                lines: LineScope::StandardActionRoutes,
                                line_cost_cap: None,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let fixed_reg = Registry::new(vec![&CARD, &FIXED, &HYBRID, &FILLER, &FOE]);
        let mut game = initial();
        game.players[0].battle[0] = inst(1, &[FIXED.number]);
        let mut engine = Engine::new(game, &fixed_reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut engine,
                Action::ActivateMain { iid: 1 }
            ),
            StepResult::Idle
        );
        assert_eq!(engine.committed().memory, 3);
        assert!(engine.committed().players[0].trash.is_empty());
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            &[FIXED.number.to_string(), CARD.number.to_string()]
        );
        assert_eq!(
            engine.committed().players[0].battle[1].stack(),
            &[FOE.number.to_string()]
        );
    }

    // M2 legality: with only 9 eligible cards, the spirit line is ILLEGAL (Q1684 all-or-none).
    #[test]
    fn nine_eligible_cards_cannot_spirit_evolve() {
        let reg = Registry::new(vec![&CARD, &TAMER, &HYBRID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.players[0].battle.push(inst(1, &["T-TMR"]));
        // 9 eligible (Susanoomon itself does NOT count as a placeable; it is being digivolved).
        let mut hand = vec!["BT7-112".to_string()];
        for _ in 0..5 {
            hand.push("T-HYB".to_string());
        }
        g.players[0].hand = (hand).into_iter().map(Into::into).collect();
        g.players[0].trash = vec![
            "T-TMR".into(),
            "T-TMR".into(),
            "T-TMR".into(),
            "T-TMR".into(),
        ]; // 4
        g.ensure_card_ids();
        let reader = crate::sim::Reader::new(&g, &reg);
        assert!(
            !reader.can_digivolve(0, 0, 1),
            "only 9 eligible (5 hand Hybrid + 4 trash Tamer) → spirit line illegal"
        );
    }

    // ＜Security Attack +2＞ is a printed always-on keyword.
    #[test]
    fn has_security_attack_2() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT7-112"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(2)));
    }
}
