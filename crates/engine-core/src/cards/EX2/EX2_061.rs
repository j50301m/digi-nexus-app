//! EX2-061 Henry Wong（李健良） — Green Tamer, play cost 4.
//! [Effect]
//!   [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!   [Your Turn] When you attack with a Digimon with [Gargomon] or [Rapidmon] in its name, you may
//!     suspend this Tamer to suspend 1 of your opponent's Digimon.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: §15-7, §15-7-5.

use crate::card_query::catalog::ex2_061 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_061::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex2_061::SUSPEND_TARGET;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    top_card_def(ctx.game, ctx.registry, attacker).is_some_and(|d| {
        d.is_digimon()
            && (d.matches_name(&query::NAME_CONTAINS_GARGOMON)
                || d.matches_name(&query::NAME_CONTAINS_RAPIDMON))
    })
}

const WHEN_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / locked.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: whether an unsuspended opponent Digimon exists is read after the cost is paid.

        // §1-3-3: only an UNsuspended opponent Digimon can be suspended.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().suspended(false),
                false,
                &SUSPEND_TARGET,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX2-061",
    name: "李健良",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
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
                "[Your Turn] When you attack with a Digimon with [Gargomon] or [Rapidmon] in its name, you may suspend this Tamer to suspend 1 of your opponent's Digimon.",
                "【自分のターン】名称に「ガルゴモン」か「ラピッドモン」を含む自分のデジモンがアタックしたとき、このテイマーをレストさせることで、相手のデジモン1体をレストさせる。",
                "【我方回合】我方名稱包含「加魯哥獸」或「拉比獸」的數碼寶貝攻擊時，使此馴獸師休息，並使對方1隻數碼寶貝休息。",
                "【我方的回合】当我方名称中包含“加鲁哥兽”或“拉比兽”的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并将对方1只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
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

    // A Digimon named "Gargomon" (name match).
    static GARGOMON: CardDef = CardDef {
        number: "T-GARG",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Digimon NOT named [Gargomon]/[Rapidmon] (no match).
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.players[0].battle.push(on_field(1, "EX2-061"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
    }

    // [Your Turn]: attacking with a [Gargomon] → suspend Henry, suspend 1 opponent Digimon.
    #[test]
    fn gargomon_attack_suspends_self_and_opponent() {
        let reg = Registry::new(vec![&CARD, &GARGOMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "EX2-061")); // Tamer
        let mut atk = on_field(2, "T-GARG"); // Gargomon attacker
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(on_field(10, "T-FOE")); // suspend target (unsuspended)
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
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
            "Henry suspended (cost)"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent Digimon suspended"
        );
    }

    // §15-7-5 (裁決 99): the Digimon to suspend is the BENEFIT, so an empty opponent board does not
    // close the gate — the Tamer suspend is still offered and still paid.
    #[test]
    fn the_gate_is_offered_with_no_unsuspended_opponent() {
        let reg = Registry::new(vec![&CARD, &GARGOMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "EX2-061"));
        let mut atk = on_field(2, "T-GARG");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // p1's battle area is deliberately empty — nothing to suspend.
        g.players[1].security = vec!["T-FOE".into()];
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the suspend cost was offered as a labeled gate");
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Henry suspended — the cost really was paid"
        );
    }

    // effect[2] [Security]: the checked Henry Wong is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; memory 0 keeps it from ending (§6-1-4)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, "T-FOE")); // the attacker
        g.players[0].security = vec!["EX2-061".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX2-061")),
            "the checked Tamer was played to the field"
        );
        assert_eq!(c.memory, 0, "…without paying its memory cost");
        assert!(c.players[0].security.is_empty(), "the security card left");
    }

    // [Your Turn]: an attacker without [Gargomon]/[Rapidmon] in its name does NOT open the window.
    #[test]
    fn other_attacker_does_not_open_window() {
        let reg = Registry::new(vec![&CARD, &OTHER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "EX2-061"));
        let mut atk = on_field(2, "T-OTH");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(on_field(10, "T-FOE"));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            gates, 0,
            "a non-[Gargomon]/[Rapidmon] attacker opens no suspend window"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Henry not suspended"
        );
    }
}
