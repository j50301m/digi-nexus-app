//! BT8-085 Yolei Inoue（井ノ上京） — tamer / red / Lv.— / DP — / play 3 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【自分のメインフェイズ開始時】赤の自分のデジモンがいるとき、メモリー+1。【自分のターン】2色以上の自分のデジモンがアタックしたとき、このテイマーをレストさせることで、DP3000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードをコストを支払わずに登場させる。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_085::DELETE_PICK;
use crate::decision::prompt::catalog::bt8_085::SUSPEND_GATE;

fn start_of_main(ctx: &Ctx) -> RunResult {
    // "If you have a red Digimon in play" — a battle-area field Digimon (effective colours, NEW-5);
    // this Tamer's own red colour does not count as "a Digimon".
    if ctx
        .all_digimons(Filter::your_digimon().color(Color::Red))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    ctx.game.effective_colors(ctx.registry, &attacker).len() >= 2
}

const WHEN_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / locked. §15-7-5: an
        // opponent with nothing at ≤3000 DP just leaves the delete half with nothing to do.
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
            let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT8-085",
    name: "井ノ上京",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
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
                "[Start of Your Main Phase] If you have a red Digimon in play, gain 1 memory.",
                "【自分のメインフェイズ開始時】赤の自分のデジモンがいるとき、メモリー+1。",
                "【我方主要階段開始時】場上存在我方紅色數碼寶貝時，記憶體+1。",
                "【我方的主要阶段开始时】当我方的场上存在红色数码宝贝时，内存值+1。",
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
                "[Your Turn] When one of your Digimon with 2 or more colors attacks, you may suspend this Tamer to delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【自分のターン】2色以上の自分のデジモンがアタックしたとき、このテイマーをレストさせることで、DP3000以下の相手のデジモン1体を消滅させる。",
                "【我方回合】我方2色以上的數碼寶貝攻擊時，使此馴獸師休息，消滅對方1隻DP值3000以下的數碼寶貝。",
                "【我方的回合】当我方颜色为2种或更多的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并消灭对方1只DP不高于3000的数码宝贝。",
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
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &WHEN_YOU_ATTACK_STAGES,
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

    // A 2-color attacker (red/blue) — its OWN colours are ≥2.
    static TWO_COLOR: CardDef = CardDef {
        number: "T-2C",
        name: "Twocolormon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A mono-color attacker (red only).
    static ONE_COLOR: CardDef = CardDef {
        number: "T-1C",
        name: "Onecolormon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WEAK_FOE: CardDef = CardDef {
        number: "T-WF",
        name: "Weakfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // ≤ 3000 (eligible)
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG_FOE: CardDef = CardDef {
        number: "T-BF",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000), // > 3000 (NOT eligible)
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Main Phase]: a red Digimon in play → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory_with_red_digimon() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        // Phase order Unsuspend→Draw→Breeding→Main; from Breeding, one AdvancePhase reaches Main and
        // fires [Start of Your Main Phase].
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT8-085"));
        g.players[0].battle.push(on_field(2, "T-RED")); // a red Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            crate::memory_from(e.committed(), 0) >= 1,
            "gained 1 memory at start of main"
        );
    }

    // [Start of Your Main Phase]: with NO red Digimon (only the red Tamer) → no gain.
    #[test]
    fn start_of_main_no_gain_without_red_digimon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase → Main, firing [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT8-085")); // the red Tamer itself doesn't count
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            0,
            "no red Digimon → no gain"
        );
    }

    // [Your Turn]: a 2-color attacker → suspend the Tamer, delete a ≤3000 opponent Digimon.
    #[test]
    fn two_color_attack_suspends_tamer_and_deletes() {
        let reg = Registry::new(vec![&CARD, &TWO_COLOR, &WEAK_FOE, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT8-085")); // Tamer (unsuspended)
        let mut atk = on_field(2, "T-2C");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(on_field(10, "T-WF")); // 3000 ≤ 3000 (eligible)
        g.players[1].battle.push(on_field(11, "T-BF")); // 4000 > 3000 (not eligible)
        g.players[1].security = vec!["T-WF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤3000 foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤3000 foe was deleted"
        );
    }

    // [Your Turn]: a mono-color attacker does NOT open the suspend window (its own colours are <2).
    #[test]
    fn one_color_attack_does_not_offer() {
        let reg = Registry::new(vec![&CARD, &ONE_COLOR, &WEAK_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT8-085"));
        let mut atk = on_field(2, "T-1C");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(on_field(10, "T-WF"));
        g.players[1].security = vec!["T-WF".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "a mono-color attacker never opens the suspend window"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer not suspended"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-RED"));
        g.players[0].security = vec!["BT8-085".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT8-085")),
            "Yolei was played from security for free"
        );
    }

    // §15-7-5 (ruling 99): with the suspend payable the gate is offered even when every opponent
    // Digimon is above 3000 DP. Opting in really suspends the Tamer, the delete half finds nothing,
    // and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_suspend_gate_is_offered_with_only_big_foes() {
        let reg = Registry::new(vec![&CARD, &TWO_COLOR, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT8-085"));
        let mut atk = on_field(2, "T-2C");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(on_field(11, "T-BF")); // 4000 DP — never a target
        g.players[1].security = vec!["T-BF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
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
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 4000-DP foe is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
