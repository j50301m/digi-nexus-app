//! LM-039 Valkyrimon（ヴァルキリモン） — Red/Blue Digimon, Lv.6, DP12000, play12.
//! Mega / Free / Warrior. Digivolve: Red Lv.5 cost4 or Blue Lv.5 cost4.
//! Special Digivolution: [Silphymon] cost3.
//! Effect: [When Digivolving] ＜Blitz＞.
//! [When Digivolving] [When Attacking] [Once Per Turn] Return 1 of your opponent's Digimon
//! with 8000 DP or less to the bottom of the deck. If this effect didn't return, this Digimon
//! gains ＜Security A. +1＞ for the turn.
//! [Your Turn] This Digimon's attack target can't change.
//! Inherited / Security: none.
//! Rules: §11-2-7, §12, §16-23; Q6081 forbids changing even its own attack target.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_039::RETURN_PICK;

fn when_digivolving_blitz(ctx: &Ctx) -> RunResult {
    let Some(attacker) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker }]))
}

fn security_bonus(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

fn return_or_bonus(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(8000), false, &RETURN_PICK)?
    else {
        return security_bonus(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        }],
        |ctx, applied| {
            if applied.took_effect(0) {
                Ok(Outcome::Nothing)
            } else {
                security_bonus(ctx)
            }
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "LM-039",
    name: "ヴァルキリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Blue],
    form: Form::Mega,
    attribute: Attribute::Free,
    traits: &[crate::TypeTrait::WARRIOR],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("シルフィーモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    blitz_effects: &[0],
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
                "[When Digivolving] ＜Blitz＞",
                "【進化時】≪進撃≫",
                "【進化時】《進擊》",
                "【进化时】《进击》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Return 1 of your opponent's Digimon with 8000 DP or less to the bottom of the deck. If this effect didn't return, this Digimon gains ＜Security A. +1＞ for the turn.",
                "【進化時】【アタック時】[ターンに1回]DP8000以下の相手のデジモン1体をデッキの下に戻す。この効果で戻らなかったなら、ターン終了まで、このデジモンは≪Sアタック+1≫を得る。",
                "【進化時】【攻擊時】［每回合1次］將對方1隻DP值8000以下的數碼寶貝放回卡組下面。若以此效果沒有放回卡組，在回合結束前，此數碼寶貝獲得《S攻擊+1》。",
                "【进化时】【攻击时】[每回合1次]将对方1只DP不高于8000的数码宝贝放回到其卡组最下方。若通过此效果没有放回，则直到回合结束为止，此数码宝贝获得《安防攻击+1》效果。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-3",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon's attack target can't change.",
                "【自分のターン】このデジモンのアタックの対象は変更されない。",
                "【我方回合】此數碼寶貝的攻擊對象無法變更。",
                "【我方的回合】此数码宝贝的攻击对象不会被变更。",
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
                run: |ctx| when_digivolving_blitz(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| return_or_bonus(ctx),
            },
        ),
    ],
    persistent: &[YOUR_TURN_ATTACK_TARGET_LOCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static BLOCKER: CardDef = CardDef {
        number: "T-LM39-BLOCKER",
        name: "High DP blocker",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-LM39-FILLER",
        name: "Security fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LM39-LOW",
        name: "Low target",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    static IMMUNE: CardDef = CardDef {
        number: "T-LM39-IMMUNE",
        name: "Immune target",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
            },
        }],
        ..CardDef::EMPTY
    };
    static STRONG: CardDef = CardDef {
        number: "T-LM39-STRONG",
        name: "Strong target",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        ..CardDef::EMPTY
    };
    static SWITCH_SOURCE: CardDef = CardDef {
        number: "T-LM39-SWITCH",
        name: "Own target switch fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(OutcomeData::Sequence(vec![OpData::SwitchAttackTarget {
                        target: crate::AttackTargetData::Digimon(ctx.game.test_reference(2)),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RAID_SOURCE: CardDef = CardDef {
        number: "T-LM39-RAID",
        name: "Inherited Raid fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Raid)],
            },
        }],
        ..CardDef::EMPTY
    };
    static SILPHY: CardDef = CardDef {
        number: "T-LM39-SILPHY",
        name: "シルフィーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };
    static RED5: CardDef = CardDef {
        number: "T-LM39-RED5",
        name: "Red source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };
    static BLUE5: CardDef = CardDef {
        number: "T-LM39-BLUE5",
        name: "Blue source",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &BLOCKER,
            &FILLER,
            &LOW,
            &IMMUNE,
            &STRONG,
            &SWITCH_SOURCE,
            &RAID_SOURCE,
            &SILPHY,
            &RED5,
            &BLUE5,
        ])
    }
    fn attack_game(stack: &[&str]) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 3;
        game.players[0].battle.push(Instance::new(
            1,
            stack.iter().map(|s| s.to_string()).collect(),
        ));
        game.players[1].security = vec!["T-LM39-FILLER".into(); 4];
        game.ensure_next_iid(3);
        game
    }
    fn attack() -> Action {
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }
    }
    fn finish(engine: &mut Engine, mut step: StepResult, target: Option<crate::Iid>) -> StepResult {
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                break;
            }
            step = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    engine.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    engine.answer_choice(Answer::Iids(target.into_iter().collect()))
                }
                _ => engine.answer_choice(Answer::Bool(false)),
            };
        }
        step
    }
    #[test]
    fn successful_return_does_not_gain_security_bonus() {
        let reg = registry();
        let mut game = attack_game(&["LM-039"]);
        game.players[1]
            .battle
            .push(Instance::new(2, vec!["T-LM39-LOW".into()]));
        let mut engine = Engine::new(game, &reg);
        assert_eq!(engine.act(attack()), StepResult::AwaitDecision);
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![2])),
            StepResult::Idle
        );
        let game = engine.committed();
        assert!(game.players[1].battle.is_empty());
        assert_eq!(
            game.players[1].deck.first().map(|c| c.number().as_str()),
            Some("T-LM39-LOW")
        );
        assert_eq!(game.players[1].security.len(), 3);
    }
    #[test]
    fn immune_return_still_gains_security_bonus_after_restore() {
        let reg = registry();
        let mut game = attack_game(&["LM-039"]);
        game.players[1]
            .battle
            .push(Instance::new(2, vec!["T-LM39-IMMUNE".into()]));
        let mut engine = Engine::new(game, &reg);
        assert_eq!(engine.act(attack()), StepResult::AwaitDecision);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(engine.resume(Answer::Iids(vec![2])), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(game.players[1].battle.len(), 1);
        assert_eq!(game.players[1].security.len(), 2);
        assert!(game.players[1].deck.is_empty());
    }
    #[test]
    fn own_effect_cannot_switch_the_locked_target() {
        let reg = registry();
        let mut game = attack_game(&["T-LM39-SWITCH", "LM-039"]);
        let mut target = Instance::new(2, vec!["T-LM39-STRONG".into()]);
        target.suspended = true;
        game.players[1].battle.push(target);
        let mut engine = Engine::new(game, &reg);
        let step = engine.act(attack());
        assert_eq!(finish(&mut engine, step, None), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(game.players[1].security.len(), 2);
        assert!(game.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(game.players[1].battle.iter().any(|i| i.iid == 2));
    }
    #[test]
    fn selected_raid_cannot_switch_the_locked_target_after_restore() {
        let reg = registry();
        let mut game = attack_game(&["T-LM39-RAID", "LM-039"]);
        game.players[1]
            .battle
            .push(Instance::new(2, vec!["T-LM39-STRONG".into()]));
        let mut engine = Engine::new(game, &reg);
        let mut step = engine.act(attack());
        let mut selected_raid = false;
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&2));
                    selected_raid = true;
                    Answer::Iids(vec![2])
                }
                other => panic!("unexpected Raid decision: {other:?}"),
            };
            step = engine.resume(answer);
        }
        assert!(selected_raid);
        assert_eq!(step, StepResult::Idle);
        let game = engine.committed();
        assert_eq!(game.players[1].security.len(), 2);
        assert!(game.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(game.players[1].battle.iter().any(|i| i.iid == 2));
    }
    #[test]
    fn shoutmon_search_adds_the_printed_blitz_card_after_restore() {
        let reg = Registry::new(vec![
            &CARD,
            crate::cards::card("BT5-009").unwrap(),
            crate::cards::card("ST1-03").unwrap(),
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 1;
        game.memory = 3;
        game.players[0].hand = vec!["BT5-009".into()];
        game.players[0].deck = ["LM-039", "ST1-03", "ST1-03", "ST1-03", "ST1-03"]
            .iter()
            .rev()
            .map(|number| (*number).into())
            .collect();
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            act_with_reveal_order(&mut engine, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(
            resume_with_reveal_order(&mut engine, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let game = engine.committed();
        assert_eq!(game.players[0].hand.len(), 1);
        assert_eq!(game.players[0].hand[0], "LM-039");
        assert_eq!(game.players[0].deck.len(), 4);
    }
    #[test]
    fn top_lock_is_dormant_on_the_opponent_turn_and_below_a_top() {
        let reg = registry();
        for (turn, stack, expected) in [
            (0, vec!["LM-039"], true),
            (1, vec!["LM-039"], false),
            (0, vec!["LM-039", "T-LM39-FILLER"], false),
        ] {
            let mut game = attack_game(&stack);
            game.turn = turn;
            let view = serde_json::to_string(&player_view(&game, 0, &reg).unwrap()).unwrap();
            assert_eq!(view.contains("AttackTargetChange"), expected);
        }
    }
    #[test]
    fn losing_top_identity_restores_the_blocker_offer() {
        let reg = registry();
        let mut game = attack_game(&["LM-039", "T-LM39-FILLER"]);
        game.players[1]
            .battle
            .push(Instance::new(2, vec!["T-LM39-BLOCKER".into()]));
        let mut engine = Engine::new(game, &reg);
        assert_eq!(engine.act(attack()), StepResult::AwaitDecision);
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options.contains(&2))
        );
    }
    #[test]
    fn printed_red_blue_and_exact_silphymon_lines_are_legal() {
        let reg = registry();
        for (source, cost) in [
            ("T-LM39-RED5", 4),
            ("T-LM39-BLUE5", 4),
            ("T-LM39-SILPHY", 3),
        ] {
            let mut game = attack_game(&[source]);
            game.memory = 10;
            game.players[0].hand = vec!["LM-039".into()];
            game.players[0].deck = vec!["T-LM39-FILLER".into(); 2];
            let mut engine = Engine::new(game, &reg);
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                legal_actions(engine.game(), &reg)
                    .unwrap()
                    .contains(&action)
            );
            let step = engine.act(action);
            assert_eq!(finish(&mut engine, step, None), StepResult::Idle);
            assert_eq!(engine.committed().memory, 10 - cost);
            assert_eq!(engine.committed().players[0].hand.len(), 1);
        }
    }
    #[test]
    fn digivolution_and_attack_share_the_once_per_turn_box() {
        let reg = registry();
        let mut game = attack_game(&["T-LM39-SILPHY"]);
        game.memory = 10;
        game.players[0].hand = vec!["LM-039".into()];
        game.players[0].deck = vec!["T-LM39-FILLER".into(); 2];
        game.players[1]
            .battle
            .push(Instance::new(2, vec!["T-LM39-LOW".into()]));
        let mut engine = Engine::new(game, &reg);
        let step = engine.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(finish(&mut engine, step, Some(2)), StepResult::Idle);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(engine.act(attack()), StepResult::Idle);
        assert_eq!(
            engine.committed().players[1].security.len(),
            3,
            "the used box cannot grant a bonus again on attack"
        );
    }
    #[test]
    fn blitz_attacks_after_crossing_memory_and_the_bonus_expires() {
        let reg = registry();
        let mut game = attack_game(&["T-LM39-SILPHY"]);
        game.memory = 2;
        game.players[0].hand = vec!["LM-039".into()];
        game.players[0].deck = vec!["T-LM39-FILLER".into(); 3];
        game.players[1].deck = vec!["T-LM39-FILLER".into(); 3];
        let mut engine = Engine::new(game, &reg);
        let mut step = engine.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_blitz = false;
        for _ in 0..16 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
            step = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    engine.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMode { labels, .. } => {
                    let player = labels
                        .iter()
                        .position(|label| label.en == "player")
                        .unwrap();
                    saw_blitz = true;
                    engine.answer_choice(Answer::Number(player as i32))
                }
                _ => engine.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(step, StepResult::Idle);
        assert!(saw_blitz);
        let game = engine.committed();
        assert_eq!(game.players[1].security.len(), 2);
        assert!(game.players[0].battle[0].suspended);
        assert_eq!(game.turn, 1);
        let view = serde_json::to_string(&player_view(game, 0, &reg).unwrap()).unwrap();
        assert!(
            !view.contains("SecurityAttack"),
            "the temporary keyword expires when your turn ends"
        );
        assert!(
            !view.contains("AttackTargetChange"),
            "the printed lock is dormant on the opponent turn"
        );
    }

    #[test]
    fn top_attack_lock_prevents_a_blocker_offer() {
        let registry = Registry::new(vec![&CARD, &BLOCKER, &FILLER]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 3;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["LM-039".into()]));
        game.players[1]
            .battle
            .push(Instance::new(2, vec!["T-LM39-BLOCKER".into()]));
        game.players[1].security = vec!["T-LM39-FILLER".into(); 3];
        game.ensure_next_iid(3);
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let game = engine.committed();
        assert_eq!(game.players[1].security.len(), 1);
        assert!(!game.players[1].battle[0].suspended);
    }
}
