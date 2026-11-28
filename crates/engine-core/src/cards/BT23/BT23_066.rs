//! BT23-066 Matadormon（マタドゥルモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Undead]·[CS].
//! Digivolve: Purple Lv.4: Cost 3.
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait: Cost 3.
//! [Effect]
//!   ＜Scapegoat＞
//!   [On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon. Then, if
//!     digivolving from the trash, you may play 1 play cost 3 or lower card with the [Undead] or
//!     [CS] trait from your trash without paying the cost.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any of your other Digimon would leave the battle area, by
//!     deleting this Digimon, they don't leave.
//! [Security] (none)
//! Q&A: (no official Q&A)
//!
//! References: §16-32.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_066::DELETE_PICK;

use crate::decision::prompt::catalog::bt23_066::RESCUE_GATE;

/// A ≤play-cost-3 [Undead]/[CS] Digimon-or-Tamer card (the from-trash-digivolve play target).
fn undead_or_cs_le_cost3(d: LiveCard<'_>) -> bool {
    matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
        && d.is_play_cost_at_most(3)
        && (crate::card_query::catalog::bt23_066::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt23_066::TRAIT_EXACT_2.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent ≤Lv.4; then, if digivolving from the trash,
/// may play 1 ≤cost-3 [Undead]/[CS] card from the trash for free.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    let targets = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
    if !targets.is_empty()
        && let Some(t) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Delete { iid: t });
    }
    if ops.is_empty() {
        play_after_trash_digivolve(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            play_after_trash_digivolve(ctx)
        }))
    }
}

fn play_after_trash_digivolve(ctx: &Ctx) -> RunResult {
    if matches!(
        ctx.event.clone(),
        Event::Digivolved {
            from_trash: true,
            ..
        }
    ) {
        play_one_card_from_zones_step(ctx, &[Zone::Trash], undead_or_cs_le_cost3)
    } else {
        Ok(Outcome::Nothing)
    }
}

/// Inherited `[All Turns][OPT]`: when any of your OTHER Digimon would leave the battle area, by
/// deleting this Digimon (the carrier), they don't leave.
static INHERITED_WOULD_LEAVE_RESCUE_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (Some(m.iid.clone()) != ctx.self_iid.clone())
                    && m.facts
                        .as_ref()
                        .is_some_and(|d| d.owner == ctx.controller && (d.is_digimon))
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RESCUE_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static INHERITED_WOULD_LEAVE_RESCUE_STAGES: EffectStage =
    INHERITED_WOULD_LEAVE_RESCUE_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT23-066",
    name: "マタドゥルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::CS],
    properties: &[Property::Scapegoat],
    effect_texts: &[
        EffectText {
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon. Then, if digivolving from the trash, you may play 1 play cost 3 or lower card with the [Undead] or [CS] trait from your trash without paying the cost.",
                "【登場時】【進化時】Lv.4以下の相手のデジモン1体を消滅させる。その後、トラッシュから進化していたなら、自分のトラッシュから、特徴に「アンデッド型」/「CS」を持つ登場コスト3以下のカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】消滅對方1隻Lv.4以下的數碼寶貝。之後，若從廢卡區中進化，從我方廢卡區中，1張擁有「不死型」/「CS」特徵登場消耗值3以下的卡片不需耗費消耗值即可登場。",
                "【登场时】【进化时】消灭对方1只等级不高于Lv.4的数码宝贝。此后，若从废弃区中进化，则可以从我方的废弃区中，不支付费用登场1张拥有“不死型”/“CS”特征且登场费用不高于3的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your other Digimon would leave the battle area, by deleting this Digimon, they don't leave.",
                "【お互いのターン】[ターンに1回]他の自分のデジモンがバトルエリアを離れるとき、このデジモンを消滅させることで、離れない。",
                "【雙方回合】［每回合1次］我方其他數碼寶貝即將離開戰鬥區時，消滅此數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝将要离开战斗区时，可消灭此数码宝贝，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WOULD_LEAVE_RESCUE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The from-trash digivolve source: a Lv.4 [CS] Digimon (satisfies the special line).
    static SOURCE4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    // A ≤cost-3 [Undead] trash-play target.
    static CHEAP_UNDEAD: CardDef = CardDef {
        number: "T-CU",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A test-only raiser that digivolves the field Digimon iid 1 into trash index 0 for cost 3.
    static RAISER: CardDef = CardDef {
        number: "T-RAISE",
        name: "Raisermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::EffectDigivolveFromTrash {
                            target: ctx.game.test_reference(1),
                            trash_index: 0,
                            payment: Payment::Specified(3),
                            controller: 0,
                            requirements: RequirementMode::test_ignore_all(),
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // An opposing deleter used to delete one of p0's Digimon (drives the would-leave poll).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn structure_scapegoat_and_lines() {
        assert!(
            CARD.properties.contains(&Property::Scapegoat),
            "printed ＜Scapegoat＞"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(4) && r.cost == 3),
            "[Special Digivolution Condition] Lv.4 w/[CS]: Cost 3"
        );
    }

    // [On Play]: the delete fires but the "then" is trash-digivolve-only — NO play gate appears.
    #[test]
    fn on_play_deletes_without_trash_play() {
        let reg = Registry::new(vec![&CARD, &OPP4, &CHEAP_UNDEAD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT23-066".into()];
        g.players[0].trash = vec!["T-CU".into()]; // a would-be play target — must NOT be offered
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut yes_gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                yes_gates += 1;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yes_gates += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤Lv.4 foe deleted"
        );
        assert_eq!(
            yes_gates, 0,
            "[On Play] never offers the from-trash play gate"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-CU".to_string()),
            "the trash card stayed put"
        );
    }

    // Digivolving FROM THE TRASH: delete 1 opponent ≤Lv.4, then play the ≤cost-3 [Undead] for free.
    #[test]
    fn from_trash_digivolve_deletes_then_plays() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &SOURCE4, &CHEAP_UNDEAD, &OPP4, &PLAIN, &RAISER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 8;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["T-SRC4"]));
            g.players[0].battle.push(inst(2, &["T-RAISE"]));
            g.players[0].trash = vec!["BT23-066".into(), "T-CU".into()];
            g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()]; // §8-1-3 draw
            g.players[1].battle.push(inst(10, &["T-OPP4"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 2 });
            let mut saw_tail = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let d = e.decision().unwrap();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        saw_tail = true;
                        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(saw_tail);
            let c = e.committed();
            let host = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("source on field");
            assert_eq!(
                host.stack_top().map(String::as_str),
                Some("BT23-066"),
                "digivolved into Matadormon from the trash"
            );
            assert!(
                !c.players[1].battle.iter().any(|i| i.iid == 10),
                "the ≤Lv.4 foe deleted"
            );
            if accept {
                assert!(
                    c.players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().map(String::as_str) == Some("T-CU")),
                    "the ≤cost-3 [Undead] was played from the trash for free"
                );
            } else {
                assert!(c.players[0].trash.iter().any(|c| c == "T-CU"));
                assert!(
                    !c.players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == "T-CU"))
                );
            }
        }
    }

    // Inherited [All Turns][OPT]: an opponent effect would delete your OTHER Digimon — by deleting
    // the carrier, the other Digimon doesn't leave.
    #[test]
    fn inherited_rescues_other_digimon_by_deleting_carrier() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // the deleter's controller (p1) acts
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-066", "T-TOP"])); // Matadormon buried (the carrier)
        g.players[0].battle.push(inst(2, &["T-OTH"]));
        g.players[1].battle.push(inst(10, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The deleter targets the OTHER Digimon (iid 2).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                // The rescue gate — pay by deleting the carrier.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other Digimon didn't leave"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted as the rescue cost"
        );
    }

    // §15-7-2 (Q5599): the rescue cost deletes the CARRIER, and here the carrier can't be
    // deleted by effects — so the cost goes unpaid and the other Digimon leaves after all.
    #[test]
    fn an_undeletable_carrier_cannot_rescue_the_other_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        let mut carrier = inst(1, &["BT23-066", "T-TOP"]);
        carrier.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(carrier);
        g.players[0].battle.push(inst(2, &["T-OTH"]));
        g.players[1].battle.push(inst(10, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the immune carrier survived — the rescue cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "§15-7-2: an unpaid cost buys no prevention — the other Digimon left"
        );
    }
}
