//! BT17-013 WarGrowlmon（メガログラウモン） — digimon / red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Cyborg].
//! Digivolve: colors red; cost 3; level 4.
//! Effect: 【進化時】DP6000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、ターン終了まで、このデジモンは≪Sアタック+1≫を得る。
//! Inherited: 【お互いのターン】[ターンに1回]効果で相手のデジモンが消滅したとき、名称に「デュークモン」を含むこのデジモンをアクティブにできる。
//! Security: (none)

use crate::card_query::catalog::bt17_013 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_013::DELETE_PICK;
use crate::decision::prompt::catalog::bt17_013::UNSUSPEND_GATE;

fn when_digivolving_delete_or_grant(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?;
    // "If this effect didn't delete, this Digimon gains ＜Security A. +1＞ for the turn." — read
    // from the applied report (Q2740).
    delete_or_else(ctx, target, move |_ctx| {
        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        }]))
    })
}

fn inherited_unsuspend_gallantmon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.deletions().iter().any(|m| {
        m.owner != ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && m.cause.is_effect()
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    // "this Digimon with [Gallantmon] in its name" — the carrier's current top name (alias-aware).
    if !common::top_card_def(ctx.game, ctx.registry, &me)
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_GALLANTMON))
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-013",
    name: "メガログラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete 1 of your opponent's Digimon with 6000 DP or less. If this effect didn't delete, this Digimon gains ＜Security A. +1＞ for the turn.",
                "【進化時】DP6000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、ターン終了まで、このデジモンは≪Sアタック+1≫を得る。",
                "【進化時】消滅對方1隻DP值6000以下的數碼寶貝。若以此效果沒有消滅數碼寶貝，在回合結束前，此數碼寶貝獲得《S攻擊+1》。",
                "【进化时】消灭对方1只DP不高于6000的数码宝贝。若通过此效果没有消灭，则直到回合结束为止，此数码宝贝获得《安防攻击+1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an effect deletes an opponent's Digimon, you may unsuspend this Digimon with [Gallantmon] in its name.",
                "【お互いのターン】[ターンに1回]効果で相手のデジモンが消滅したとき、名称に「デュークモン」を含むこのデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝因效果消滅時，名稱包含「紅蓮騎士獸」的此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当对方的数码宝贝因效果被消灭时，可以将名称中包含“公爵兽”的此数码宝贝转换为活跃状态。",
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
                run: |ctx| when_digivolving_delete_or_grant(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_unsuspend_gallantmon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "グラウモン4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE6K: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000), // ≤6000 (deletable)
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE8K: CardDef = CardDef {
        number: "T-F8",
        name: "Foe8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(8000), // >6000 (not deletable)
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A [Gallantmon] top (for the inherited unsuspend gate).
    static GALLANTMON: CardDef = CardDef {
        number: "T-GAL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A `[Main]` driver that effect-deletes the opponent's iid 10 (an effect-cause opponent deletion).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: delete the ≤6000 opponent; the 8000 is not a candidate.
    #[test]
    fn digivolving_deletes_le_6000() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &FOE6K, &FOE8K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["T-SRC"], false));
        g.players[0].hand = vec!["BT17-013".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(on_field(10, &["T-F6"], false));
        g.players[1].battle.push(on_field(11, &["T-F8"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤6000 foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤6000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 8000 foe survives"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "deleted → no ＜SecA+1＞"
        );
    }

    // [When Digivolving]: no ≤6000 target → "didn't delete" → this Digimon gains ＜Security A. +1＞.
    #[test]
    fn no_target_grants_security_attack() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &FOE8K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["T-SRC"], false));
        g.players[0].hand = vec!["BT17-013".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(on_field(11, &["T-F8"], false)); // only an 8000 foe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::SecurityAttack(1)),
            "no ≤6000 target → gained ＜Security A. +1＞"
        );
    }

    // (Q2740): the only ≤6000 target can't be deleted by effects — the pick is still
    // mandatory (Q2739), the deletion is prevented, and "this effect didn't delete" is read from
    // the applied report ⇒ ＜Security A. +1＞.
    #[test]
    fn fallback_grants_security_attack_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOURCE, &IMMUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["T-SRC"], false));
        g.players[0].hand = vec!["BT17-013".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(on_field(10, &["T-IMM"], false)); // 6000 ⇒ eligible, but immune
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune ≤6000 foe is still offered");
                    saw_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_pick,
            "the delete pick is mandatory even though the target is immune"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "Q2740: the target was chosen but not deleted ⇒ ＜Security A. +1＞"
        );
    }

    // Inherited: an EFFECT deletes an opponent's Digimon → may unsuspend this suspended [Gallantmon].
    #[test]
    fn inherited_unsuspends_gallantmon_on_opponent_effect_deletion() {
        let reg = Registry::new(vec![&CARD, &GALLANTMON, &DELETER, &FOE6K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // iid 1: a SUSPENDED Gallantmon carrying WarGrowlmon (the inherited box is live).
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-013", "T-GAL"], true));
        g.players[0].battle.push(on_field(2, &["T-DEL"], false)); // the deleter (effect cause)
        g.players[1].battle.push(on_field(10, &["T-F6"], false)); // the opponent's Digimon to delete
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // unsuspend
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's Digimon was deleted by effect"
        );
        let gal = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Gallantmon on field");
        assert!(!gal.suspended, "the [Gallantmon] carrier was unsuspended");
    }

    // Inherited: a NON-[Gallantmon] carrier never offers the unsuspend.
    #[test]
    fn inherited_no_unsuspend_when_not_gallantmon() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &DELETER, &FOE6K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // iid 1: a SUSPENDED non-Gallantmon top (Growlmon4) carrying WarGrowlmon.
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-013", "T-SRC"], true));
        g.players[0].battle.push(on_field(2, &["T-DEL"], false));
        g.players[1].battle.push(on_field(10, &["T-F6"], false));
        let mut e = Engine::new(g, &reg);
        let mut yesno = 0;
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("actual control pause")
                .kind
                .selection_kind()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yesno += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected non-Gallantmon control choice: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            yesno, 0,
            "a non-[Gallantmon] carrier never offers the unsuspend"
        );
        let inst = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert!(inst.suspended, "the carrier stays suspended");
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(CARD.level, CardNumber::new(5));
        assert_eq!(crate::cards::card_bt2_020::CARD.level, CardNumber::new(6));
        assert_eq!(crate::cards::card_bt2_020::CARD.name, "デュークモン");
        assert!(
            crate::cards::card_bt2_020::CARD
                .colors
                .contains(&Color::Red)
        );
        assert_eq!(
            crate::cards::card_bt8_096::CARD.play_cost,
            CardNumber::new(3)
        );
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 10;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["BT17-013", "BT2-020"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-03"], false));
            game.players[0].hand = vec!["BT8-096".into(); 2];
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST1-03"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["ST1-03"], false));
            let mut engine = Engine::new(game, &registry);
            for index in 0..2 {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::UseOption {
                        player: 0,
                        hand_idx: 0,
                    }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real card pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT2-020"));
                        assert_eq!(decision.prompt.inherited_from.as_deref(), Some("BT17-013"));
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
                            DecisionKind::ChooseDigimon { options, .. } => {
                                let target = if index == 0 { 9 } else { 10 };
                                assert!(options.contains(&target));
                                Answer::Iids(vec![target])
                            }
                            other => panic!("unexpected formal card choice: {other:?}"),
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
                assert_eq!(engine.game().turn, 0);
                assert!(
                    !engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == if index == 0 { 9 } else { 10 })
                );
                if index == 0 {
                    assert!(
                        engine.game().players[1]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 10 && !instance.suspended)
                    );
                }
                assert_eq!(engine.game().memory, 10 - 3 * (index + 1));
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("BT2-020"));
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 2 && !instance.suspended)
                );
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed action before idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }

    #[test]
    fn self_gate_formal_name_and_effect_cause_remain_required() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        for (top, effect_cause) in [("ST1-11", true), ("BT2-020", false)] {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 10;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["BT17-013", top], true));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-11"], false));
            game.players[0].hand = vec!["BT8-096".into()];
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST1-03"], true));
            let mut engine = Engine::new(game, &registry);
            let action = if effect_cause {
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                }
            } else {
                Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Digimon(9),
                }
            };
            let mut result = self_gate_input(&mut engine, &registry, Ok(action));
            for _ in 0..20 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let decision = engine.decision().expect("formal control pause").clone();
                assert_ne!(
                    decision.prompt.label.as_ref(),
                    Some(UNSUSPEND_GATE.text()),
                    "both the current Gallantmon name and effect deletion are printed requirements"
                );
                let answer = match decision.kind.selection_kind() {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        assert_eq!(options, &[9]);
                        Answer::Iids(vec![9])
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    other => panic!("unexpected formal control choice: {other:?}"),
                };
                result = self_gate_answer(&mut engine, &registry, answer);
            }
            assert_eq!(result, StepResult::Idle);
            assert!(
                !engine.game().players[1]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 9)
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 1 && instance.suspended)
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 2 && instance.suspended == !effect_cause)
            );
        }
    }
}
