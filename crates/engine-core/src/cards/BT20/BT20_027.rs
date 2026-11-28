//! BT20-027 Slayerdramon（スレイヤードラモン） — Digimon / Blue·Red (DUAL) / Lv.6 / DP 12000 / play cost 12 / Mega /
//!   Vaccine / [Dragonkin].
//! Digivolve: Blue·Red Lv.5: Cost 4.
//! [Special Digivolution Condition] [Digivolve] [Wingdramon]/[Groundramon]: Cost 3.
//! [Effect]
//!   ＜Piercing＞ (When this attacks and deletes a Digimon in battle, deals damage to the security too.)
//!   [On Play] [When Digivolving] Trash any 3 digivolution cards of 1 of your opponent's Digimon. Then,
//!     delete 1 of their Digimon with no digivolution cards.
//!   [All Turns] [Once Per Turn] When your opponent's security stack is removed from, 1 of your Digimon
//!     with [Dracomon] or [Examon] in its text may unsuspend.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any of your Digimon with [Dracomon] or [Examon] in their texts
//!     would leave the battle area other than in battle, by suspending this Digimon, they don't leave.
//! [Security] (none)
//! Q&A:
//!   Q4316 — the [All Turns] unsuspend may target 1 of your Digimon with [Dracomon] in its text OR 1
//!     with [Examon] in its text.
//!   Q4317/Q4318/Q4319 — "X in its text" = name/traits/effects/inherited/(Rule)/reqs/DNA/etc.; the
//!     inherited prevent protects ALL such leavers at once without choosing.
//!
//! References: §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_027::DELETE_PICK;
use crate::decision::prompt::catalog::bt20_027::KEEP_GATE;
use crate::decision::prompt::catalog::bt20_027::TRASH_TARGET_PICK;
use crate::decision::prompt::catalog::bt20_027::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt20_027::UNSUSPEND_PICK;

/// Number of digivolution cards under `iid` (stack height minus the top).
fn dvc_count(ctx: &Ctx, iid: Iid) -> usize {
    ctx.game
        .instance(&iid)
        .map(|i| i.digivolution_len())
        .unwrap_or(0)
}

/// `[On Play]`/`[When Digivolving]`: trash any 3 of 1 opponent Digimon's digivolution cards, then
/// delete 1 of their Digimon with no digivolution cards (post-trash board).
fn trash_then_delete(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // Step 1 — "Trash any 3 digivolution cards of 1 of your opponent's Digimon." Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let with_dvc: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if let Some(target) = ctx
        .pick_from_iids_prompt(with_dvc, 1, 1, &TRASH_TARGET_PICK)?
        .first()
        .cloned()
    {
        // "any 3" carries no "may": §15-1-5 mandatory, §1-3-2 as many as possible — the engine
        // forces the pick at 3 (fewer only when the pile holds fewer), face-down cards included.
        ops.push(Op::TrashChosenDigivolution {
            iid: target,
            count: Declared::Fixed(3),
            digiburst: false,
            selected: None,
        });
    }
    if ops.is_empty() {
        delete_bare(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| delete_bare(ctx)))
    }
}

fn delete_bare(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let no_dvc: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| dvc_count(ctx, iid.clone()) == 0)
        .collect();
    if let Some(iid) = ctx
        .pick_from_iids_prompt(no_dvc, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::Delete { iid });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[All Turns][OPT]` `When::WhenSecurityRemoved`: a card left the OPPONENT's security stack → you MAY
/// unsuspend 1 of your [Dracomon]/[Examon]-text Digimon.
fn on_opp_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    // "1 of your Digimon with [Dracomon] or [Examon] in its text" — §4-23-2: the TOP card's print.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            crate::card_query::catalog::bt20_027::TEXT_DRACOMONEXAMON.matches_top(
                ctx.game,
                ctx.registry,
                iid,
            )
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[All Turns][OPT]` board-wide leave PREVENT: when one of the controller's
/// [Dracomon]/[Examon]-text Digimon would leave OTHER THAN in battle, by suspending THIS Digimon
/// (the carrier), they don't leave.
static DRACOMON_EXAMON_LEAVE_PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (!m.battle)
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && (d.is_digimon
                                && crate::card_query::catalog::bt20_027::TEXT_DRACOMONEXAMON
                                    .matches_event(d))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static DRACOMON_EXAMON_LEAVE_PREVENT_STAGES: EffectStage =
    DRACOMON_EXAMON_LEAVE_PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT20-027",
    name: "スレイヤードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Wingdramon]/[Groundramon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("ウイングドラモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 3,
            name_exact: Some("グラウンドラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    properties: &[Property::Piercing],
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
                "[On Play] [When Digivolving] Trash any 3 digivolution cards of 1 of your opponent's Digimon. Then, delete 1 of their Digimon with no digivolution cards.",
                "【登場時】【進化時】相手のデジモン1体の進化元を選んで3枚破棄する。その後、進化元を持たない相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】選擇並廢除3張對方1隻數碼寶貝的進化元卡。之後，消滅對方1隻未持有進化元的數碼寶貝。",
                "【登场时】【进化时】选择并丢弃对方1只数码宝贝的3张进化源。此后，消灭对方1只没有进化源的数码宝贝。",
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
                "[All Turns] [Once Per Turn] When your opponent's security stack is removed from, 1 of your Digimon with [Dracomon] or [Examon] in its text may unsuspend.",
                "【お互いのターン】[ターンに1回]相手のセキュリティが減ったとき、「ドラコモン」/「エグザモン」の記述がある自分のデジモン1体をアクティブにできる。",
                "【雙方回合】［每回合1次］對方安全區卡片減少時，我方1隻有記載「天龍獸」/「艾克薩獸」的數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当对方的安防卡牌减少时，可以将我方1只记述有“龙仔兽”/“艾可萨兽”的数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon with [Dracomon] or [Examon] in their texts would leave the battle area other than in battle, by suspending this Digimon, they don't leave.",
                "【お互いのターン】[ターンに1回]「ドラコモン」/「エグザモン」の記述がある自分のデジモンがバトル以外でバトルエリアを離れるとき、このデジモンをレストさせることで、離れない。",
                "【雙方回合】［每回合1次］我方有記載「天龍獸」/「艾克薩獸」的數碼寶貝因對戰以外的原因即將離開戰鬥區時，使此數碼寶貝休息，即不會離開。",
                "【双方的回合】[每回合1次]当我方记述有“龙仔兽”/“艾可萨兽”的数码宝贝因战斗以外的方式将要离开战斗区时，可将此数码宝贝转换为休息状态，并使其不会离开。",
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
                run: |ctx| trash_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opp_security_removed(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &DRACOMON_EXAMON_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WING5: CardDef = CardDef {
        number: "T-W5",
        name: "ウイングドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static UNDER_A: CardDef = CardDef {
        number: "T-UA",
        name: "Undera",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static UNDER_B: CardDef = CardDef {
        number: "T-UB",
        name: "Underb",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    const FOE_TOP: CardDef = CardDef {
        number: "T-FT",
        name: "Foetop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_BARE: CardDef = CardDef {
        number: "T-FB",
        name: "Foebare",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Dracomon]-text Digimon (BT20-002 is enumerated in `has_dracomon_examon_in_text`).
    static DRACO_TEXT: CardDef = CardDef {
        number: "BT20-002",
        name: "ベビドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: trash the target's 2 digivolution cards (it has exactly 2), leaving it with
    // none, then delete it as a "no digivolution cards" Digimon (post-trash board).
    #[test]
    fn trash_all_dvc_then_delete_same_target() {
        let reg = Registry::new(vec![&CARD, &WING5, &UNDER_A, &UNDER_B, &FOE_TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-W5"], false)); // Wingdramon source (Lv.5)
        g.players[0].hand = vec!["BT20-027".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        // opp with 2 dvc (UA, UB) under FOE_TOP.
        g.players[1]
            .battle
            .push(inst(10, &["T-UA", "T-UB", "T-FT"], false));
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
                DecisionKind::ChooseDigimon { .. } => {
                    if e.decision().expect("decision").prompt.label.as_ref() == Some(&DELETE_PICK) {
                        assert_eq!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .expect("target")
                                .stack(),
                            vec!["T-FT"]
                        );
                        assert_eq!(e.game().players[1].trash.len(), 2);
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    // trash all available dvc (both UA, UB).
                    let all: Vec<usize> = (0..options.len()).collect();
                    e.answer_choice(Answer::Indices(all))
                }
                // WING5 (mono-Blue Lv.5) now satisfies both the split colour line (cost 4)
                // and the named [Wingdramon] line (cost 3) — pick the cheaper (index 0 of [3, 4]).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the de-stacked opp (now no dvc) was deleted in step 2"
        );
    }

    // box0 [On Play] (same body as box1): trash a bare opponent Digimon's (0 dvc) nothing (nothing to
    // trash), then delete it as "no digivolution cards" (step 2).
    #[test]
    fn on_play_deletes_bare_opp() {
        let reg = Registry::new(vec![&CARD, &FOE_BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-027".into()];
        g.players[1].battle.push(inst(10, &["T-FB"], false)); // no dvc — no trash target, but a delete target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the no-dvc opp was deleted in step 2"
        );
    }

    #[test]
    fn blocked_or_partial_trash_does_not_predict_a_bare_target() {
        static WHOLE: CardDef = CardDef {
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DigivolutionTrashByEffects)]
                }),
            }],
            ..FOE_TOP
        };
        static PART: CardDef = CardDef {
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                        &const { crate::NameRef::test_exact("Undera") },
                    ))]
                }),
            }],
            ..FOE_TOP
        };
        for (top, trashed) in [(&WHOLE, 0), (&PART, 1)] {
            let reg = Registry::new(vec![&CARD, &WING5, &UNDER_A, &UNDER_B, top, &FOE_BARE]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["T-W5"], false));
            g.players[0].hand = vec!["BT20-027".into()];
            g.players[1]
                .battle
                .push(inst(10, &["T-UA", "T-UB", "T-FT"], false));
            g.players[1].battle.push(inst(11, &["T-FB"], false));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut saw_delete = false;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("decision").clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { options, .. }
                        if d.prompt.label.as_ref() == Some(&DELETE_PICK) =>
                    {
                        saw_delete = true;
                        assert_eq!(options, vec![11]);
                        assert_eq!(e.game().players[1].trash.len(), trashed);
                        assert_eq!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .expect("protected target")
                                .stack()
                                .len(),
                            3 - trashed
                        );
                        e.answer_choice(Answer::Iids(vec![11]))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                    DecisionKind::ChooseCards { options, .. } => {
                        e.answer_choice(Answer::Indices((0..options.len()).collect()))
                    }
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(saw_delete);
            assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
            assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 11));
        }
    }

    // Special digivolve lines + ＜Piercing＞.
    #[test]
    fn special_lines_and_piercing() {
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ウイングドラモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("グラウンドラモン") && r.cost == 3)
        );
    }

    // [All Turns][OPT]: opponent security removed (p0 attacks p1's player) → unsuspend a
    // [Dracomon]/[Examon]-text Digimon.
    #[test]
    fn unsuspends_dracomon_text_on_opp_security_removed() {
        let reg = Registry::new(vec![&CARD, &DRACO_TEXT, &FOE_TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        // Slayerdramon in play (the reactor) + a suspended [Dracomon]-text Digimon.
        g.players[0].battle.push(inst(1, &["BT20-027"], false));
        g.players[0].battle.push(inst(2, &["BT20-002"], true)); // suspended draco-text
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.suspended)
                .unwrap_or(true),
            "the [Dracomon]-text Digimon was unsuspended"
        );
    }

    // Inherited [All Turns][OPT] WouldLeaveBoard: an effect bounce of a [Dracomon]-text ally (non-battle)
    // is prevented by suspending the carrier.
    #[test]
    fn inherited_prevents_non_battle_leave_by_suspending_carrier() {
        // An opponent Option that returns p0's iid 6 (the draco-text victim) to hand.
        static BOUNCE: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncer",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(6),
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN, &DRACO_TEXT, &BOUNCE, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts
        g.phase = Phase::Main;
        g.turn_count = 4;
        // Memory on p1's (the turn player's) side so p1's turn does NOT immediately hand over —
        // absolute convention: `+` is p0's side, so a player-1 turn must sit on the negative side
        // (memory = +5 here would mean p1's turn is already over → an instant handover whose p0
        // unsuspend phase would undo the carrier's suspend cost).
        g.memory = -5;
        g.next_iid = 30;
        // p0 carrier: Slayerdramon buried (inherited live) under a plain top → can suspend.
        g.players[0]
            .battle
            .push(inst(5, &["BT20-027", "T-PLN"], false));
        // p0 victim: a [Dracomon]-text Digimon.
        g.players[0].battle.push(inst(6, &["BT20-002"], false));
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the prevent
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 6),
            "the bounce was prevented"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.suspended)
                .unwrap_or(false),
            "the carrier suspended (the cost)"
        );
    }
    /// §4-23-2: a Digimon's text is its TOP card's. [Dracomon]/[Examon] printed on a BURIED digivolution
    /// card is that card's text, so this card's gate does not see it; the same card on top does.
    #[test]
    fn a_buried_text_card_is_not_the_digimons_text() {
        static DRACO: CardDef = CardDef {
            number: "T-DRACO",
            name: "ドラコモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DRACO, &UNDER_B]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-DRACO", "T-UB"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-UB", "T-DRACO"], false));
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::DracomonExamon).matches_top(
                crate::state::Board::full(&g, 0),
                &reg,
                1
            ),
            "buried only — that text belongs to the digivolution card"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::DracomonExamon).matches_top(
                crate::state::Board::full(&g, 0),
                &reg,
                2
            ),
            "the top prints it"
        );
    }
}
