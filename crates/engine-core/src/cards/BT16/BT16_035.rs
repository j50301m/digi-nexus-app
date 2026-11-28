//! BT16-035 SlashAngemon（スラッシュエンジェモン） — Digimon / Yellow,Black / Lv.6 / DP 11000 / play 11 / Mega / Vaccine /
//!   [Authority].
//! Digivolve: Yellow Lv.5: Cost 3 / Black Lv.5: Cost 3 (a 2-color card = two single-color OR lines).
//! Effect: ＜Barrier＞ ＜Reboot＞
//!         [All Turns] [Once Per Turn] When a card is removed from your security stack, you may
//!           unsuspend this Digimon.
//!         (Rule) Trait: Has [Angel] type.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §16-11, §16-25.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_035::UNSUSPEND_GATE;

/// `[All Turns][Once Per Turn]` `When::WhenSecurityRemoved`: a card left YOUR security stack → you may
/// unsuspend this Digimon.
fn on_your_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "removed from YOUR security stack"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-035",
    name: "スラッシュエンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AUTHORITY],
    rule_traits: &["天使型"],
    properties: &[Property::Barrier, Property::Reboot],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When a card is removed from your security stack, you may unsuspend this Digimon.",
            "【お互いのターン】[ターンに1回]自分のセキュリティが減ったとき、このデジモンをアクティブにできる。",
            "【雙方回合】［每回合1次］我方安全區卡片減少時，此數碼寶貝可置為活動狀態。",
            "【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_your_security_removed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn icons_and_rule_angel_trait() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-035"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
        assert!(
            test_base_traits(&CARD).any(|t| t == "天使型"),
            "(Rule) [Angel] trait present"
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "能天使型"),
            "printed [Authority] still present"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [All Turns][OPT]: a card leaves p0's OWN security (p1 attacks p0 → security check) → p0 may
    // unsuspend its suspended SlashAngemon.
    #[test]
    fn unsuspends_self_when_your_security_removed() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 can legally attack p0
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // memory on p1's side so the attack is legal (§16-16)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-035"], true)); // suspended SlashAngemon (p0)
        g.players[0].security = vec![SecCard::down("T-ATK".into())]; // a card to remove from p0's stack
        g.players[1].battle.push(inst(9, &["T-ATK"], false)); // p1 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // unsuspend self
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_gate,
            "the unsuspend gate was offered when a card left p0's security"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("SlashAngemon on field");
        assert!(
            !me.suspended,
            "SlashAngemon unsuspended after a card left p0's security"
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
                .push(self_gate_instance(1, &["BT16-035"], suspended));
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
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT16-035"));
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
                assert_eq!(carrier.stack_top().map(String::as_str), Some("BT16-035"));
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
