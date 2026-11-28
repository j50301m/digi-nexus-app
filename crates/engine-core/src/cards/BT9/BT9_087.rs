//! BT9-087 T.K. Takaishi & Izzy Izumi（高石タケル＆泉光子郎） — Yellow/Green Tamer, play cost 4.
//! Effect: [Start of Your Main Phase] If you have a level 5 or higher Digimon in play, gain 1 memory.
//!           If your opponent has a level 5 or higher Digimon in play, gain 1 memory.
//!         [Your Turn] When one of your Digimon digivolves into a yellow or green Digimon, you may
//!           suspend this Tamer to have 1 of your opponent's Digimon get -1000 DP until the end of
//!           your opponent's turn.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: Q1890, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_087::DP_PICK;
use crate::decision::prompt::catalog::bt9_087::SUSPEND_GATE;

fn start_of_main(ctx: &Ctx) -> RunResult {
    if !ctx
        .all_digimons(Filter::your_digimon().min_level(5))
        .is_empty()
    {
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
    Ok(
        if !ctx
            .all_digimons(Filter::opponent_digimon().min_level(5))
            .is_empty()
        {
            Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }])
        } else {
            Outcome::Nothing
        },
    )
}

const WHEN_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
            return false;
        };
        // "one of YOUR Digimon digivolves into a yellow or green Digimon": the digivolving instance must
        // be the controller's, and its new top's EFFECTIVE colours include yellow or green (NEW-5).
        if crate::find_instance(ctx.game, &dv).is_none_or(|(p, _)| p != ctx.controller) {
            return false;
        }
        let cols = ctx.game.effective_colors(ctx.registry, &dv);
        if !cols.contains(&Color::Yellow) && !cols.contains(&Color::Green) {
            return false;
        }
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / locked. §15-7-5: an
        // opponent with no Digimon just leaves the debuff half with nothing to do.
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
            let Event::Digivolved { iid: _dv, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: target,
                delta: -1000,
                duration: Duration::UntilNextTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-087",
    name: "高石タケル＆泉光子郎",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow, Color::Green],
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
                "[Start of Your Main Phase] If you have a level 5 or higher Digimon in play, gain 1 memory. If your opponent has a level 5 or higher Digimon in play, gain 1 memory.",
                "【自分のメインフェイズ開始時】Lv.5以上の自分のデジモンがいるとき、メモリー+1。Lv.5以上の相手のデジモンがいるとき、メモリー+1。",
                "【我方主要階段開始時】場上存在Lv.5以上的我方數碼寶貝時，記憶體+1。場上存在Lv.5以上的對方數碼寶貝時，記憶體+1。",
                "【我方的主要阶段开始时】当我方场上存在Lv.5或更高等级的数码宝贝时，内存值+1。当对方场上存在Lv.5或更高等级的数码宝贝时，内存值+1。",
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
                "[Your Turn] When one of your Digimon digivolves into a yellow or green Digimon, you may suspend this Tamer to have 1 of your opponent’s Digimon get -1000 DP until the end of your opponent’s turn.",
                "【自分のターン】自分のデジモンが黄か緑のデジモンに進化したとき、このテイマーをレストさせることで、次の相手のターン終了まで、相手のデジモン1体をDP-1000。",
                "【我方回合】我方數碼寶貝進化成黃色或綠色的數碼寶貝時，使此馴獸師休息，在下一個對方回合結束前，對方1隻數碼寶貝的DP值-1000。",
                "【我方的回合】当我方的数码宝贝进化成黄色或绿色数码宝贝时，可将此驯兽师转换为休息状态，直到下个对方的回合结束为止，对方1只数码宝贝的DP-1000。",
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
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_YOU_DIGIVOLVE_STAGES,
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

    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A Lv.4 base that digivolves into the yellow Lv.5.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A yellow Lv.5 with a digivolve line from a yellow Lv.4.
    static YELLOW5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A RED Lv.5 with a digivolve line from a yellow Lv.4 (does NOT open the window — not yellow/green).
    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Main Phase]: you have a level-5 Digimon AND opp has one → +2 (Q1890).
    #[test]
    fn start_of_main_gains_two_when_both_have_level5() {
        for (mine, theirs) in [(true, true), (true, false), (false, true), (false, false)] {
            let reg = Registry::new(vec![&CARD, &LV5]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding; // one AdvancePhase reaches Main
            g.turn_count = 3;
            g.memory = 0;
            g.next_iid = 50;
            g.players[0].battle.push(on_field(1, "BT9-087"));
            if mine {
                g.players[0].battle.push(on_field(2, "T-LV5"));
            }
            if theirs {
                g.players[1].battle.push(on_field(10, "T-LV5"));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            while r == StepResult::AwaitDecision {
                r = e.answer_choice(Answer::Bool(false));
            }
            assert_eq!(
                crate::memory_from(e.committed(), 0),
                i32::from(mine) + i32::from(theirs),
                "each independent level condition"
            );
            assert_eq!(r, StepResult::Idle);
        }
    }

    // [Your Turn]: digivolving into a yellow Digimon → suspend the Tamer, -1000 DP to an opp Digimon.
    #[test]
    fn digivolve_into_yellow_suspends_tamer_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &BASE, &YELLOW5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-087")); // Tamer
        g.players[0].battle.push(on_field(2, "T-BASE"));
        g.players[0].hand = vec!["T-Y5".into()];
        g.players[1].battle.push(on_field(10, "T-FOE")); // 5000 DP
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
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
        assert_eq!(crate::effective_dp(c, &reg, 10), 4000, "5000 − 1000 debuff");
    }

    // [Your Turn]: digivolving into a RED Digimon does NOT open the window.
    #[test]
    fn digivolve_into_red_does_not_offer() {
        let reg = Registry::new(vec![&CARD, &BASE, &RED5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-087"));
        g.players[0].battle.push(on_field(2, "T-BASE"));
        g.players[0].hand = vec!["T-R5".into()];
        g.players[1].battle.push(on_field(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(gates, 0, "a red digivolve target does not open the window");
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-FOE"));
        g.players[0].security = vec!["BT9-087".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-087")),
            "T.K. & Izzy was played from security for free"
        );
    }

    // §15-7-5 (ruling 99): with the suspend payable the gate is offered even when the opponent has no
    // Digimon to debuff. Opting in really suspends the Tamer, the debuff half finds nothing, and no
    // §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_suspend_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE, &YELLOW5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-087"));
        g.players[0].battle.push(on_field(2, "T-BASE"));
        g.players[0].hand = vec!["T-Y5".into()];
        // the opponent's board is empty
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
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
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
