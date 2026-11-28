//! EX13-054 Nanimon / ナニモン — digimon; black; Lv.4; DP 3000; play cost 3.
//! Form: Champion; Attribute: Virus; Traits: インベイド型.
//! Digivolve: [{"colors": ["black", "yellow"], "cost": 2, "level": 3}].
//! effect (en): [Security] At the end of the battle, play this card without paying the cost.[On Play] [On Deletion] 1 of your opponent's Digimon can't attack players until their turn ends.(Rule) Trait: Has [Mutant] Type.
//! inherited_effect (en): [All Turns] This Digimon gets +1000 DP.
//! security_effect (en): none
//! effect (ja): 【セキュリティ】バトル終了時、このカードをコストを支払わず登場させる。【登場時】【消滅時】相手のターン終了まで、相手のデジモン1体はプレイヤーにアタックできない。〈ルール〉特徴:タイプ「突然変異型」を持つ。
//! inherited_effect (ja): 【お互いのターン】このデジモンをDP+1000。
//! security_effect (ja): none
//! effect (zh-Hant): 【登場時】【消滅時】在對方回合結束前，對方1隻數碼寶貝無法攻擊玩家。〈規則〉特徵:擁有「突然變異型」類型。
//! inherited_effect (zh-Hant): 【雙方回合】此數碼寶貝的DP值+1000。
//! security_effect (zh-Hant): 【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。
//! effect (zh-Hans): 【安防】当战斗结束时，不支付费用登场此卡牌。
//! 【登场时】【消灭时】直到对方的回合结束为止，对方的1只数码宝贝无法攻击玩家。
//! <规则>特征：拥有类型“突然变异型”。
//! inherited_effect (zh-Hans): 【双方的回合】此数码宝贝的DP+1000。
//! security_effect (zh-Hans): none
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_054::*;
static RESTRICT: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| {
        Ok(ops_or_nothing(
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?
                .into_iter()
                .map(|iid| Op::Restrict {
                    iid,
                    restriction: Restriction::AttackPlayers,
                    duration: until_their_turn_end(ctx),
                })
                .collect(),
        ))
    },
};
pub static CARD: CardDef = CardDef {
    number: "EX13-054",
    name: "ナニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::INVADER],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わず登場させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] 1 of your opponent's Digimon can't attack players until their turn ends.",
                "【登場時】【消滅時】相手のターン終了まで、相手のデジモン1体はプレイヤーにアタックできない。",
                "【登場時】【消滅時】在對方回合結束前，對方1隻數碼寶貝無法攻擊玩家。",
                "【登场时】【消灭时】直到对方的回合结束为止，对方的1只数码宝贝无法攻击玩家。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon gets +1000 DP.",
                "【お互いのターン】このデジモンをDP+1000。",
                "【雙方回合】此數碼寶貝的DP值+1000。",
                "【双方的回合】此数码宝贝的DP+1000。",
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
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle])),
            },
        ),
        RESTRICT.at(When::OnPlay),
        RESTRICT.at(When::OnDeletion),
    ],
    rule_traits: &["突然変異型"],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T541-054-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-054-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    static ATTACKER: CardDef = CardDef {
        dp: CardNumber::new(8000),
        ..body("T541-054-ATTACKER", "Attacker", 5)
    };
    static HOST: CardDef = CardDef {
        ..body("T541-054-HOST", "Host", 5)
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(3500),
        ..body("T541-054-ENEMY", "Enemy", 5)
    };
    #[test]
    fn a_real_security_battle_plays_this_card_after_battle_and_stops_the_attackers_next_player_attack()
     {
        let registry = Registry::new(vec![&CARD, &ATTACKER, &FILL, &SEC]);
        let mut game = setup(1);
        game.players[0].security[4] = SecCard::down(CARD.number.into());
        game.players[1].battle = vec![Instance::new(20, vec![ATTACKER.number.into()])];
        let mut engine = Engine::new(game, &registry);
        let step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
        );
        finish(&mut engine, &registry, step, true);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
        assert!(crate::restriction_active(
            engine.committed(),
            &registry,
            20,
            Restriction::AttackPlayers
        ));
    }
    #[test]
    fn actual_deletion_restricts_an_opponent_and_the_inherited_bonus_changes_a_battle() {
        let registry = Registry::new(vec![&CARD, &ATTACKER, &HOST, &ENEMY, &FILL, &SEC]);
        for inherited in [false, true] {
            let mut game = setup(1);
            game.players[0].battle = vec![
                Instance::new(
                    1,
                    if inherited {
                        vec![CARD.number.into(), HOST.number.into()]
                    } else {
                        vec![HOST.number.into()]
                    },
                )
                .with_suspended(true),
            ];
            game.players[1].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Digimon(1),
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert_eq!(!engine.committed().players[0].battle.is_empty(), inherited);
        }
        let mut game = setup(1);
        game.players[0].battle =
            vec![Instance::new(1, vec![CARD.number.into()]).with_suspended(true)];
        game.players[1].battle = vec![Instance::new(20, vec![ATTACKER.number.into()])];
        let mut engine = Engine::new(game, &registry);
        let step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Digimon(1),
            }),
        );
        finish(&mut engine, &registry, step, true);
        assert!(engine.committed().players[0].battle.is_empty());
    }
}
