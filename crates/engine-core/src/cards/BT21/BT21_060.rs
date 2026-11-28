//! BT21-060 Destromon（デストロモン） — Digimon / Black / Lv.5 / DP 10000 / play 10 / Ultimate / Unknown / [Unknown]·
//!   [LIBERATOR].
//! Digivolve: Black Lv.4: Cost 5. PLUS [Special Digivolution Condition] [Digivolve] [Vemmon]: Cost 6.
//! [Effect]
//!   [When Digivolving] Until your opponent's turn ends, their effects can't trash this Digimon's
//!     stacked cards. Then, to 1 of your opponent's Digimon, ＜De-Digivolve 1＞ for every 2 [Vemmon]
//!     in this Digimon's digivolution cards.
//!   [All Turns] When this Digimon would leave the battle area, you may play 1 [Vemmon] from its
//!     digivolution cards without paying the cost.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by returning 2
//!     [Vemmon] from this Digimon's digivolution cards to the bottom of the deck, end that attack.
//! [Security] (none)
//! Q&A: Q4563 — "can't trash stacked cards" protects BOTH the top-stacked and under cards from being
//!   trashed by the opponent's effects. Q4564 — the inherited "by returning 2 [Vemmon]" cost is
//!   all-or-nothing (§15-7-3 — partial payment can't meet the condition). Q4729/Q4730 — "end the attack"
//!   is a TIMING change (works even vs an effect-immune attacker).
//!
//! `When Digivolving` grants stack-trash immunity through the opponent's turn, then reads the
//! post-grant board for repeated ＜De-Digivolve 1＞. The inherited By cost returns exactly 2 [Vemmon]
//! before ending the attack (Q4564).

use crate::card_query::catalog::bt21_060 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_060::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt21_060::END_ATTACK_GATE;
use crate::decision::prompt::catalog::bt21_060::PLAY_GATE;
use crate::decision::prompt::catalog::bt21_060::PLAY_PICK;

/// The stack indices of [Vemmon]-named digivolution cards (strictly below the top) of `host`,
/// bottom→top order.
fn vemmon_under_indices(ctx: &Ctx, host: Iid) -> Vec<usize> {
    ctx.game.instance(&host).map_or(Vec::new(), |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| query::PRINTED_1.matches(d))
            .map(|(i, _)| i)
            .collect()
    })
}

fn dedigivolve_after_immunity(ctx: &Ctx, me: Iid) -> RunResult {
    let n = (vemmon_under_indices(ctx, me).len() / 2) as u8;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(
            ctx.all_digimons(Filter::opponent_digimon()),
            1,
            1,
            &DEDIGIV_PICK,
        )?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(
        (0..n)
            .map(|_| Op::DeDigivolve {
                iid: iid.clone(),
                max: 1,
            })
            .collect(),
    ))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::GrantImmunity {
            targets: vec![me.clone()],
            immunity: Immunity::DigivolutionTrashByEffects,
            duration: until_their_turn_end(ctx),
        }],
        move |ctx, _| dedigivolve_after_immunity(ctx, me),
    ))
}

fn would_leave_play_vemmon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    let vem = vemmon_under_indices(ctx, me.clone());
    if vem.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        // "play 1 [Vemmon]" — pick which under-card (collapses when one qualifies).
        let Some(selected) = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_card_prompt(&me, |d| query::PRINTED_1.matches(&d), &PLAY_PICK),
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

static INHERITED_END_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.game.turn() != ctx.controller && matches!(ctx.event.clone(), Event::Attacking { .. })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&END_ATTACK_GATE),
        payment: CostPlan::One(CostPart::ReturnDigivolutionToDeck {
            host: CostPlacementHost::This,
            accept: |d| query::PRINTED_1.matches(&d),
            count: CostCardCount::Exact(2),
            distinct_names: false,
            auto_all: true,
            prompt: &UNDER_RETURN_PICK,
        }),
        benefit: &EffectStage::Process(|_ctx, _| Ok(Outcome::Sequence(vec![Op::EndTheAttack]))),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-060",
    name: "デストロモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Vemmon]: Cost 6.
        DigivolveReq {
            name_exact: Some("ベムモン"),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNKNOWN, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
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
                "[When Digivolving] Until your opponent's turn ends, their effects can't trash this Digimon's stacked cards. Then, to 1 of your opponent's Digimon, ＜De-Digivolve 1＞ for every 2 [Vemmon] in this Digimon's digivolution cards.",
                "【進化時】相手のターン終了まで、このデジモンに重ねられているカードは相手の効果で破棄されない。その後、相手のデジモン1体をこのデジモンの進化元の「ベムモン」2枚ごとに、≪退化1≫。",
                "【進化時】在對方回合結束前，疊放在此數碼寶貝的卡片不會因對方的效果被廢除。之後，此數碼寶貝的進化元中每有2張「異眼獸」，將對方1隻數碼寶貝《退化1》。",
                "【进化时】直到对方的回合结束为止，重叠在此数码宝贝中的卡牌不会因对方效果而被丢弃。此后，此数码宝贝的进化源中每有2张“贝姆兽”，将对方的1只数码宝贝《退化1》。",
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
                "[All Turns] When this Digimon would leave the battle area, you may play 1 [Vemmon] from its digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、「ベムモン」1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，「異眼獸」1張不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张“贝姆兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by returning 2 [Vemmon] from this Digimon's digivolution cards to the bottom of the deck, end that attack.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、このデジモンの進化元から、「ベムモン」2枚をデッキの下に戻すことで、そのアタックを終了する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，從此數碼寶貝的進化元中，將2張「異眼獸」放回卡組下面，使該攻擊結束。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可从此数码宝贝的进化源中，将2张“贝姆兽”放回到卡组最下方，并结束该次攻击。",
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
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_play_vemmon(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                stages: &INHERITED_END_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEM: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A p1 [Main] Digimon whose effect trashes the bottom digivolution card of p0's iid 1 (tests N5).
    fn trash_p0_bottom(_ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashBottomDigivolution {
                iid: _ctx.game.test_reference(1),
                count: Declared::Fixed(1),
            },
        ]))
    }
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_p0_bottom(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    // A p0 observer that produces an effect-driven digivolution at the start of p1's turn.
    // It makes the duration's opponent-turn branch observable through the normal trigger path.
    fn opponent_turn_digivolve(ctx: &Ctx) -> RunResult {
        if ctx.game.turn() == ctx.controller {
            return Ok(crate::OutcomeData::Nothing);
        }
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::EffectDigivolveFromHand {
                target: ctx.game.test_reference(1),
                hand_index: 0,
                payment: Payment::WithoutPaying,
                controller: 0,
                requirements: RequirementMode::test_ignore_all(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        ]))
    }
    static OPP_TURN_DIGI: CardDef = CardDef {
        number: "T-ODIGI",
        name: "OpponentTurnDigivolve",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::StartOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| opponent_turn_digivolve(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: 4 [Vemmon] under → De-Digivolve 2; and the N5 immunity protects the stack.
    #[test]
    fn digivolving_dedigivolves_per_two_vemmon_and_grants_immunity() {
        let reg = Registry::new(vec![&CARD, &VEM, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        // A [Vemmon] source with 4 [Vemmon] under it (the special [Digivolve] [Vemmon] line, cost 6).
        g.players[0].battle.push(inst(
            1,
            &["T-VEM", "T-VEM", "T-VEM", "T-VEM", "T-VEM"],
            false,
        ));
        g.players[0].hand = vec!["BT21-060".into()];
        g.players[0].deck = vec!["T-OB".into()];
        // A THREE-card stack (Lv.5 over Lv.4 over Lv.3): the only board on which the two shapes
        // differ. As 2 independent ＜De-Digivolve 1＞ instances (Q5628) each range is 1..1 and no
        // window opens; collapsed into one `max: 2` the ceiling would be 2 and §16-12 would hand
        // the controller a declaration this printing never grants.
        g.players[1]
            .battle
            .push(inst(10, &["T-OB", "T-OT", "T-OT"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_number = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            saw_number |= matches!(kind, DecisionKind::ChooseNumber { .. });
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // Answering the maximum keeps a collapsed `max: 2` peeling the same 2 cards, so
                // the board assertion below cannot catch the collapse — `saw_number` is what does.
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_number,
            "Q5628/§16-12: two independent 1..1 instances — no declaration may be asked"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "opponent ＜De-Digivolve 1＞'d twice (4 [Vemmon] / 2) down to its base"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DigivolutionTrashByEffects)),
            "N5 immunity granted to self"
        );
    }

    // The card can be made to digivolve during either player's turn. "Your opponent's turn"
    // must therefore be resolved from the live controller/turn relation, not hardcoded.
    #[test]
    fn n5_duration_is_bound_to_the_controllers_opponents_turn() {
        fn duration_for_turn(turn: Pid) -> Duration {
            let reg = Registry::new(vec![&CARD, &VEM]);
            let mut g = Game::new();
            g.turn = turn;
            g.phase = Phase::Main;
            g.players[0]
                .battle
                .push(inst(1, &["T-VEM", "BT21-060"], false));
            let ctx = Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("BT21-060".into()),
                0,
                crate::LiveEvent::Digivolved {
                    iid: 1,
                    dna: false,
                    from_trash: false,
                    by_effect: true,
                    levels: None,

                    source_was_digimon: false,
                },
                When::WhenDigivolving,
                None,
                None,
                None,
                &[],
                0,
            );
            let crate::OutcomeData::ThenSequence { ops, .. } =
                when_digivolving(&ctx).expect("no pause")
            else {
                panic!("expected immunity before the independent De-Digivolve step");
            };
            let [crate::OpData::GrantImmunity { duration, .. }] = ops.as_slice() else {
                panic!("expected one immunity grant, got {ops:?}");
            };
            duration.clone()
        }

        assert_eq!(
            duration_for_turn(0),
            crate::DurationData::UntilNextTurn,
            "on the controller's turn, the immunity survives into the opponent's turn"
        );
        assert_eq!(
            duration_for_turn(1),
            crate::DurationData::ThisTurn,
            "on the opponent's turn, the immunity expires at the current turn's end"
        );
    }

    // An effect-driven digivolution can occur on the controller's opponent's turn. The real
    // trigger must grant `ThisTurn` there, then the engine must age it away at that same turn end.
    #[test]
    fn n5_opponent_turn_grant_expires_at_that_turn_end() {
        let reg = Registry::new(vec![&CARD, &VEM, &OPP_TURN_DIGI]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Unsuspend;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEM"], false));
        g.players[0].battle.push(inst(2, &["T-ODIGI"], false));
        g.players[0].hand = vec!["BT21-060".into()];
        g.players[0].deck = vec!["T-VEM".into(), "T-VEM".into()];
        g.players[1].deck = vec!["T-VEM".into(), "T-VEM".into()];
        let mut e = Engine::new(g, &reg);

        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("opponent-turn trigger decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => {
                    panic!("unexpected decision from the forced effect digivolution: {other:?}")
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        while e.committed().phase != Phase::Main {
            assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::DigivolutionTrashByEffects)),
            "the opponent-turn digivolution granted immunity"
        );

        crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
        assert_eq!(e.committed().turn, 0, "the opponent turn ended");
        assert!(
            !crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::DigivolutionTrashByEffects)),
            "the opponent-turn grant expired at that turn's end"
        );
    }

    // [All Turns] `WouldLeaveSelf`: before Destromon leaves, you may play 1 [Vemmon] from its
    // digivolution cards for free.
    #[test]
    fn would_leave_plays_vemmon_free() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VEM, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) deletes Destromon
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-VEM", "BT21-060"], false));
        g.players[1].battle.push(inst(2, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-VEM".to_string()]),
            "the [Vemmon] under-card was played for free before Destromon left"
        );
    }

    // inherited [Opponent's Turn][OPT] `When::WhenOpponentAttacks`: by returning 2 [Vemmon] from
    // Destromon's digivolution cards to the deck bottom, end the attack.
    #[test]
    fn inherited_end_attack_by_returning_two_vemmon() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK60",
            name: "Attackmon60",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static CARRIER60: CardDef = CardDef {
            number: "T-CAR60",
            name: "Carrier60mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VEM, &CARRIER60, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — they attack
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 30;
        // Destromon buried under a carrier with 2 [Vemmon] under-cards below it.
        g.players[0]
            .battle
            .push(inst(1, &["T-VEM", "T-VEM", "BT21-060", "T-CAR60"], false));
        g.players[1].battle.push(inst(10, &["T-ATK60"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let carrier = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            carrier.stack(),
            vec!["BT21-060".to_string(), "T-CAR60".to_string()],
            "the 2 [Vemmon] under-cards were returned to the deck bottom"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "the attacker still declared/suspended, but the attack itself was ended"
        );
    }

    // N5: the actual grant survives the controller's handover, blocks the opponent's effect,
    // then expires when that opponent turn ends.
    #[test]
    fn n5_grant_blocks_one_opponents_turn_then_expires() {
        let reg = Registry::new(vec![&CARD, &VEM, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEM"], false));
        g.players[0].hand = vec!["BT21-060".into()];
        g.players[0].deck = vec!["T-VEM".into(), "T-VEM".into()];
        g.players[1].battle.push(inst(2, &["T-TRSH"], false));
        g.players[1].deck = vec!["T-VEM".into(), "T-VEM".into()];
        let mut e = Engine::new(g, &reg);

        crate::cards::common::act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::DigivolutionTrashByEffects)),
            "the actual When Digivolving grant landed"
        );

        crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
        assert_eq!(e.committed().turn, 1, "p0 handed over to the opponent");
        crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Destromon remains")
                .stack()
                .iter()
                .filter(|card| *card == "T-VEM")
                .count(),
            1,
            "the immunity blocks the opponent's trash during their first turn"
        );

        crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
        crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
        assert_eq!(e.committed().turn, 1, "the next opponent turn opened");
        crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Destromon remains")
                .stack()
                .iter()
                .filter(|card| *card == "T-VEM")
                .count(),
            0,
            "the grant expired when the prior opponent turn ended"
        );
    }
}
