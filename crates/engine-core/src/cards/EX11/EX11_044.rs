//! EX11-044 Pyramidimon（ピラミディモン） — Digimon / Black / Lv.6 / DP 12000 / play 11 / Mega / Virus /
//!   [Mineral]·[LIBERATOR].
//! Digivolve: Black Lv.5: Cost 3.
//! [Effect]
//!   ＜Reboot＞ ＜Fragment 《3》＞
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing any 3 [Mineral] or [Rock]
//!     trait cards from your Digimon's digivolution cards, delete 1 of your opponent's highest play cost
//!     Digimon or Tamers.
//!   [All Turns] [Once Per Turn] When effects trash any of this Digimon's digivolution cards, you may
//!     place 3 [Mineral] or [Rock] trait cards from your trash as this Digimon's bottom digivolution
//!     cards.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5889 — the "by trashing any 3" cost is ALL-OR-NOTHING (§15-7-3): trashing fewer than 3 does
//!   not meet the condition. Q5890 — the 3 trashed digivolution cards MAY come from MULTIPLE of your
//!   Digimon (a flat pool across all your Digimon's under-cards). Q5891 — the [All Turns] "place 3" must
//!   place a FULL 3 whenever possible (with ≥3 [Mineral]/[Rock] in trash you can't choose to place only
//!   2). Q5892 — with fewer than 3 in trash you place as many as you have (1 or 2).
//!
//! - The trash trigger matches this Digimon's original host identity.
//!   Q5891/Q5892: optional placement uses a full three cards whenever possible.
//!
//! References: §15-14-1, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_044::DELETE_PICK;
use crate::decision::prompt::catalog::ex11_044::PLACE_LABEL;
use crate::decision::prompt::catalog::ex11_044::TRASH_GATE;
use crate::decision::prompt::catalog::ex11_044::TRASH_PICK;

/// "[Mineral] or [Rock] trait card" — the material predicate (both the trash cost and the [All Turns]
/// place-back pool).
fn is_mineral_or_rock(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex11_044::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex11_044::TRAIT_EXACT_2.matches(&d)
}

/// The opponent's own battle-area Digimon/Tamer iids (the delete pool — Digimon OR Tamer).
fn opp_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[On Play][When Digivolving][When Attacking][Once Per Turn]`: by trashing any 3 [Mineral]/[Rock]
/// under-cards from your Digimon, delete 1 of the opponent's highest play cost Digimon/Tamer.
static TRASH3_THEN_DELETE_HIGHEST_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| !matches!(ctx.event.clone(), Event::Attacking { iid, .. } if ctx.self_iid.clone() != Some(iid.clone())),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
            hosts: |ctx| ctx.all_digimons(Filter::your_digimon()),
            accept: Some(|d| is_mineral_or_rock(&d)),
            count: CostCardCount::Exact(3),
            prompt: &TRASH_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            // "delete 1 of your opponent's highest play cost Digimon or Tamers" — read effective play
            // cost over the Digimon-OR-Tamer pool, tie-broken by a labeled pick.
            // Ruling 56 / Q6025 / Q5796: only a card that HAS a play cost is in the comparison.
            let opp = opp_digimon_or_tamer(ctx);
            let max_cost = CardNumber::highest(
                opp.iter()
                    .map(|i| ctx.game.effective_play_cost(ctx.registry, i)),
            );
            if !max_cost.exists() {
                return Ok(Outcome::Nothing);
            }
            let tied: Vec<Iid> = opp
                .into_iter()
                .filter(|i| ctx.game.effective_play_cost(ctx.registry, i) == max_cost)
                .collect();
            let target = match tied.as_slice() {
                [only] => Some(only.clone()),
                _ => ctx
                    .pick_from_iids_prompt(tied, 1, 1, &DELETE_PICK)?
                    .into_iter()
                    .next(),
            };
            let Some(iid) = target else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
        }),
    }),
};

fn own_sources_trashed(ctx: &Ctx) -> bool {
    matches!(&ctx.event, Event::DigivolutionCardTrashed { hosts }
        if hosts.iter().any(|(iid, _)| Some(iid.clone()) == ctx.self_iid.clone()))
}

fn on_dv_trashed_place_back(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // The [Mineral]/[Rock] trash-card pool (indices into the controller's trash).
    let trash_cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| is_mineral_or_rock(&d)))
        .map(|(i, _)| i)
        .collect();
    if trash_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Q5891/Q5892: decline entirely or place as many as possible, up to three.
    let opts: Vec<CardId> = trash_cands
        .iter()
        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
        .collect();
    let picks = ctx.for_ordered_placement(
        ctx.pick_from_cards_or_none_prompt(opts, 3, &PLACE_LABEL),
        &[],
    )?;
    let indices: Vec<usize> = picks
        .iter()
        .filter_map(|&j| trash_cands.get(j).copied())
        .collect();
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Selected,
        player: p,
        host: me,
        indices,
        below_top: false, // §4-4-2 BOTTOM digivolution cards
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-044",
    name: "ピラミディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Reboot, Property::Fragment { count: 3 }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing any 3 [Mineral] or [Rock] trait cards from your Digimon's digivolution cards, delete 1 of your opponent's highest play cost Digimon or Tamers.",
                "【登場時】【進化時】【アタック時】[ターンに1回]自分のデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード3枚を破棄することで、最も登場コストの高い相手のデジモン/テイマー1体を消滅させる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方數碼寶貝的進化元中，廢除3張擁有「礦物型」/「礦石型」特徵的卡片，並消滅對方1隻登場消耗值最高的數碼寶貝/馴獸師。",
                "【登场时】【进化时】【攻击时】[每回合1次]可从我方数码宝贝的进化源中，丢弃3张拥有“矿物型”/“矿石型”特征的卡牌，并消灭对方1只登场费用最高的数码宝贝/驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects trash any of this Digimon's digivolution cards, you may place 3 [Mineral] or [Rock] trait cards from your trash as this Digimon's bottom digivolution cards.",
                "【お互いのターン】[ターンに1回]このデジモンの進化元が効果で破棄されたとき、自分のトラッシュから、特徴に「鉱物型」/「鉱石型」を持つカード3枚をこのデジモンの進化元の下に置ける。",
                "【雙方回合】［每回合1次］此數碼寶貝的進化元因效果被廢除時，從我方廢卡區中，可將3張擁有「礦物型」/「礦石型」特徵的卡片放置在此數碼寶貝的進化元下面。",
                "【双方的回合】[每回合1次]当此数码宝贝的进化源因效果被丢弃时，可以从我方的废弃区中，将3张拥有“矿物型”/“矿石型”特征的卡牌置于此数码宝贝的进化源最下方。",
            ),
        },
    ],
    effects: &[
        // [On Play][When Digivolving][When Attacking][Once Per Turn] — ONE box, one OPT key.
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH3_THEN_DELETE_HIGHEST_STAGES,
            },
        ),
        // [All Turns][Once Per Turn] — the broadcast dv-card-trashed reactor.
        Effect::new(
            When::DigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(own_sources_trashed)),
                run: |ctx| on_dv_trashed_place_back(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINERAL: CardDef = CardDef {
        number: "T-MIN",
        name: "Mineralmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static ROCK: CardDef = CardDef {
        number: "T-ROCK",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static OPP_HI: CardDef = CardDef {
        number: "T-HI",
        name: "Himon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_LO: CardDef = CardDef {
        number: "T-LO",
        name: "Lomon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // A Tamer of OURS whose [Main] trashes a digivolution card off the OPPONENT's Digimon (iid 10) —
    // the only way to raise `DigivolutionCardTrashed { owner: 1 }` from a real action.
    static OPP_DV_TRASHER: CardDef = CardDef {
        number: "T-DVTR",
        name: "Dvtrashermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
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
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.game.test_reference(10),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(10),
                                        position,
                                    )
                                })
                                .collect(),
                            count: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    fn refill_game(count: usize) -> Game {
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &["ST5-01", "EX11-044"])];
        g.players[0].trash = ["EX8-047", "EX8-048", "EX8-051"]
            .into_iter()
            .cycle()
            .take(count)
            .map(|c| c.into())
            .collect();
        g.players[1].battle.push(inst(9, &["ST2-02"]));
        g.players[1].hand = vec!["EX3-067".into()];
        g
    }

    #[test]
    fn refill_can_be_declined_or_filled_even_with_fewer_than_three_candidates() {
        let reg = Registry::new(crate::cards::all_cards());
        for count in [0, 1, 2, 3, 5] {
            for accept in [false, true] {
                let mut e = Engine::new(refill_game(count), &reg);
                act_scripted_with_placement_order(
                    &mut e,
                    Action::UseOption {
                        player: 1,
                        hand_idx: 0,
                    },
                    &if count == 0 {
                        vec![Answer::Iids(vec![1])]
                    } else {
                        vec![
                            Answer::Iids(vec![1]),
                            Answer::Indices(if accept {
                                (0..count.min(3)).collect()
                            } else {
                                vec![]
                            }),
                        ]
                    },
                );
                let placed = if accept { count.min(3) } else { 0 };
                let c = e.committed();
                assert_eq!(c.players[0].battle[0].stack().len(), 1 + placed);
                assert_eq!(c.players[0].trash.len(), count + 1 - placed);
                assert_eq!(c.memory, -6);
                assert!(c.players[0].trash.iter().any(|c| c.number() == "ST5-01"));
            }
        }
    }

    #[test]
    fn refill_rejects_partial_duplicate_and_out_of_range_selections() {
        let reg = Registry::new(crate::cards::all_cards());
        for invalid in [vec![0], vec![0, 1], vec![0, 0, 1], vec![0, 1, 99]] {
            let mut e = Engine::new(refill_game(5), &reg);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 1,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().map(|d| d.kind.selection_kind()),
                Some(DecisionKind::ChooseCards {
                    min: 3,
                    max: 3,
                    allow_none: true,
                    ..
                })
            ));
            assert_eq!(
                e.answer_choice(Answer::Indices(invalid)),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().map(|d| d.kind.selection_kind()),
                Some(DecisionKind::ChooseCards { .. })
            ));
            assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
            assert_eq!(e.committed().players[0].battle[0].stack().len(), 1);
            assert_eq!(e.committed().players[0].trash.len(), 6);
        }
    }

    #[test]
    fn accepted_refill_orders_only_the_selected_cards() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut e = Engine::new(refill_game(3), &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().prompt.selection_order, vec![0, 1, 2]);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![2, 0, 1])),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            &["EX8-048", "EX8-047", "EX8-051", "EX11-044"]
        );
    }

    #[test]
    fn keyword_and_data_lines() {
        assert!(CARD.properties.contains(&Property::Reboot));
        assert!(CARD.properties.contains(&Property::Fragment { count: 3 }));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"リベレイター")
        );
    }

    // Paying with another Digimon's sources deletes the highest-cost target but cannot refill self.
    #[test]
    fn on_play_trashes_three_and_deletes_highest() {
        let reg = Registry::new(vec![&CARD, &MINERAL, &ROCK, &SRC5, &OPP_HI, &OPP_LO]);
        let mut g = base();
        g.memory = 15; // above the play cost of 11
        g.players[0].hand = vec!["EX11-044".into()];
        g.players[0]
            .battle
            .push(inst(1, &["T-MIN", "T-ROCK", "T-MIN", "T-SRC5"]));
        g.players[1].battle.push(inst(10, &["T-HI"])); // play cost 12 — the highest
        g.players[1].battle.push(inst(11, &["T-LO"])); // play cost 5
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1, 2])))), // the three under-cards (the cost)
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the highest play cost opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cheaper one was never a candidate"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-SRC5".to_string()]),
            "all three under-cards were paid"
        );
        // The new Pyramidimon lost none of its own sources, so its refill never triggers.
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX11-044"))
            .expect("Pyramidimon is on the field");
        assert_eq!(
            me.stack().len(),
            1,
            "no refill from another Digimon's source trash"
        );
        assert_eq!(c.players[0].trash.len(), 3);
    }

    #[test]
    fn sourai_refills_only_the_pyramidimon_whose_own_source_was_trashed() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &["ST5-01", "EX11-044"]), inst(2, &["EX11-044"])];
        g.players[0].trash = vec![
            "EX8-047".into(),
            "EX8-048".into(),
            "EX8-051".into(),
            "EX8-047".into(),
            "EX8-048".into(),
            "EX8-051".into(),
        ];
        g.players[1].battle.push(inst(9, &["ST2-02"]));
        g.players[1].hand = vec!["EX3-067".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1]), Answer::Indices(vec![0, 1, 2])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .map(|i| i.stack().len())
                .collect::<Vec<_>>(),
            vec![4, 1],
            "only the actual source host refills"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .map(|c| c.number().as_str())
                .collect::<Vec<_>>(),
            vec!["EX8-047", "EX8-048", "EX8-051", "ST5-01"]
        );
    }

    // §15-7-5 (裁決 99): the delete pool is the BENEFIT, so an empty opponent board does not close
    // the gate — the player may still pay to trash 3.
    #[test]
    fn the_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &MINERAL, &ROCK, &SRC5, &OPP_HI, &OPP_LO]);
        let mut g = base();
        g.memory = 15;
        g.players[0].hand = vec!["EX11-044".into()];
        g.players[0]
            .battle
            .push(inst(1, &["T-MIN", "T-ROCK", "T-MIN", "T-SRC5"]));
        // p1's battle area is deliberately empty — no delete target anywhere.
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if d.prompt.processing_label.as_ref() == Some(TRASH_GATE.text()) {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the cost gate opened even with nothing to delete");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-SRC5".to_string()]),
            "the three under-cards really were paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid in full — only the benefit had no target"
        );
    }

    // "When effects trash any of YOUR Digimon's digivolution cards" — the `DigivolutionCardTrashed`
    // broadcast is board-wide, so the owner gate is the only thing keeping an OPPONENT's
    // digivolution-card trash from feeding Pyramidimon. Everything the box needs is present here
    // (Pyramidimon on the field, 4 [Mineral] cards in OUR trash, a real effect-trash) — only the
    // owner of the losing Digimon differs, so the gate is the single variable.
    // REVERT-PROOF: delete the `if owner != ctx.controller` early return and the place-back pick is
    // offered — an unscripted pause on an empty script.
    #[test]
    fn opponent_dv_trashed_does_not_trigger_place_back() {
        let reg = Registry::new(vec![
            &CARD,
            &MINERAL,
            &ROCK,
            &SRC5,
            &OPP_HI,
            &OPP_LO,
            &OPP_DV_TRASHER,
        ]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-044"]));
        g.players[0].battle.push(inst(2, &["T-DVTR"]));
        g.players[0].trash = vec!["T-MIN".into(); 4]; // a full place-back pool, deliberately
        g.players[1].battle.push(inst(10, &["T-MIN", "T-LO"])); // THEIR Digimon loses the dv card
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[1].trash,
            vec!["T-MIN".to_string()],
            "the opponent's digivolution card really was trashed by an effect"
        );
        assert_eq!(
            c.players[0].trash.len(),
            4,
            "our trash is untouched — nothing was placed back"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "Pyramidimon gained no digivolution cards"
        );
    }

    // Q5889: fewer than 3 candidates ⇒ the all-or-nothing cost can't be paid, so the gate never
    // opens (an empty script fails on any pause).
    #[test]
    fn fewer_than_three_candidates_does_nothing() {
        let reg = Registry::new(vec![&CARD, &MINERAL, &ROCK, &SRC5, &OPP_HI, &OPP_LO]);
        let mut g = base();
        g.memory = 15;
        g.players[0].hand = vec!["EX11-044".into()];
        g.players[0]
            .battle
            .push(inst(1, &["T-MIN", "T-ROCK", "T-SRC5"])); // only 2 under-cards
        g.players[1].battle.push(inst(10, &["T-HI"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10), "no delete");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(3),
            "nothing was paid"
        );
    }
}
