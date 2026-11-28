//! EX12-019 Nezhamon（ナタモン） — Digimon / Red·Black / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Cyborg]/[Saneiketsu]/[Tentei Hachibushu]/[Shambala]/[SW].
//! Digivolve (standard): Red·Black Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Shambala] trait: Cost 3
//! [Effect]
//!   ＜Rush＞ ＜Collision＞ ＜Piercing＞ ＜Blocker＞ ＜Engage＞ (At the end of your turn, this
//!     Digimon may attack.)
//!   [All Turns] [Once Per Turn] When attack targets change, until your opponent's turn ends,
//!     their Digimon effects don't affect this Digimon and it gets +4000 DP.
//!   [All Turns] [Once Per Turn] When security stacks are removed from, this Digimon may
//!     unsuspend.
//! [Inherited] (none) / [Security] (none)
//!
//! References: Q6750.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_019::UNSUSPEND_GATE;

/// box1 `[All Turns][OPT]`: attack targets changed → self-immunity + +4000 DP until their turn ends.
fn on_target_switched(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantImmunity {
            targets: vec![me.clone()],
            immunity: Immunity::OpponentDigimonEffects,
            duration: dur.clone(),
        },
        Op::ModifyDp {
            iid: me,
            delta: 4000,
            duration: dur,
        },
    ]))
}

/// box2 `[All Turns][OPT]`: a security stack was removed from → this Digimon MAY unsuspend.
fn on_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-019",
    name: "ナタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::SANEIKETSU,
        crate::TypeTrait::TENTEI_HACHIBUSHU,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::Rush,
        Property::Collision,
        Property::Piercing,
        Property::Blocker,
        Property::Engage,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When attack targets change, until your opponent's turn ends, their Digimon effects don't affect this Digimon and it gets +4000 DP.",
                "【お互いのターン】[ターン1回]アタックの対象が変更されたとき、相手のターン終了まで、このデジモンは相手のデジモンの効果を受けず、DP+4000。",
                "【雙方回合】［每回合1次］攻擊對象變更時，在對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響、DP值+4000。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，直到对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响，且DP+4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When security stacks are removed from, this Digimon may unsuspend.",
                "【お互いのターン】[ターン1回]セキュリティが減ったとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］安全區卡片減少時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当安防卡牌减少时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_target_switched(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    static SMALL: CardDef = CardDef {
        number: "T-SMALL19",
        name: "T-SMALL19",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] switches the in-flight attack target — no attack in flight in the
    // unit tests, so instead we emit the broadcast via a real ＜Raid＞-free switch op inside an
    // attack; simpler: a p0 Tamer [Main] trashes p1's top security (a removal → box2).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-SECTRASH19",
        name: "T-SECTRASH19",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop { player: 1, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BOUNCER: CardDef = CardDef {
        number: "T-BOUNCE19",
        name: "T-BOUNCE19",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToDeckBottom {
                            iid: ctx.game.test_reference(1),
                            top: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn security_removed_from_either_stack_offers_unsuspend() {
        let reg = Registry::new(vec![&CARD, &SMALL, &SEC_TRASHER]);
        let mut g = game();
        let mut me = inst(1, &["EX12-019"]);
        me.suspended = true;
        g.players[0].battle.push(me);
        g.players[0].battle.push(inst(2, &["T-SECTRASH19"]));
        g.players[1].security = vec![SecCard::down("T-SMALL19".into())];
        let mut e = Engine::new(g, &reg);
        // Trashing the OPPONENT's security is a removal → box2 gate → yes → unsuspend.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision,
            "the unsuspend gate pauses"
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(!me.suspended, "box2 unsuspended this Digimon");
        assert!(
            c.players[1].security.is_empty(),
            "the security card was removed"
        );
    }

    #[test]
    fn target_switch_grants_immunity_and_dp() {
        // Drive a REAL attack whose target is switched by the defender's retarget reactor —
        // the engine emits `Event::TargetSwitched`, and Nezhamon (a bystander on the ATTACKING
        // side) reacts with self-immunity + DP.
        static RETARGETER: CardDef = CardDef {
            number: "T-RETGT19",
            name: "T-RETGT19",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::WhenOpponentAttacks,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(me) = ctx.self_iid.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::SwitchAttackTarget {
                                target: crate::AttackTargetData::Digimon(me),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SMALL, &RETARGETER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-019"])); // the bystander reactor (12000 DP)
        g.players[0].battle.push(inst(2, &["T-SMALL19"])); // the attacker (2000 DP — loses)
        let mut declared = inst(10, &["T-SMALL19"]);
        declared.suspended = true;
        g.players[1].battle.push(declared);
        g.players[1].battle.push(inst(11, &["T-RETGT19"])); // switches the target to itself
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // The switch happened (the attacker battled the 9000-DP retargeter and lost) …
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the 2000-DP attacker lost the switched battle"
        );
        // … and Nezhamon's box1 fired off the TargetSwitched broadcast: +4000 DP + immunity.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            16000,
            "+4000 DP until their turn ends"
        );
    }

    #[test]
    fn opponent_digimon_effect_immunity_reports_the_blocked_return() {
        let reg = Registry::new(vec![&CARD, &BOUNCER]);
        let mut g = game();
        g.turn = 1;
        let mut nezha = inst(1, &["EX12-019"]);
        nezha.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentDigimonEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g.players[0].battle.push(nezha);
        g.players[1].battle.push(inst(2, &["T-BOUNCE19"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the opponent Digimon effect does not return Nezhamon"
        );
        assert!(
            e.events().iter().any(|event| matches!(
                event,
                ClientEvent::EffectUnaffected { card, source }
                    if card.iid == Some(1) && source.card.as_deref() == Some("T-BOUNCE19")
            )),
            "the client receives the immunity result instead of a silent no-op"
        );
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(CARD.level, CardNumber::new(6));
        // Two real opponent attacks remove security. The carrier never attacks or pays a cost.
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 1;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = -3;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["EX12-019"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST2-03"], false));
            game.players[0].security = vec![SecCard::down("ST1-11".into()); 2];
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST1-03"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["ST1-03"], false));
            let mut engine = Engine::new(game, &registry);
            for (index, attacker) in [9, 10].into_iter().enumerate() {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real attack pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("EX12-019"));
                        assert_eq!(decision.prompt.inherited_from.as_deref(), None);
                        assert!(matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::YesNo | DecisionKind::Confirm
                        ));
                        Answer::Bool(index != 0 || accept_first)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            DecisionKind::ChooseMode {
                                decline: Some(decline),
                                ..
                            } => Answer::Number(*decline as i32),
                            DecisionKind::ChooseDigimon { min: 0, .. } => Answer::Iids(vec![]),
                            other => panic!("unexpected formal attack choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    gates,
                    if index == 0 || !accept_first { 1 } else { 0 },
                    "declining preserves the OPT; accepting spends it even when already active"
                );
                assert_eq!(engine.game().players[0].security.len(), 1 - index);
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("EX12-019"));
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 2 && !instance.suspended)
                );
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed attack before any idle restore");
                assert_eq!(step.actor, 1);
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }
}
