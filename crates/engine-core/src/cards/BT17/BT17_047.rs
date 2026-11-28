//! BT17-047 Parrotmon（パロットモン） — Digimon / Green / Lv.5 / DP 7000 / play 7 / digivolve Green 3 from Lv.4
//!   / Ultimate / Vaccine / [Giant Bird].
//! Effect: [Security] At the end of the battle, if you don't have Digimon, play this card without
//!           paying the cost.
//!         [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon.
//! Inherited: [All Turns] [Once Per Turn] When this Digimon deletes an opponent's Digimon in battle,
//!           you may unsuspend this Digimon.
//! Security: (none)
//!
//!
//! References: §13-1-8-3, §16-13.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_047::SUSPEND_OPP;
use crate::decision::prompt::catalog::bt17_047::UNSUSPEND_SELF_GATE;

/// `[Security]` O3: at the end of the §13 battle, if the security owner has NO field Digimon, play
/// this card free.
fn security_play_if_no_digimon(ctx: &Ctx) -> RunResult {
    let has_digimon = ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    });
    if has_digimon {
        return Ok(Outcome::Nothing); // "if you DON'T have Digimon"
    }
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

/// `[On Play]`/`[When Digivolving]`: suspend 1 of your opponent's Digimon.
fn suspend_opponent(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_OPP)? {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// inherited `[All Turns][OPT]` `When::WhenWinningBattle`: you may unsuspend this Digimon.
fn inherited_unsuspend_self(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_SELF_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-047",
    name: "パロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, you may unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, if you don't have Digimon, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、自分のデジモンがいないなら、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，若場上不存在我方的數碼寶貝，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，若我方的场上不存在数码宝贝，则不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_if_no_digimon(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_unsuspend_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE4: CardDef = CardDef {
        number: "T-S4",
        name: "Source4mon",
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
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play] from hand: suspend 1 opponent Digimon.
    #[test]
    fn on_play_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-047".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("foe")
                .suspended
        );
    }

    // box2 [When Digivolving] (same body as box1 [On Play], but via a real digivolve): suspend 1
    // opponent Digimon.
    #[test]
    fn when_digivolving_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &SOURCE4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"], false));
        g.players[0].hand = vec!["BT17-047".into()];
        g.players[0].deck = vec!["T-S4".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("foe")
                .suspended,
            "the opponent Digimon was suspended"
        );
    }

    // [Security]: revealed during a check while the owner has NO Digimon → played to the field at end
    // of battle (then its [On Play] suspends an opponent's Digimon).
    #[test]
    fn security_plays_when_no_digimon() {
        let reg = Registry::new(vec![&CARD, &SOURCE4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // p0 attacks the player; p1 has no field Digimon and Parrotmon in security.
        g.players[0].battle.push(inst(1, &["T-S4"], false)); // a 5000 attacker (loses to 7000 checker)
        g.players[1].security = vec![SecCard::down("BT17-047".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // the [On Play] suspend pick (target the attacker)
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-047")),
            "Parrotmon was played to p1's field at end of battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            0,
            "the security card was consumed"
        );
    }

    // [Security]: owner HAS a field Digimon → NOT played (trashed by §13-1-8-4 like a normal check).
    #[test]
    fn security_not_played_when_have_digimon() {
        let reg = Registry::new(vec![&CARD, &SOURCE4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"], false));
        g.players[1].battle.push(inst(20, &["T-FOE"], false)); // p1 HAS a Digimon
        g.players[1].security = vec![SecCard::down("BT17-047".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-047")),
            "Parrotmon NOT played (the owner has a Digimon)"
        );
    }

    // inherited [All Turns][OPT]: deleting an opponent's Digimon in battle → may unsuspend self.
    #[test]
    fn inherited_unsuspends_self_on_battle_win() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // Parrotmon buried under an 11000 carrier; it attacks a weaker suspended foe, wins, survives
        // → at End it becomes suspended, then the inherited box may unsuspend it.
        g.players[0]
            .battle
            .push(inst(1, &["BT17-047", "T-CAR"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // 3000, suspended → legal target, loses
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was deleted in battle"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("self")
                .suspended,
            "the carrier unsuspended itself via the inherited battle-win box"
        );
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_bt11_010::CARD.dp, CardNumber::new(5000));
        assert!(
            crate::cards::card_bt11_010::CARD
                .properties
                .contains(&Property::Raid)
        );
        assert_eq!(CARD.level, CardNumber::new(5));
        assert_eq!(crate::cards::card_st4_12::CARD.level, CardNumber::new(6));
        assert!(
            crate::cards::card_st4_12::CARD
                .colors
                .contains(&Color::Green)
        );
        // Real Raid attackers lose in battle; no synthetic attack permission or state change is installed.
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
                .push(self_gate_instance(1, &["BT17-047", "ST4-12"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-03"], false));
            game.players[0].security = vec![SecCard::down("ST1-11".into())];
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["BT11-010"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["BT11-010"], false));
            let mut engine = Engine::new(game, &registry);
            for (index, attacker) in [9, 10].into_iter().enumerate() {
                let defending_suspended = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("carrier before attack")
                    .suspended;
                let target = if defending_suspended {
                    crate::AttackTargetData::Digimon(1)
                } else {
                    crate::AttackTargetData::Player
                };
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack { attacker, target }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real Raid pause").clone();
                    let answer =
                        if decision.prompt.label.as_ref() == Some(UNSUSPEND_SELF_GATE.text()) {
                            gates += 1;
                            assert_eq!(decision.chooser, 0);
                            assert_eq!(decision.prompt.source.as_deref(), Some("ST4-12"));
                            assert_eq!(decision.prompt.inherited_from.as_deref(), Some("BT17-047"));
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
                                    assert_eq!(decision.chooser, 1);
                                    if defending_suspended {
                                        assert!(options.contains(&2));
                                        Answer::Iids(vec![])
                                    } else {
                                        assert_eq!(options, &[1]);
                                        Answer::Iids(vec![1])
                                    }
                                }
                                other => panic!("unexpected formal Raid choice: {other:?}"),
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
                assert_eq!(engine.game().turn, 1);
                assert!(
                    !engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == attacker)
                );
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("ST4-12"));
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 2 && !instance.suspended)
                );
                assert_eq!(
                    engine.game().players[0].security.len(),
                    1,
                    "Raid or the declared Digimon battle prevents a security check"
                );
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed attack before idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }
}
