//! BT21-026 WarGreymon（ウォーグレイモン） — Digimon / Red / Lv.6 / DP 11000 / play 11 / Mega / Vaccine / [Dragonkin].
//! Digivolve: Red Lv.5: Cost 3.
//! [Effect]
//!   When this card would be played, reduce the play cost by 2 for each of your opponent's Digimon.
//!   ＜Rush＞ ＜Raid＞ ＜Blocker＞
//!   [All Turns] [Once Per Turn] When any of your opponent's Digimon are deleted, this Digimon may
//!     unsuspend.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_026::UNSUSPEND_GATE;

/// `When::WouldBePlayed`: reduce the play cost by 2 for each of the opponent's Digimon.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT21-026" {
        return Ok(Outcome::Nothing);
    }
    let opp_count = ctx.all_digimons(Filter::opponent_digimon()).len() as i32;
    if opp_count == 0 {
        return Ok(Outcome::Nothing); // no reduction → don't intercept the play
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(2 * opp_count)))
}

/// `[All Turns][OPT]` `When::OnAnyDeletion`: when an opponent Digimon is deleted, this Digimon MAY
/// unsuspend.
fn on_opp_deletion_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx
        .event
        .deletions()
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon))
    {
        return Ok(Outcome::Nothing);
    }

    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-026",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    properties: &[Property::Rush, Property::Raid, Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon are deleted, this Digimon may unsuspend.",
                "【お互いのターン】[ターンに1回]相手のデジモンが消滅したとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝消滅時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当对方的数码宝贝被消灭时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, reduce the play cost by 2 for each of your opponent's Digimon.",
                "このカードが登場するとき、相手のデジモン1体ごとに、支払う登場コスト-2。",
                "這張卡片登場時，對方每有1隻數碼寶貝，耗費登場消耗值-2。",
                "当此卡牌将要登场时，对方的场上每存在1只数码宝贝，需支付的登场费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opp_deletion_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // WouldBePlayed: 2 opponent Digimon → play cost 11 − 2×2 = 7.
    #[test]
    fn play_cost_reduced_by_2_per_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-026".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        // 10 − (11 − 4) = 3.
        assert_eq!(
            e.committed().memory,
            3,
            "play cost 11 reduced by 2×2 = 4 → paid 7"
        );
    }

    // No opponent Digimon → full cost 11 paid.
    #[test]
    fn no_reduction_without_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-026".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().memory,
            0,
            "no opponent Digimon → full cost 11 (11 − 11 = 0)"
        );
    }

    // [All Turns][OPT]: a suspended WarGreymon unsuspends when an opponent Digimon is deleted.
    #[test]
    fn unsuspends_on_opponent_digimon_deleted() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // p0's WarGreymon is suspended; p0 also fields a deleter; p1 has a Digimon to delete.
        g.players[0].battle.push(inst(1, &["BT21-026"], true));
        g.players[0].battle.push(inst(2, &["T-DEL"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let war = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ウォーグレイモン");
        assert!(
            !war.suspended,
            "WarGreymon unsuspended on the opponent Digimon's deletion"
        );
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_st1_11::CARD.dp, CardNumber::new(12000));
        assert_eq!(crate::cards::card_st1_03::CARD.dp, CardNumber::new(2000));
        // The real attacker suspends, then deletes its real opponent in battle; the source is a bystander.
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 3;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["BT21-026"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-11"], false));
            game.players[0]
                .battle
                .push(self_gate_instance(3, &["ST1-11"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST1-03"], true));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["ST1-03"], true));
            let mut engine = Engine::new(game, &registry);
            for (index, (attacker, target)) in [(2, 9), (3, 10)].into_iter().enumerate() {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker,
                        target: crate::AttackTargetData::Digimon(target),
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
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT21-026"));
                        assert!(decision.prompt.inherited_from.is_none());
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
                assert_eq!(engine.game().turn, 0, "both attacks are in the same turn");
                assert!(
                    !engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == target)
                );
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == attacker && instance.suspended)
                );
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("BT21-026"));
                if index == 0 {
                    assert!(
                        engine.game().players[0]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 3 && !instance.suspended)
                    );
                    assert!(
                        engine.game().players[1]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 10 && instance.suspended)
                    );
                }
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed attack before any idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }
}
