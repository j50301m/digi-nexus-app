//! BT24-102 Homeros（ホメロス） — Tamer / White / play 5 / [Iliad]·[TS].
//! [Effect]
//!   [Start of Your Main Phase] Gain 1 memory. Then, if you have 5 or more memory, suspend this
//!     Tamer and ＜Draw 1＞.
//!   [All Turns] All of your [TS] trait Digimon get +1000 DP.
//!   [End of Your Turn] By suspending this Tamer, you may activate 1 [On Play] or
//!     [When Digivolving] effect of 1 of your [Olympos XII] trait Digimon.
//! [Security] Play this card without paying the cost.
//!
//! References: Q5719, Q5720, Q5721, Q6029, Q6251.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_102::SUSPEND_GATE;

use crate::decision::prompt::catalog::bt24_102::MODE_ON_PLAY;
use crate::decision::prompt::catalog::bt24_102::MODE_WHEN_DIGIVOLVING;
use crate::decision::prompt::catalog::bt24_102::TARGET_PICK;
use crate::decision::prompt::catalog::bt24_102::TIMING_PICK;

/// `[Start of Your Main Phase]`: gain 1; then if (post-gain) memory ≥ 5, suspend self + draw 1.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let me = ctx.self_iid.clone();
    Ok(Outcome::then_sequence(
        vec![Op::GainMemory {
            player: p,
            delta: 1,
        }],
        move |ctx, _applied| {
            // "Then, if you have 5 or more memory" — read on the memory as it stands after the gain
            // (§15-8-3-7; Q5719), rather than on a forecast +1.
            if ctx.memory_for(p) < 5 {
                return Ok(Outcome::Nothing);
            }
            let Some(me) = me else {
                return Ok(Outcome::Nothing);
            };
            // Q5720 mandatory, and there is no "by" here: §15-7 never enters it. Q6251: the two
            // ops are independent, so a prevented suspend still draws — one batch, not a `Paid`
            // chain whose gate would swallow the draw.
            Ok(Outcome::Sequence(vec![
                Op::Suspend { iid: me },
                Op::Draw { player: p, n: 1 },
            ]))
        },
    ))
}

/// "All of your [TS] trait Digimon" — the +1000 DP recipients.
fn ts_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt24_102::TRAIT_EXACT_1.matches(&d)
}

/// The live host's held boxes share timing prohibitions and OPT with actual invocation.
fn invocable_timings(ctx: &Ctx, iid: Iid) -> (bool, bool) {
    (
        ctx.has_invocable_held_effect(&iid, When::OnPlay),
        ctx.has_invocable_held_effect(&iid, When::WhenDigivolving),
    )
}

/// Your [Olympos XII] Digimon with at least one invocable box.
fn invocable_targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt24_102::TRAIT_EXACT_2),
    )
    .into_iter()
    .filter(|iid| {
        let (a, b) = invocable_timings(ctx, iid.clone());
        a || b
    })
    .collect()
}

/// `[End of Your Turn]`: by suspending this Tamer → activate 1 [On Play]/[When Digivolving]
/// effect of 1 of your [Olympos XII] Digimon.
const END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an unpayable suspend cost is never offered.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: the invocable-target pool is read in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let cands = invocable_targets(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(cands, 0, 1, &TARGET_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let when = match invocable_timings(ctx, target.clone()) {
                (true, true) => {
                    // Both timings offerable → the player picks one (Q5721: a restricted timing was
                    // already excluded above).
                    if ctx
                        .pick_mode_prompt(&[&MODE_ON_PLAY, &MODE_WHEN_DIGIVOLVING], &TIMING_PICK)?
                        == 0
                    {
                        When::OnPlay
                    } else {
                        When::WhenDigivolving
                    }
                }
                (true, false) => When::OnPlay,
                (false, true) => When::WhenDigivolving,
                (false, false) => return Ok(Outcome::Nothing),
            };
            Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
                target_iid: target,
                invocation: EffectInvocation {
                    as_this_effect: None,

                    all_boxes: false,
                    under_card: None,
                    optional: false,
                },
                when,
                include_under: false,
                only_bottom: false,
                only_top_under: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-102",
    name: "ホメロス",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::ILIAD, crate::TypeTrait::TS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] Gain 1 memory. Then, if you have 5 or more memory, suspend this Tamer and ＜Draw 1＞.",
                "【自分のメインフェイズ開始時】メモリー+1。その後、メモリーが5以上なら、このテイマーをレストさせ、≪1ドロー≫。",
                "【我方主要階段開始時】記憶體+1。之後，若記憶體在5以上，使此馴獸師休息，《1抽》。",
                "【我方的主要阶段开始时】内存值+1。此后，若内存值为5或更多，则将此驯兽师转换为休息状态，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By suspending this Tamer, you may activate 1",
                "【自分のターン終了時】このテイマーをレストさせることで、特徴に「オリンポス十二神」を持つ自分のデジモン1体の",
                "【我方回合結束時】使此馴獸師休息，可以發揮我方1隻擁有「奧林匹斯十二神族」特徴的數碼寶貝1項",
                "【我方的回合结束时】可将此驯兽师转换为休息状态，并可以发动我方1只拥有“奥林匹斯十二神族”特征的数码宝贝的1个",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(ts_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Olympos XII] Digimon with a ONCE-PER-TURN [On Play] box that draws 1 (the Q6029 canary).
    static OLY: CardDef = CardDef {
        number: "T-OLY",
        name: "Olympmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::OLYMPOS_XII, crate::TypeTrait::TS],
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static TSMON: CardDef = CardDef {
        number: "T-TS",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: memory 4 → gain 1 → 5 (≥5) → mandatory suspend + draw;
    // memory 3 → 4 (<5) → no suspend, no draw (Q5719/Q5720).
    #[test]
    fn start_of_main_gain_then_conditional_suspend_draw() {
        for (start, expect_mem, expect_suspended, expect_hand) in
            [(4, 5, true, 1), (3, 4, false, 0)]
        {
            let reg = Registry::new(vec![&CARD, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding;
            g.turn_count = 3;
            g.memory = start;
            g.next_iid = 20;
            g.players[0].battle.push(inst(1, &["BT24-102"]));
            g.players[0].deck = vec!["T-FILL".into(); 2];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 10 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(false));
            }
            let c = e.committed();
            assert_eq!(c.memory, expect_mem, "start {start}");
            let tamer = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("tamer");
            assert_eq!(tamer.suspended, expect_suspended, "start {start}");
            assert_eq!(c.players[0].hand.len(), expect_hand, "start {start}");
        }
    }

    // Q6251: a suspend-prevented Homeros STILL draws — the suspend and the draw are independent
    // ops, not a "by" cost and its reward, so nothing reports an unmet processing condition.
    #[test]
    fn a_prevented_suspend_still_draws() {
        for already_suspended in [true, false] {
            let reg = Registry::new(vec![&CARD, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding;
            g.turn_count = 3;
            g.memory = 4; // → 5 after the gain, so the rider fires
            g.next_iid = 20;
            let mut tamer = inst(1, &["BT24-102"]);
            if already_suspended {
                tamer = tamer.with_suspended(true);
            } else {
                // The other way a suspend is prevented: a §15-1-3 prohibiting effect.
                tamer.buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Suspend),
                    crate::DurationData::Permanent,
                ));
            }
            g.players[0].battle.push(tamer);
            g.players[0].deck = vec!["T-FILL".into(); 2];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 10 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(false));
            }
            let c = e.committed();
            assert_eq!(
                c.players[0].hand.len(),
                1,
                "the draw happened anyway (already_suspended = {already_suspended})"
            );
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
                "there is no processing condition here to be unmet \
                 (already_suspended = {already_suspended})"
            );
        }
    }

    // [All Turns]: your [TS] Digimon get +1000 DP.
    #[test]
    fn persistent_ts_dp_bonus() {
        let reg = Registry::new(vec![&CARD, &TSMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-102"]));
        g.players[0].battle.push(inst(2, &["T-TS"]));
        g.players[0].battle.push(inst(3, &["T-FILL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 2), 5000, "[TS]: 4000 + 1000");
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            3000,
            "non-[TS]: unchanged"
        );
    }

    // [End of Your Turn]: suspend Homeros → invoke the Olympos Digimon's [On Play] box (draws 1).
    #[test]
    fn end_of_turn_invokes_on_play_box() {
        let reg = Registry::new(vec![&CARD, &OLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-102"]));
        g.players[0].battle.push(inst(2, &["T-OLY"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert!(tamer.suspended, "Homeros suspended as the cost");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the invoked [On Play] box drew 1"
        );
    }

    // Q6029 + §15-7-4/-5: the invoked box's [Once Per Turn] cap holds — an at-cap-only target is
    // no candidate, yet the gate is still offered; answering yes really suspends the Tamer and the
    // invocation is simply skipped.
    #[test]
    fn end_of_turn_respects_target_opt_cap() {
        let reg = Registry::new(vec![&CARD, &OLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-102"]));
        g.players[0].battle.push(inst(2, &["T-OLY"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        // The Olympos box (effect 0) already fired this turn.
        g.set_top_use_count(2, 0, 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate was offered with the only target at cap");
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "the at-cap [Once Per Turn] box did NOT fire through the invocation (Q6029)"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert!(
            tamer.suspended,
            "the cost was really paid — the Tamer suspended"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    #[test]
    fn end_of_turn_can_invoke_inherited_digivolving_and_decline_after_payment() {
        static UNDER: CardDef = CardDef {
            number: "T-464-OLY-UNDER",
            card_type: CardType::Digimon,
            effects: &[Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 2,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OLY, &UNDER, &FILLER]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 3;
            g.next_iid = 30;
            g.players[0].battle = vec![
                inst(1, &[CARD.number]),
                inst(2, &[UNDER.number, OLY.number]),
            ];
            g.players[0].deck = vec![FILLER.number.into(); 4];
            g.players[1].deck = vec![FILLER.number.into(); 3];
            g.set_top_use_count(2, 0, 1);
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Pass);
            let mut saw_benefit = false;
            for _ in 0..20 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { min: 0, .. } => {
                        saw_benefit = true;
                        assert!(e.game().players[0].battle[0].suspended);
                        e.answer_choice(Answer::Iids(if accept { vec![2] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert!(saw_benefit);
            assert_eq!(r, StepResult::Idle);
            assert!(e.committed().players[0].battle[0].suspended);
            assert_eq!(
                e.committed().players[0].hand.len(),
                if accept { 2 } else { 0 }
            );
        }
    }

    // [Security]: the revealed Tamer plays to the defender's field for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].security = vec![SecCard::down(("BT24-102".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-102")),
            "the Tamer entered the defender's battle area for free"
        );
    }
}
