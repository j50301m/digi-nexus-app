//! BT11-111 Galacticmon（ラグナモン） — Black Digimon, Lv.6, DP 14000, play cost 14, Mega, Unknown type, Unknown attr.
//! Digivolve: Black Lv.5: Cost 6.
//! Effect: [Special Digivolution Condition] [Digivolve] 9 from [Snatchmon]
//!         [When Digivolving] You may place up to 4 [Vemmon] from your trash under this Digimon as its
//!           bottom digivolution cards. Then, if there are 8 or more [Vemmon] in this Digimon's
//!           digivolution cards, delete 1 of your opponent's Digimon.
//!         [All Turns] When this Digimon would leave the battle area, by placing 4 [Vemmon] from this
//!           Digimon's digivolution cards at the bottom of their owners' decks, prevent it from leaving
//!           play.
//!         [Start of Your Main Phase] Trash the top card of your opponent's security stack.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]` (the BT11-065 Snatchmon idiom, ≤4): place up to 4 [Vemmon] from
//!   trash under this Digimon as BOTTOM dv-cards; THEN if ≥8 [Vemmon] in this Digimon's dv-cards —
//!   counted on the stack the placement left — delete 1 opponent Digimon.
//!
//! References: Q2138, Q2139, Q2141, §11, §14, §15-7-2, §17.

use crate::card_query::catalog::bt11_111 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_111::DELETE_PICK;
use crate::decision::prompt::catalog::bt11_111::PLACE_GATE;
use crate::decision::prompt::catalog::bt11_111::PREVENT_GATE;

/// The stack indices of [Vemmon]-named digivolution cards (strictly below the top) of `host`, bottom→
/// top order.
fn vemmon_under_indices(ctx: &Ctx, host: Iid) -> Vec<usize> {
    ctx.game.instance(&host).map_or(Vec::new(), |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| query::PRINTED_1.matches(d))
            .map(|(i, _)| i)
            .collect()
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // "You may place up to 4 [Vemmon] from your trash …" — a labeled 0..4 trash pick (label-only, an
    // "up to N" mass pick is not gated). Empty candidate ⇒ no prompt.
    let vemmon_picks = {
        let have_vemmon = ctx.game.trash(p).iter().any(|c| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::PRINTED_1.matches(&d))
        });
        if have_vemmon {
            ctx.for_ordered_placement(
                ctx.pick_zone_cards_prompt(
                    p,
                    CardZone::Trash,
                    CardFilter::any().matches_name(&query::PRINTED_1),
                    0,
                    4,
                    &PLACE_GATE,
                ),
                &[],
            )?
        } else {
            Vec::new()
        }
    };
    if !vemmon_picks.is_empty() {
        ops.push(Op::PlaceTrashCardsUnder {
            order: PlacementOrder::Selected,
            player: p,
            host: me.clone(),
            indices: vemmon_picks,
            below_top: false, // §4-4-2 BOTTOM digivolution cards
        });
    }
    if ops.is_empty() {
        return then_delete_at_eight(ctx, me);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        then_delete_at_eight(ctx, me)
    }))
}

/// "Then, if there are 8 or more [Vemmon] in this Digimon's digivolution cards, delete 1 of your
/// opponent's Digimon." Counted on the stack the placement left.
fn then_delete_at_eight(ctx: &Ctx, me: Iid) -> RunResult {
    if vemmon_under_indices(ctx, me).len() < 8 {
        return Ok(Outcome::Nothing);
    }
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

static WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // Self-replacement only (the W6 sweep also dispatches WouldLeave to OTHER instances). Unqualified
        // [All Turns] ⇒ react to ANY cause (no by_player gate — Q2138/2140: every "would leave").
        if iid != me {
            return false;
        }
        // §15-7-2: the cost must be payable — 4 [Vemmon] under-cards to place at the deck bottom.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::ReturnDigivolutionToDeck {
            host: CostPlacementHost::This,
            accept: |d| query::PRINTED_1.matches(&d),
            count: CostCardCount::Exact(4),
            distinct_names: false,
            auto_all: false,
            prompt: &UNDER_RETURN_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

fn start_of_main_trash_security(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-111",
    name: "ラグナモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 9 from [Snatchmon].
        DigivolveReq {
            cost: 9,
            name_exact: Some("スナッチモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] Trash the top card of your opponent's security stack.",
                "【自分のメインフェイズ開始時】相手のセキュリティを上から1枚破棄する。",
                "【我方主要階段開始時】從對方安全區最上面廢除1張卡片。",
                "【我方的主要阶段开始时】丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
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
                "[When Digivolving] You may place up to 4 [Vemmon] from your trash under this Digimon as its bottom digivolution cards. Then, if there are 8 or more [Vemmon] in this Digimon's digivolution cards, delete 1 of your opponent's Digimon.",
                "【進化時】自分のトラッシュから、「ベムモン」4枚までをこのデジモンの進化元の下に置ける。その後、このデジモンの進化元の「ベムモン」が8枚以上なら、相手のデジモン1体を消滅させる。",
                "【進化時】從我方廢卡區中，可將至多4張「異眼獸」放置在此數碼寶貝的進化元下面。之後，此數碼寶貝的進化元中有「異眼獸」8張以上時，消滅對方1隻數碼寶貝。",
                "【进化时】可以从我方的废弃区中，将最多4张“贝姆兽”置于此数码宝贝的进化源最下方。此后，若此数码宝贝的进化源中存在8张或更多“贝姆兽”，消灭对方的1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, by placing 4 [Vemmon] from this Digimon's digivolution cards at the bottom of their owners' decks, prevent it from leaving play.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、「ベムモン」4枚をデッキの下に戻すことで、離れない。",
                "【雙方回合】此數碼寶貝將離開對戰區時，從此數碼寶貝的進化元中，將4張「異眼獸」放回卡組下面，即不會離開。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可将此数码宝贝进化源中的4张“贝姆兽”放回到卡组最下方，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEMMON: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SNATCH: CardDef = CardDef {
        number: "T-SN",
        name: "スナッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // An opponent Option that bounces 1 of your Digimon (an effect-driven leave).
    fn bounce(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnToHand {
                iid: ctx.game.test_reference(t),
            },
        ]))
    }
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| bounce(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: place 4 Vemmon from trash under self; with 4 already under → ≥8 → delete a foe.
    #[test]
    fn places_vemmon_and_deletes_at_eight() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &SNATCH, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 30;
        // Snatchmon source with 4 Vemmon under (the special [Digivolve] 9 from [Snatchmon] line).
        g.players[0].battle.push(inst(
            1,
            &["T-VEM", "T-VEM", "T-VEM", "T-VEM", "T-SN"],
            false,
        ));
        g.players[0].hand = vec!["BT11-111".into()];
        g.players[0].deck = vec!["T-VEM".into()]; // §8-1-3 draw fodder
        g.players[0].trash = vec![
            "T-VEM".into(),
            "T-VEM".into(),
            "T-VEM".into(),
            "T-VEM".into(),
        ];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // A Snatchmon source satisfies BOTH digivolve lines (Black Lv.5 cost 6 AND the special
                // [Digivolve] 9 from [Snatchmon]) → the §8-1-2-1 cost choice prompts; take the first.
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2, 3]),
                    )
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            me.stack().iter().filter(|x| *x == "T-VEM").count() >= 8,
            "≥8 Vemmon under Galacticmon"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon deleted (≥8 Vemmon)"
        );
    }

    // [All Turns] WouldLeave: an effect bounce is prevented by placing 4 [Vemmon] under-cards at the
    // deck bottom.
    #[test]
    fn would_leave_prevented_by_four_vemmon() {
        // &FOE must be registered: iid 20 (T-FOE) is the §4-22 Red colour source that makes p1's Red
        // BOUNCER Option legal to play; without it in the registry the play is illegal (no bounce).
        let reg = Registry::new(vec![&CARD, &VEMMON, &SNATCH, &BOUNCER, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — their bounce is an effect leave
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 30;
        // Galacticmon (top) with 4 Vemmon under it.
        let mut mon = inst(1, &["T-VEM", "T-VEM", "T-VEM", "T-VEM", "BT11-111"], false);
        mon.entered_turn = 0;
        g.players[0].battle.push(mon);
        g.players[1].battle.push(inst(20, &["T-FOE"], false)); // §4-22 Red colour source for the Red Option
        g.players[1].hand = vec!["T-BNC".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
        );
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseCards { min, .. } => {
                    assert_eq!(min, 4);
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2, 3]),
                    )
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Galacticmon did NOT leave (prevent paid)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 4,
            "4 [Vemmon] placed at the deck bottom"
        );
    }

    // §15-7-2: the prevent's `cost` is the REAL deck-bottom return of exactly 4 [Vemmon]
    // under-cards (the engine's cost gate reads that op's report; an empty / stand-in cost would be
    // vacuously "paid"). Pure run on the effect-leave; a fifth [Vemmon] and a non-Vemmon under-card
    // are NOT in the cost.
    #[test]
    fn prevent_cost_is_the_real_four_vemmon_return() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &SNATCH]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 30;
        // Stack (bottom→top): Snatchmon (idx 0), 5 Vemmon (idx 1..=5), Galacticmon (top).
        g.players[0].battle.push(inst(
            1,
            &[
                "T-SN", "T-VEM", "T-VEM", "T-VEM", "T-VEM", "T-VEM", "BT11-111",
            ],
            false,
        ));
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![1, 2, 3, 4])))),
            Answer::Indices(vec![0, 1, 2, 3]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT11-111".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(1),
                battle: false,
                kind: LeaveKind::ReturnedToHandOrDeck,
            },
            When::WouldLeave,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let effect = CARD
            .effects
            .iter()
            .find(|effect| effect.timing() == When::WouldLeave)
            .expect("registered prevent");
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            effect.test_run(&ctx).expect("no pause")
        else {
            panic!("expected a prevent");
        };
        let (outcome, _) =
            crate::sim::Sim::test_cost_body(effect, &ctx, &answers).expect("payment resolves");
        assert!(matches!(
            outcome,
            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                replace: crate::ReplaceData::PreventLeave,
                ..
            })
        ));
        assert!(
            matches!(
                           cost.as_slice(),
                           [crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                               host: 1,
            cards: crate::UnderCardSetData::Chosen(stack_indices),
                            .. }] if stack_indices == &vec![crate::SelectedUnderCardData::test_selected(1, 2), crate::SelectedUnderCardData::test_selected(1, 3), crate::SelectedUnderCardData::test_selected(1, 4), crate::SelectedUnderCardData::test_selected(1, 5)]
                       ),
            "the cost names exactly 4 [Vemmon] under-cards (not the Snatchmon, not the unselected first Vemmon): {cost:?}"
        );
    }

    // [Start of Your Main Phase]: trash the top card of the opponent's security stack.
    #[test]
    fn start_of_main_trashes_opponent_security_top() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // before main — advancing to Main fires the start-of-main trigger
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-111"], false));
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        // Advance to the main phase (the start-of-main trigger fires).
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "the opponent's top security card was trashed at the start of the main phase"
        );
    }
}
