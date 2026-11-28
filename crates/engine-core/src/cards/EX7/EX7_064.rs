//! EX7-064 Shoto Kazama（風真照人） — Green Tamer, play cost 3, [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [End of Your Turn] By suspending this Tamer, 1 of your Digimon gains ＜Piercing＞ and ＜Blocker＞
//!     until the end of your opponent's turn. If it has the [Vortex Warriors] trait, it unsuspends.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//! Q&A:
//!   Q3868/Q3869 — the `[End of Your Turn]` box triggers SIMULTANEOUSLY with other `[End of Your Turn]`
//!     effects, so the controller freely orders the activations (e.g. unsuspend a [Vortex Warriors]
//!     Digimon here, then activate its ＜Vortex＞ end-of-turn attack). Handled by the pending-trigger
//!     model — no per-card ordering code.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_064::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex7_064::TARGET_PICK;

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if !controls_field_digimon(ctx.game, ctx.registry, opp, |d| d.is_digimon()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[End of Your Turn]`: by suspending this Tamer, 1 of your Digimon gains ＜Piercing＞ + ＜Blocker＞
/// until the opponent's turn end; a [Vortex Warriors] target also unsuspends.
const END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // §15-7 "by suspending this Tamer" — fail-closed if already suspended / can't suspend.
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: the offer stands whenever the suspend cost is payable — the recipient pool is read
        // after it (in the continuation).

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let dur = until_their_turn_end(ctx);

            // §15-8-3-7: the recipient pool is read on the board the cost left behind.
            let targets = ctx.all_digimons(Filter::your_digimon());
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &TARGET_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let grants = vec![
                Op::GrantKeyword {
                    targets: vec![target.clone()],
                    keyword: Kw::Piercing,
                    duration: dur.clone(),
                },
                Op::GrantKeyword {
                    targets: vec![target.clone()],
                    keyword: Kw::Blocker,
                    duration: dur,
                },
            ];
            Ok(Outcome::then_sequence(grants, move |ctx, _| {
                // The trait is read after the complete grant step, regardless of either grant's result.
                Ok(
                    if top_card_def(ctx.game, ctx.registry, target.clone()).is_some_and(|d| {
                        crate::card_query::catalog::ex7_064::TRAIT_EXACT_1.matches(&d)
                    }) {
                        Outcome::Sequence(vec![Op::Unsuspend { iid: target }])
                    } else {
                        Outcome::Nothing
                    },
                )
            }))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX7-064",
    name: "風真照人",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By suspending this Tamer, 1 of your Digimon gains ＜Piercing＞ and ＜Blocker＞ until the end of your opponent's turn. If it has the [Vortex Warriors] trait, it unsuspends.",
                "【自分のターン終了時】このテイマーをレストさせることで、相手のターン終了まで、自分のデジモン1体は≪貫通≫と≪ブロッカー≫を得る。そのデジモンが特徴に「ヴォルテクスウォリアー」を持つなら、そのデジモンをアクティブにする。",
                "【我方回合結束時】使此馴獸師休息，在對方回合結束前，我方1隻數碼寶貝獲得《貫通》和《格擋》。若該數碼寶貝擁有「渦旋戰士」特徵，將該數碼寶貝置為活動狀態。",
                "【我方的回合结束时】可将此驯兽师转换为休息状态，直到对方的回合结束为止，我方的1只数码宝贝获得《贯通》和《阻挡者》效果。若该数码宝贝拥有“旋风战士”特征，则将该数码宝贝转换为活跃状态。",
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static VORTEX: CardDef = CardDef {
        number: "T-VW",
        name: "Vortexmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::VORTEX_WARRIORS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Box coverage: effect[0] `[Start of Your Main Phase]` — advancing Breeding → Main on
    // your own turn gains 1 memory while the opponent has a Digimon, and nothing when they don't.
    #[test]
    fn start_of_main_gains_memory_only_with_an_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let base = |opp_digimon: bool| {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding; // AdvancePhase → Main fires the box
            g.turn_count = 4;
            g.memory = 2;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["EX7-064"], false));
            if opp_digimon {
                g.players[1].battle.push(inst(10, &["T-PLAIN"], false));
            }
            g
        };
        let mut e = Engine::new(base(true), &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(
            e.committed().memory,
            3,
            "the opponent has a Digimon → gain 1 memory"
        );

        let mut e2 = Engine::new(base(false), &reg);
        act_scripted(&mut e2, Action::AdvancePhase, &[]);
        assert_eq!(
            e2.committed().memory,
            2,
            "no opponent Digimon → no memory gain"
        );
    }

    // [End of Your Turn]: a NON-Vortex target gains ＜Piercing＞ + ＜Blocker＞ but does NOT unsuspend.
    #[test]
    fn end_of_turn_grants_piercing_blocker_no_unsuspend_for_plain() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0; // your turn — [End of Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-064"], false)); // Shoto
        g.players[0].battle.push(inst(2, &["T-PLAIN"], true)); // a SUSPENDED plain Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // advance out of Main → EndOfTurn fires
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
            crate::has_keyword(c, &reg, 2, Property::Piercing),
            "gained ＜Piercing＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "gained ＜Blocker＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "a non-[Vortex Warriors] target does NOT unsuspend"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    // §15-7-5: no Digimon to receive the grant does not hide the gate — the suspend cost is payable,
    // so the offer stands, and accepting it really suspends the Tamer for nothing.
    #[test]
    fn the_gate_is_offered_with_no_digimon_to_grant() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-064"], false)); // the Tamer alone — no Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate is offered with no grant recipient");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid (the Tamer suspended)"
        );
    }

    // [End of Your Turn]: a [Vortex Warriors] target ALSO unsuspends (revert-proof: drop the trait
    // check and the unsuspend of a non-Vortex target would leak — here it fires only for the trait).
    #[test]
    fn end_of_turn_unsuspends_vortex_warriors_target() {
        let reg = Registry::new(vec![&CARD, &VORTEX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-064"], false)); // Shoto
        g.players[0].battle.push(inst(2, &["T-VW"], true)); // a SUSPENDED [Vortex Warriors] Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        let mut saw_paid_recipient = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    saw_paid_recipient = true;
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .is_some_and(|i| i.suspended),
                        "the suspend cost is paid before the mandatory recipient picker"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_paid_recipient,
            "a real Engine run reached the recipient picker"
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Piercing),
            "gained ＜Piercing＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "gained ＜Blocker＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the [Vortex Warriors] target unsuspended"
        );
    }

    // §15-7 fail-closed: an already-suspended Tamer can't pay "by suspending this Tamer" — no question.
    #[test]
    fn suspended_tamer_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-064"], true)); // ALREADY suspended
        g.players[0].battle.push(inst(2, &["T-PLAIN"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("a suspended Tamer cannot pay the cost — no gate")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 2, Property::Piercing),
            "no grant when the cost can't be paid"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["EX7-064".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["EX7-064".to_string()]),
            "Shoto entered the field as a Tamer from security"
        );
    }
}
