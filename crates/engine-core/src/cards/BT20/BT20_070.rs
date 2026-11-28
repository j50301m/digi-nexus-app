//! BT20-070 Loogarmon（ルガルモン） — Digimon / Purple·Red / Lv.4 / DP 6000 / play cost 6 / Champion / Virus /
//!   [Dark Animal]·[X Antibody]·[SoC]·[SEEKERS].
//! Digivolve: Red Lv.3: Cost 3 / Yellow Lv.3: Cost 3 (an OR — a red OR a yellow Lv.3 source).
//! [Special Digivolution Condition] [Digivolve] [Loogamon] or Lv.3 w/[SEEKERS] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] By trashing 1 card in your hand, you may return 1 card with the
//!     [SoC] or [SEEKERS] trait from your trash to the hand.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//!
//! Q&A references: Q3663.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_070::GATE;
use crate::decision::prompt::catalog::bt20_070::RETURN_PICK;
use crate::decision::prompt::catalog::bt20_070::TRASH_PICK;

/// A card with the [SoC] OR [SEEKERS] trait (rule-trait aware).
fn soc_or_seekers(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt20_070::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt20_070::TRAIT_EXACT_2.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: by trashing 1 hand card, return 1 [SoC]/[SEEKERS] from trash.
static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-8-3-7 / Q3663: the return is chosen from the trash the cost left behind, so the
            // card just trashed as the cost is itself a candidate.
            let trash_cands: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(soc_or_seekers))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if trash_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = trash_cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(trash_index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
                .first()
                .and_then(|&pos| trash_cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![trash_index],
            }]))
        }),
    }),
};
pub static CARD: CardDef = CardDef {
    number: "BT20-070",
    name: "ルガルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // Dual-colour digivolve req = two single-colour OR lines (§4-24), NOT a Red+Yellow AND source.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Loogamon]: Cost 2 (bare-bracket = exact name).
        DigivolveReq {
            name_exact: Some("ルガモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[SEEKERS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["シーカーズ"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
        crate::TypeTrait::SEEKERS,
    ],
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
            "[On Play] [When Digivolving] By trashing 1 card in your hand, you may return 1 card with the [SoC] or [SEEKERS] trait from your trash to the hand.",
            "【登場時】【進化時】自分の手札1枚を破棄することで、自分のトラッシュから、特徴に「SoC」/「シーカーズ」を持つカード1枚を手札に戻せる。",
            "【登場時】【進化時】廢除我方手牌1張，從我方廢卡區中，可將1張擁有「SoC」/「追尋者」特徵的卡片放回手牌。",
            "【登场时】【进化时】可丢弃我方的1张手牌，并可以从我方的废弃区中，将1张拥有“SoC”/“SEEKERS”特征的卡牌放回到手牌中。",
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
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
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

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [SoC]-trait card sitting in the trash (the return candidate).
    static SOC: CardDef = CardDef {
        number: "T-SOC",
        name: "Socmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    #[test]
    fn dual_colour_and_xantibody_hyphen() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND-colour digivolve line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ルガモン") && r.cost == 2),
            "[Loogamon] special line"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "X-Antibody trait is HYPHENATED"
        );
    }

    // [On Play]: opt in → trash a hand card, return the trash [SoC] card to hand.
    #[test]
    fn on_play_trashes_hand_returns_soc_from_trash() {
        let reg = Registry::new(vec![&CARD, &SRC3, &SOC]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-070".into(), "T-SRC3".into()];
        g.players[0].trash = vec!["T-SOC".into()];
        g.players[0].deck = vec!["T-SRC3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SOC"),
            "the [SoC] card returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-SOC"),
            "the [SoC] card left the trash"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): opt in → trash a hand card, return the
    // trash [SoC] card to hand, via a real digivolve (hand non-empty when it resolves).
    #[test]
    fn when_digivolving_trashes_hand_returns_soc_from_trash() {
        let reg = Registry::new(vec![&CARD, &SRC3, &SOC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC3"])); // the digivolve source
        g.players[0].hand = vec!["BT20-070".into(), "T-SRC3".into()]; // extra card → hand non-empty after
        g.players[0].trash = vec!["T-SOC".into()];
        g.players[0].deck = vec!["T-SRC3".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SOC"),
            "the [SoC] card returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-SOC"),
            "the [SoC] card left the trash"
        );
    }

    // §15-7-5: with no [SoC]/[SEEKERS] card anywhere to return, the gate is still offered and saying
    // yes really trashes the hand card.
    #[test]
    fn the_trash_gate_is_offered_with_nothing_to_return() {
        let reg = Registry::new(vec![&CARD, &SRC3, &SOC]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-070".into(), "T-SRC3".into()]; // the cost card has no trait
        g.players[0].trash = vec!["T-SRC3".into()]; // nothing [SoC]/[SEEKERS] to return
        g.players[0].deck = vec!["T-SRC3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the trash gate was offered with an empty benefit");
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the cost was really paid (the only other hand card went to the trash)"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-SRC3").count(),
            2,
            "the cost card joined the trash and nothing came back"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // REVERT-PROOF: an empty hand can't pay the trash cost → the [SoC] card stays in the trash.
    #[test]
    fn empty_hand_cannot_pay_no_return() {
        let reg = Registry::new(vec![&CARD, &SRC3, &SOC]);
        let mut g = base();
        // digivolve Loogarmon onto a Lv.3 source so the hand is EMPTY when the [When Digivolving]
        // effect resolves.
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT20-070".into()];
        g.players[0].trash = vec!["T-SOC".into()];
        g.players[0].deck = vec![]; // No digivolution bonus draw can supply the cost.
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SOC"),
            "no payable hand cost → the [SoC] card stays in the trash"
        );
    }

    #[test]
    fn inherited_your_turn_dp_2000() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-070", "T-HOST"]));
        let with = crate::effective_dp(&g, &reg, 1);
        let mut g2 = base();
        g2.players[0].battle.push(inst(1, &["T-HOST"]));
        let without = crate::effective_dp(&g2, &reg, 1);
        assert_eq!(with - without, 2000, "inherited [Your Turn] +2000 DP");
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &SRC3, &SOC]);
            let mut g = base();
            g.players[0].hand = vec!["BT20-070".into(), "T-SRC3".into()];
            g.players[0].trash = vec!["T-SOC".into()];
            g.players[0].deck = vec!["T-SRC3".into()];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, RETURN_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(c.players[seat].trash.iter().any(|v| v == "T-SRC3"));
            assert!(c.players[seat].trash.iter().any(|v| v == "T-SOC"));
            assert!(c.players[seat].hand.iter().all(|v| v != "T-SOC"));
        }
    }
}
