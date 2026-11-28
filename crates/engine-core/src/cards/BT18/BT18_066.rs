//! BT18-066 Sephirothmon（セフィロトモン） — Digimon / Black / Lv.4 / DP 6000 / play cost 6 / Hybrid / Variable /
//!   [Mutant].
//! Digivolve: Black Lv.3: Cost 3. (Also onto a black Tamer, see spirit.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Mercurymon]: Cost 1
//!         [On Play] [When Digivolving] By placing 1 level 4 or lower [Hybrid] trait card other than
//!           [Sephirothmon] from your hand or trash as this Digimon's bottom digivolution card, you may
//!           activate 1 [On Play] effect on the placed card as an effect of this Digimon.
//! Inherited: [Opponent's Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! Q&A: Q2999-3001/Q6640-6642 — spirit-from-Tamer semantics (the digivolved-from Tamer is NOT treated as
//!   a Digimon; bonus draw still happens; can't attack the turn the Tamer was played; a Tamer placed
//!   under a Digimon is a digivolution card conferring its INHERITED — not security — effects).

use crate::card_query::catalog::bt18_066 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_066::MODE_FROM_TRASH;

use crate::decision::prompt::catalog::bt18_066::MODE_FROM_HAND;

use crate::decision::prompt::catalog::bt18_066::TRASH_PICK;

use crate::decision::prompt::catalog::bt18_066::HAND_PICK;

use crate::decision::prompt::catalog::bt18_066::ZONE_MODE;

use crate::decision::prompt::catalog::bt18_066::PLACE_GATE;
/// "a level 4 or lower [Hybrid] trait card other than [Sephirothmon]".
fn le4_hybrid_not_self(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::bt18_066::TRAIT_EXACT_1.matches(&d)
        && !query::NAME_EXACT_SEPHIROTHMON.matches(&d)
}

static PLACE_AND_ACTIVATE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: le4_hybrid_not_self,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::ChooseZone {
            prompt: &ZONE_MODE,
            hand_label: &MODE_FROM_HAND,
            trash_label: &MODE_FROM_TRASH,
            hand_pick: &HAND_PICK,
            trash_pick: &TRASH_PICK,
        },
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        {
            // "you may activate 1 [On Play] effect on the PLACED card as an effect of this Digimon" —
            // the just-placed card now sits at the BOTTOM (index 0), so `only_bottom: true` targets it.
            Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
                target_iid: me.clone(),
                invocation: EffectInvocation {
                    as_this_effect: Some(me),

                    all_boxes: false,
                    under_card: None,
                    optional: true,
                },
                when: When::OnPlay,
                include_under: false,
                only_bottom: true,
                only_top_under: false,
            }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT18-066",
    name: "セフィロトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Mercurymon]: Cost 1 (Digimon name_exact).
        DigivolveReq {
            cost: 1,
            name_exact: Some("メルキューレモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    attribute: Attribute::Variable,
    // COLOUR spirit (the generic "from Tamer" line): onto a black Tamer (treated as a Lv.3 Digimon) for
    // the printed Lv.3 line cost (3).
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Black),

        cost: SpiritCost::PrintedLine,
        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] By placing 1 level 4 or lower [Hybrid] trait card other than [Sephirothmon] from your hand or trash as this Digimon's bottom digivolution card, you may activate 1 [On Play] effect on the placed card as an effect of this Digimon.",
            "【登場時】【進化時】自分の手札/トラッシュから、「セフィロトモン」以外の特徴に「ハイブリッド体」を持つLv.4以下のカード1枚をこのデジモンの進化元の下に置くことで、置いたカードの【登場時】効果1つをこのデジモンの効果として発揮できる。",
            "【登場時】【進化時】從我方手牌/廢卡區中，將1張「魔彈獸」以外擁有「混合體」特徵Lv.4以下的卡片放置在此數碼寶貝的進化元下面，放置的卡片中1項【登場時】效果將作為此數碼寶貝的效果發揮。",
            "【登场时】【进化时】可从我方的手牌/废弃区中，将1张“十数兽”以外的拥有“混合体”特征且等级不高于Lv.4的卡牌置于此数码宝贝的进化源最下方，并可以将被放置卡牌的1个【登场时】效果作为此数码宝贝的效果发动。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_AND_ACTIVATE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_AND_ACTIVATE_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK3: CardDef = CardDef {
        number: "T-B3",
        name: "Black3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ≤Lv4 [Hybrid] card with an [On Play] that gives +1 memory — so we can prove its box fired.
    static HYBRID_ONPLAY: CardDef = CardDef {
        number: "T-HOP",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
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
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static MERCURYMON: CardDef = CardDef {
        number: "T-MERC",
        name: "メルキューレモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        form: Form::Hybrid,
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: place a ≤Lv4 [Hybrid] from hand as the bottom dv-card, then fire its [On Play]
    // (+1 memory). The placed card ends up at the bottom of Sephirothmon's stack.
    #[test]
    fn places_hand_hybrid_and_activates_its_on_play() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &HYBRID_ONPLAY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"])); // Black Lv.3 source
        g.players[0].hand = vec!["BT18-066".into(), "T-HOP".into()];
        g.players[0].deck = vec!["T-B3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Sephirothmon on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-HOP"),
            "the [Hybrid] card placed at the bottom"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-HOP"),
            "the card left the hand"
        );
        // The placed card's [On Play] fired (+1 memory). Net memory is hard to pin exactly across the
        // §8-1-3 draw (no memory change) and the free named source — assert the box ran by the placed
        // card AND that memory rose vs. the bare cost-3 digivolve (8 - 3 + 1 = 6).
        assert_eq!(
            c.memory, 6,
            "placed card's [On Play] +1 memory fired (8 - 3 cost + 1)"
        );
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_places_hand_hybrid_and_activates_its_on_play() {
        let reg = Registry::new(vec![&CARD, &HYBRID_ONPLAY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-066".into(), "T-HOP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT18-066"))
            .expect("Sephirothmon on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-HOP"),
            "the [Hybrid] card placed at the bottom"
        );
        assert_eq!(
            c.memory, 1,
            "placed card's [On Play] +1 memory fired (6 - 6 play cost + 1)"
        );
    }

    // Declining the gate: nothing is placed, no box fires.
    #[test]
    fn decline_places_nothing() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &HYBRID_ONPLAY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].hand = vec!["BT18-066".into(), "T-HOP".into()];
        g.players[0].deck = vec!["T-B3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Sephirothmon on field");
        assert_eq!(
            me.stack().len(),
            2,
            "only the Lv.3 source + Sephirothmon (nothing placed)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HOP"),
            "the [Hybrid] card stayed in hand"
        );
        assert_eq!(c.memory, 5, "no [On Play] bonus (8 - 3 cost)");
    }

    // [Mercurymon] named line: Sephirothmon digivolves from a [Mercurymon] for cost 1.
    #[test]
    fn mercurymon_named_line() {
        let reg = Registry::new(vec![&CARD, &MERCURYMON, &BLACK3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-MERC"]));
        g.players[0].hand = vec!["BT18-066".into()];
        g.players[0].deck = vec!["T-B3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The cost choice: both the [Mercurymon] cost-1 line and the Black Lv.3 cost-3 line
                // apply — pick the cheapest (the named [Mercurymon] line, label "1").
                DecisionKind::ChooseMode { labels, .. } => {
                    // Cost labels are runtime-generated PromptText; compare via the `en` field.
                    let pick = labels.iter().position(|l| l.en == "1").unwrap_or(0);
                    e.answer_choice(Answer::Number(pick as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // skip the place box
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-066"),
            "digivolved onto Mercurymon via the named line"
        );
        assert_eq!(c.memory, 4, "[Mercurymon] line cost 1 paid (5 → 4)");
    }

    // inherited [Opponent's Turn] +2000 DP (only on the opponent's turn).
    #[test]
    fn inherited_plus_2000_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &BLACK3]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.next_iid = 30;
        // A carrier with Sephirothmon as a buried inherited box.
        g.players[0].battle.push(inst(1, &["BT18-066", "T-B3"]));
        // opponent's turn → +2000.
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 2000,
            "inherited +2000 on opponent's turn"
        );
        // your turn → no bonus.
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "no bonus on your own turn"
        );
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT18-066".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the spirit line cost 3");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-066"),
            "the Hybrid stacked onto the Tamer"
        );
    }
    #[test]
    fn paid_trash_placement_can_decline_or_invoke_without_losing_the_material() {
        for invoke in [false, true] {
            let reg = Registry::new(vec![&CARD, &HYBRID_ONPLAY]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 8;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].trash = vec![HYBRID_ONPLAY.number.into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );

            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.game().players[0].battle[0]
                    .stack()
                    .first()
                    .map(String::as_str),
                Some(HYBRID_ONPLAY.number)
            );
            assert!(e.game().players[0].trash.is_empty());
            assert_eq!(e.game().memory, 2);
            assert_eq!(
                e.answer_choice(Answer::Number(if invoke { 0 } else { 1 })),
                StepResult::Idle
            );
            assert_eq!(e.game().memory, if invoke { 3 } else { 2 });
            assert_eq!(
                e.game().players[0].battle[0]
                    .stack()
                    .first()
                    .map(String::as_str),
                Some(HYBRID_ONPLAY.number)
            );
            assert!(e.game().players[0].hand.is_empty());
            assert!(e.game().players[0].trash.is_empty());
        }
    }
}
