//! BT24-040 Venusmon（ウェヌスモン） — Digimon / Yellow·Blue / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Shaman]/[Olympos XII]/[Iliad]/[TS].
//! Digivolve: Yellow·Blue Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[TS] trait: Cost 3.
//! [Effect]
//!   When this card would be played, if you have 3 or fewer security cards, reduce the play cost
//!     by 5.
//!   [On Play] [When Digivolving] Trash all digivolution cards of 1 of your opponent's Digimon.
//!     Then, until your opponent's turn ends, 2 of their Digimon or Tamers can't suspend or
//!     activate [When Digivolving] effects.
//!   [All Turns] [Once Per Turn] When any of your [TS] trait Digimon would leave the battle area
//!     other than by your effects, by placing 1 other Digimon with no digivolution cards as the
//!     bottom security card, they don't leave.
//! [Inherited] (none)
//! Q&A: Q5622–Q5625 — "can't activate [When Digivolving] effects" blocks both the trigger AND
//!   other effects activating it, including its "by" cost. Q5623 — a combined [When Digivolving][When Attacking] box still activates on the
//!   ATTACKING timing. Q5626 — a blocked activation does not consume the [X Per Turn] (the choke
//!   suppresses the enqueue, so no OPT key is burned). Q5781 — "other Digimon" = other than the
//!   leaver (when several would leave, any non-chosen one qualifies). Q5621 — one
//!   activation protects all qualifying [TS] Digimon in the same leave batch.

use crate::card_query::catalog::bt24_040 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_040::LOCK_PICK;
use crate::decision::prompt::catalog::bt24_040::RESCUE_GATE;
use crate::decision::prompt::catalog::bt24_040::RESCUE_PICK;
use crate::decision::prompt::catalog::bt24_040::TRASH_PICK;

/// `[On Play]/[When Digivolving]`: trash ALL digivolution cards of 1 opponent Digimon; then 2 of
/// their Digimon or Tamers can't suspend or activate [When Digivolving] effects until their turn
/// ends.
fn strip_then_lock(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PICK)? {
        // Q2007: an empty pile still permits a replacement before the independent lock.
        ops.push(Op::TrashBottomDigivolution {
            iid: t,
            count: Declared::All,
        });
    }
    let next = move |ctx: &Ctx| -> RunResult {
        let mut ops = Vec::new();
        // "2 of their Digimon or Tamers" — a mixed pool over the opponent's battle instances.
        let opp = 1 - ctx.controller;
        let pool: Vec<Iid> = ctx
            .game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect();
        let want = u8::try_from(pool.len().min(2)).unwrap_or(2);
        if want > 0 {
            let dur = until_their_turn_end(ctx);
            {
                let batch_targets = ctx.pick_from_iids_prompt(pool, want, want, &LOCK_PICK)?;
                ops.extend(
                    Simultaneous::Restrict {
                        targets: batch_targets.clone(),
                        restriction: Restriction::Suspend,
                        duration: dur.clone(),
                    }
                    .into_ops(),
                );
                ops.extend(
                    Simultaneous::Restrict {
                        targets: batch_targets.clone(),
                        restriction: Restriction::WhenDigivolvingEffects,
                        duration: dur,
                    }
                    .into_ops(),
                );
            }
        }
        Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        })
    };
    if ops.is_empty() {
        next(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| next(ctx)))
    }
}

/// `[All Turns][OPT]` board leave-prevent: your [TS] Digimon would leave other than by your
/// effects — by placing 1 OTHER no-digivolution-cards Digimon as the bottom security card, it
/// doesn't leave.
fn prevented_targets(ctx: &Ctx) -> Vec<Iid> {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return vec![];
    };
    let targets: Vec<Iid> = members
        .iter()
        .filter(|m| {
            m.by_player != Some(ctx.controller)
                && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && d.is_digimon
                        && d.matches_trait(&query::TRAIT_EXACT_TS)
                })
        })
        .map(|m| m.iid.clone())
        .collect();
    targets
}
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let targets = prevented_targets(ctx);
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RESCUE_GATE),
        payment: CostPlan::One(CostPart::FieldToSecurity {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    let targets = prevented_targets(ctx);
                    ctx.all_digimons(Filter::any_digimon().max_digivolution_cards(0))
                        .into_iter()
                        .filter(|candidate| targets.iter().any(|target| target != candidate))
                        .collect()
                },
                prompt: &RESCUE_PICK,
                auto_single: false,
            },
            top: false,
            face_up: false,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

/// Would-be-played: -5 while your security is 3 or fewer (read live at play time).
fn security_le3_discount(pctx: &PersistentCtx) -> i32 {
    let le3 = pctx.game.security_len(pctx.controller) <= 3;
    if le3 { 5 } else { 0 }
}

pub static CARD: CardDef = CardDef {
    number: "BT24-040",
    name: "ウェヌスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    play_cost_mods: &[PlayCostMod {
        reduction: security_le3_discount,
    }],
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
                "[On Play] [When Digivolving] Trash all digivolution cards of 1 of your opponent's Digimon. Then, until your opponent's turn ends, 2 of their Digimon or Tamers can't suspend or activate [When Digivolving] effects.",
                "【登場時】【進化時】相手のデジモン1体の進化元を全て破棄する。その後、相手のターン終了まで、相手のデジモン/テイマー2体はレストできず、【進化時】効果は発揮しない。",
                "【登場時】【進化時】廢除對方1隻數碼寶貝全數的進化元卡。之後，在對方回合結束前，對方2隻數碼寶貝/馴獸師無法休息、不會發揮【進化時】效果。",
                "【登场时】【进化时】丢弃对方1只数码宝贝的所有进化源。此后，直到对方的回合结束为止，对方的2只数码宝贝/驯兽师无法转换为休息状态，且不发动【进化时】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [TS] trait Digimon would leave the battle area other than by your effects, by placing 1 other Digimon with no digivolution cards as the bottom security card, they don't leave.",
                "【お互いのターン】[ターンに1回]特徴に「TS」を持つ自分のデジモンが自分の効果以外でバトルエリアを離れるとき、進化元を持たない他のデジモン1体をセキュリティの下に置くことで、離れない。",
                "【雙方回合】［每回合1次］我方擁有「TS」特徵的數碼寶貝因我方效果以外的原因即將離開戰鬥區時，將1隻其他未持有進化元的數碼寶貝放置在安全區下面，即不會離開。",
                "【双方的回合】[每回合1次]当我方拥有“TS”特征的数码宝贝因我方效果以外的方式将要离开战斗区时，可将另1只没有进化源的数码宝贝置于安防区最下方，并使其不会离开。",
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
                run: |ctx| strip_then_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| strip_then_lock(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_U: CardDef = CardDef {
        number: "T-OU",
        name: "OppUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TS_MON: CardDef = CardDef {
        number: "T-TS",
        name: "TSmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Yellow Lv.5 digivolve target for the printed line (cost 4).
    static HOST5Y: CardDef = CardDef {
        number: "T-H5Y",
        name: "Host5ymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // An effect-deletion driver (an Option that deletes 1 chosen Digimon).
    fn del_any(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::any_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del_any(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(5) && r.cost == 3)
        );
        assert!(test_base_traits(&CARD).any(|t| t == "TS"));
    }

    // Regression (D4/Q5621): TWO [TS] Digimon leaving in ONE op batch are BOTH saved by
    // a single bottom-security placement (one OPT burn). Revert to `Replace::PreventLeave` → the
    // [Once Per Turn] cap stops the second → this fails.
    #[test]
    fn one_placement_saves_all_simultaneous_ts_leavers() {
        // The opponent's [Main]: delete BOTH our [TS] Digimon (iids 1 and 3) in one op batch.
        static MASS_DELETER: CardDef = CardDef {
            number: "T-MDEL",
            name: "Massdeleter",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(
                        crate::SimultaneousData::Delete {
                            targets: vec![ctx.game.test_reference(1), ctx.game.test_reference(3)],
                        }
                        .into_ops(),
                    ))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TS_MON, &PLAIN, &OPP_TOP, &MASS_DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TS"])); // qualifier A
        g.players[0].battle.push(inst(3, &["T-TS"])); // qualifier B
        g.players[0].battle.push(inst(2, &["BT24-040"])); // the rescuer
        g.players[0].battle.push(inst(4, &["T-PLAIN"])); // the placement cost body
        g.players[1].battle.push(inst(10, &["T-OTOP"])); // a red field card (the Option's colour)
        g.players[1].hand = vec!["T-MDEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the rescue gate
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&4) => {
                    e.answer_choice(Answer::Iids(vec![4])) // pay with the plain body
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "stuck on {:?}", e.decision());
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1)
                && c.players[0].battle.iter().any(|i| i.iid == 3),
            "ONE activation saved BOTH simultaneously-leaving [TS] Digimon (Q5621)"
        );
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 4),
            "the cost body left the field"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "exactly ONE placement was paid (the bottom security card)"
        );
    }

    // The would-be-played reduction: with ≤3 security the play cost is 12 - 5 = 7; the [On Play]
    // then strips the opponent's stack and locks 2 targets.
    #[test]
    fn discounted_play_strips_and_locks() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_U, &OPP_TAMER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-040".into()];
        g.players[0].security = vec!["T-PLAIN".into(); 3]; // ≤3 → -5
        g.players[1]
            .battle
            .push(inst(20, &["T-OU", "T-OU", "T-OTOP"]));
        g.players[1].battle.push(inst(21, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if e.decision().expect("d").prompt.label.as_ref() == Some(&LOCK_PICK) {
                assert_eq!(
                    e.game().players[1]
                        .battle
                        .iter()
                        .find(|i| i.iid == 20)
                        .expect("target")
                        .stack()
                        .len(),
                    1
                );
                assert_eq!(e.game().players[1].trash.len(), 2);
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options == vec![20] => {
                    e.answer_choice(Answer::Iids(vec![20])) // the strip target (the only opp Digimon)
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20, 21])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 8 - 7, "played for 12 - 5 = 7 (≤3 security)");
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-OTOP".to_string()],
            "all digivolution cards trashed (the top stays)"
        );
        for iid in [20, 21] {
            assert!(
                crate::state::restriction_active(c, &reg, iid, Restriction::Suspend),
                "{iid} can't suspend"
            );
            assert!(
                crate::state::restriction_active(c, &reg, iid, Restriction::WhenDigivolvingEffects),
                "{iid} can't activate [When Digivolving] effects"
            );
        }
    }

    // With 4+ security the reduction is off: the full cost 12 is paid.
    #[test]
    fn no_discount_with_four_security() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-040".into()];
        g.players[0].security = vec!["T-PLAIN".into(); 4]; // 4 > 3 → no reduction
        g.players[1].battle.push(inst(20, &["T-OTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(e.committed().memory, 10 - 12, "the full cost 12 was paid");
    }

    // [All Turns][OPT]: an opponent-effect deletion of your [TS] Digimon is prevented by placing
    // 1 other no-digivolution Digimon as the bottom security card.
    #[test]
    fn ts_leave_prevented_by_bottom_security_cost() {
        let reg = Registry::new(vec![&CARD, &TS_MON, &PLAIN, &OPP_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-040"]));
        g.players[0].battle.push(inst(2, &["T-TS"])); // the [TS] leaver
        g.players[0].battle.push(inst(3, &["T-PLAIN"])); // the no-digivolution cost body
        g.players[0].security = vec!["T-PLAIN".into()];
        g.players[1].battle.push(inst(20, &["T-OTOP"])); // the deleter's red colour source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // the deleter targets the [TS] Digimon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3])) // pay with the plain Digimon
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [TS] Digimon did not leave (prevented)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the cost Digimon left the battle area"
        );
        assert_eq!(c.players[0].security.len(), 2, "placed into security");
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("T-PLAIN"),
            "placed as the BOTTOM security card"
        );
    }

    // A non-[TS] leaver never offers the rescue gate.
    #[test]
    fn non_ts_leaver_not_offered() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &OPP_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-040"]));
        g.players[0].battle.push(inst(3, &["T-PLAIN"])); // NOT a [TS] Digimon
        g.players[1].battle.push(inst(20, &["T-OTOP"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("the rescue gate must not be offered for a non-[TS] leaver")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 3),
            "the non-[TS] Digimon left normally"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Venusmon strips the opponent's digivolution stack and locks 2 targets.
    #[test]
    fn when_digivolving_strips_and_locks() {
        let reg = Registry::new(vec![&CARD, &HOST5Y, &OPP_TOP, &OPP_U, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-H5Y"]));
        g.players[0].hand = vec!["BT24-040".into()];
        g.players[1]
            .battle
            .push(inst(20, &["T-OU", "T-OU", "T-OTOP"]));
        g.players[1].battle.push(inst(21, &["T-OTAM"]));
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
                DecisionKind::ChooseDigimon { options, .. } if options == vec![20] => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20, 21])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-OTOP".to_string()],
            "all digivolution cards trashed (the top stays)"
        );
        for iid in [20, 21] {
            assert!(
                crate::state::restriction_active(c, &reg, iid, Restriction::Suspend),
                "{iid} can't suspend"
            );
        }
    }
}
