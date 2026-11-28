//! BT9-085 Matt Ishida & Sora Takenouchi（石田ヤマト＆武之内空） — Blue/Red Tamer, play cost 4.
//! Effect: [Start of Your Main Phase] If you have 8 or more cards in hand, gain 1 memory. If your
//!           opponent has 8 or more cards in hand, gain 1 memory.
//!         [Your Turn] When one of your blue or red Digimon becomes unsuspended, you may suspend this
//!           Tamer to return 1 of your opponent's level 3 Digimon to its owner's hand.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: Q1888, Q1889, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_085::RETURN_PICK;
use crate::decision::prompt::catalog::bt9_085::SUSPEND_GATE;

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.hand_len(ctx.controller) >= 8 {
        return Ok(Outcome::then_sequence(
            vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }],
            |ctx, _| opponent_condition_gain(ctx),
        ));
    }
    opponent_condition_gain(ctx)
}

fn opponent_condition_gain(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.hand_len(1 - ctx.controller) >= 8 {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

const WHEN_UNSUSPENDED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Unsuspended { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| {
            m.owner == ctx.controller
                && m.facts.is_digimon
                && (m.facts.colors.contains(&Color::Blue) || m.facts.colors.contains(&Color::Red))
        }) {
            return false;
        }
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / locked. §15-7-5: an
        // opponent with no level-3 Digimon just leaves the bounce half with nothing to do.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let lvl3 = Filter::opponent_digimon().min_level(3).max_level(3);

            let Some(target) = ctx.pick_digimon_prompt(lvl3, false, &RETURN_PICK)? else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-085",
    name: "石田ヤマト＆武之内空",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Red],
    play_cost: CardNumber::new(4),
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
                "[Security] Play this card without paying its memory cost.",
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
                "[Start of Your Main Phase] If you have 8 or more cards in hand, gain 1 memory. If your opponent has 8 or more cards in hand, gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札が8枚以上のとき、メモリー+1。相手の手札が8枚以上のとき、メモリー+1。",
                "【我方主要階段開始時】我方手牌8張以上時，記憶體+1。對方手牌8張以上時，記憶體+1。",
                "【我方的主要阶段开始时】当我方持有8张或更多的手牌时，内存值+1。当对方持有8张或更多的手牌时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your blue or red Digimon becomes unsuspended, you may suspend this Tamer to return 1 of your opponent’s level 3 Digimon to its owner’s hand.",
                "【自分のターン】青か赤の自分のデジモンがアクティブになったとき、このテイマーをレストさせることで、Lv.3の相手のデジモン1体を手札に戻す。",
                "【我方回合】我方藍色或紅色的數碼寶貝為活動狀態時，使此馴獸師休息，將對方1隻Lv.3的數碼寶貝放回手牌。",
                "【我方的回合】当我方的蓝色或红色数码宝贝转换为活跃状态时，可将此驯兽师转换为休息状态，并将对方的1只Lv.3数码宝贝放回到其手牌中。",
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
            When::WhenUnsuspended,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_UNSUSPENDED_STAGES,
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

    // A blue Lv.4 base that can become suspended then unsuspend.
    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A level-3 opponent Digimon (the bounce target).
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Main Phase]: both sides have ≥8 hand → +2 memory (Q1888).
    #[test]
    fn start_of_main_gains_two_when_both_full_hand() {
        for (mine, theirs) in [(true, true), (true, false), (false, true), (false, false)] {
            let reg = Registry::new(vec![&CARD, &BLUE]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding; // one AdvancePhase from Breeding reaches Main
            g.turn_count = 3;
            g.memory = 0;
            g.next_iid = 50;
            g.players[0].battle.push(on_field(1, "BT9-085"));
            g.players[0].hand = vec!["T-BLU".into(); if mine { 8 } else { 7 }];
            g.players[1].hand = vec!["T-BLU".into(); if theirs { 9 } else { 7 }];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            while r == StepResult::AwaitDecision {
                r = e.answer_choice(Answer::Bool(false));
            }
            assert_eq!(
                crate::memory_from(e.committed(), 0),
                i32::from(mine) + i32::from(theirs)
            );
            assert_eq!(r, StepResult::Idle);
        }
    }

    // [Your Turn]: an Op::Unsuspend on a blue Digimon → suspend the Tamer, bounce a level-3 opp Digimon.
    #[test]
    fn blue_unsuspend_suspends_tamer_and_bounces_level3() {
        // Use a fellow card that unsuspends the blue Digimon via effect; simplest is to drive
        // unsuspend directly through the engine's Op via a helper card. Here we simulate the V4
        // broadcast by unsuspending a suspended blue Digimon with a minimal effect card.
        static UNSUSPENDER: CardDef = CardDef {
            number: "T-UNS",
            name: "Unsmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        // Unsuspend the suspended blue Digimon (iid 2).
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Unsuspend {
                                iid: ctx.game.test_reference(2),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE, &LV3, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-085")); // Tamer
        let mut blue = on_field(2, "T-BLU");
        blue.suspended = true;
        g.players[0].battle.push(blue);
        g.players[1].battle.push(on_field(10, "T-LV3")); // level-3 bounce target
        g.players[0].hand = vec!["T-UNS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "level-3 opponent Digimon bounced off the field"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LV3".to_string()),
            "returned to owner's hand"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &GREEN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-GRN"));
        g.players[0].security = vec!["BT9-085".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-085")),
            "Matt & Sora was played from security for free"
        );
    }

    // §15-7-5 (ruling 99): with the suspend payable the gate is offered even when the opponent has no
    // level-3 Digimon to bounce. Opting in really suspends the Tamer, the bounce half finds nothing,
    // and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_suspend_gate_is_offered_with_no_level_three_opponent() {
        static UNSUSPENDER2: CardDef = CardDef {
            number: "T-UNS2",
            name: "Uns2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Unsuspend {
                                iid: ctx.game.test_reference(2),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE, &GREEN, &UNSUSPENDER2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-085"));
        let mut blue = on_field(2, "T-BLU");
        blue.suspended = true;
        g.players[0].battle.push(blue);
        g.players[1].battle.push(on_field(10, "T-GRN")); // a level-4 opponent — never a target
        g.players[0].hand = vec!["T-UNS2".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&SUSPEND_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid — the Tamer suspended"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the level-4 opponent is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
