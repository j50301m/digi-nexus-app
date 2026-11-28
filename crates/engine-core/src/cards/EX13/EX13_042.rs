//! EX13-042 Bastemon / バステモン — digimon; green; Lv.5; DP 7000; play cost 7.
//! Form: Ultimate; Attribute: Virus; Traits: 獣人型.
//! Digivolve: [{"colors": ["green"], "cost": 3, "level": 4}].
//! effect (en): ＜Alliance＞[When Digivolving] [When Attacking] [Once Per Turn] You may play 1 play cost 4 or lower Digimon card with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits from your hand without paying the cost.
//! inherited_effect (en): ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//! security_effect (en): none
//! effect (ja): ≪連携≫【進化時】【アタック時】[ターン1回]自分の手札から、特徴に「獣」を含む登場コスト4以下のデジモンカード1枚をコストを支払わず登場できる。
//! inherited_effect (ja): ≪連携≫（このデジモンがアタックしたとき、他の自分のデジモン1体をレストさせることで、アタック終了まで、このデジモンにレストさせたデジモンのDPをプラスし、≪Sアタック+1≫を得る）
//! security_effect (ja): none
//! effect (zh-Hant): 《聯手》【進化時】【攻擊時】［每回合1次］從我方手牌中，1張含有「獸」特徵登場消耗值4以下的數碼寶貝卡不需耗費消耗值即可登場。
//! inherited_effect (zh-Hant): 《聯手》(此數碼寶貝攻擊時，使我方1隻其他的數碼寶貝休息，在攻擊結束前，休息的數碼寶貝DP值會加在此數碼寶貝上，並獲得《S攻擊+1》)
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《联协》
//! 【进化时】【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张特征中包含“兽”且登场费用不高于4的数码宝贝卡牌。
//! inherited_effect (zh-Hans): 《联协》（当此数码宝贝进行攻击时，可将我方的另1只数码宝贝转换为休息状态，直到攻击结束为止，此数码宝贝增加被转换为休息状态的数码宝贝的DP，并获得《安防攻击+1》效果）
//! security_effect (zh-Hans): none
//! Q&A: Q7340.
use crate::card_query::catalog::ex13_042 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_042::*;
static PLAY: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| {
        play_one_card_from_zones_gated(
            ctx,
            &[Zone::Hand],
            |c| c.is_digimon_card() && c.printed_play_cost().at_most(4) && query::BEAST.matches(&c),
            &PLAY_PICK,
        )
    },
};
pub static CARD: CardDef = CardDef {
    number: "EX13-042",
    name: "バステモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::BEASTKIN],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Alliance＞", "≪連携≫", "《聯手》", "《联协》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may play 1 play cost 4 or lower Digimon card with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits from your hand without paying the cost.",
                "【進化時】【アタック時】[ターン1回]自分の手札から、特徴に「獣」を含む登場コスト4以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌中，1張含有「獸」特徵登場消耗值4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张特征中包含“兽”且登场费用不高于4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)",
                "≪連携≫（このデジモンがアタックしたとき、他の自分のデジモン1体をレストさせることで、アタック終了まで、このデジモンにレストさせたデジモンのDPをプラスし、≪Sアタック+1≫を得る）",
                "《聯手》(此數碼寶貝攻擊時，使我方1隻其他的數碼寶貝休息，在攻擊結束前，休息的數碼寶貝DP值會加在此數碼寶貝上，並獲得《S攻擊+1》)",
                "《联协》（当此数码宝贝进行攻击时，可将我方的另1只数码宝贝转换为休息状态，直到攻击结束为止，此数码宝贝增加被转换为休息状态的数码宝贝的DP，并获得《安防攻击+1》效果）",
            ),
        },
    ],
    effects: &[PLAY.at(When::WhenDigivolving), PLAY.at(When::WhenAttacking)],
    properties: &[Property::Alliance],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Unmarked,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Alliance)],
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
        ..body("T541-042-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-042-SEC",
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

    static SOURCE: CardDef = CardDef {
        colors: &[Color::Green],
        ..body("T541-042-SOURCE", "Source", 4)
    };
    static BEAST: CardDef = CardDef {
        play_cost: CardNumber::new(4),
        traits: &[TypeTrait::BEAST],
        ..body("T541-042-BEAST", "Beast", 3)
    };
    static TOO_BIG: CardDef = CardDef {
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::BEAST],
        ..body("T541-042-TOO-BIG", "Large beast", 3)
    };
    static WRONG: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        ..body("T541-042-WRONG", "Other", 3)
    };
    #[test]
    fn real_evolution_free_plays_only_the_printed_cost_and_trait_and_can_decline() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &BEAST, &TOO_BIG, &WRONG, &FILL, &SEC]);
        for seat in 0..2 {
            for target in [&BEAST, &TOO_BIG, &WRONG] {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                    game.players[seat].hand = vec![CARD.number.into(), target.number.into()];
                    let mut engine = Engine::new(game, &registry);
                    let step = input(
                        &mut engine,
                        &registry,
                        Ok(Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }),
                    );
                    finish(&mut engine, &registry, step, accept);
                    assert_eq!(
                        engine.committed().players[seat].battle.len(),
                        1 + usize::from(accept && target.number == BEAST.number)
                    );
                }
            }
        }
    }
    #[test]
    fn actual_attack_can_play_the_ally_before_using_alliance() {
        let registry = Registry::new(vec![&CARD, &BEAST, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            game.players[seat].hand = vec![BEAST.number.into()];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert_eq!(engine.committed().players[seat].battle.len(), 2);
            assert!(engine.committed().players[seat].battle[1].suspended);
            assert_eq!(engine.committed().players[1 - seat].security.len(), 3);
        }
    }
    static HOST: CardDef = CardDef {
        ..body("T541-042-HOST", "Host", 6)
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(5000),
        ..body("T541-042-ENEMY", "Enemy", 5)
    };
    #[test]
    fn inherited_alliance_pays_with_the_ally_and_changes_security_checks_and_a_real_battle() {
        let registry = Registry::new(vec![&CARD, &HOST, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                for accept in [false, true] {
                    for battle in [false, true] {
                        let mut game = setup(seat);
                        game.players[seat].battle = vec![
                            Instance::new(
                                1,
                                if inherited {
                                    vec![CARD.number.into(), HOST.number.into()]
                                } else {
                                    vec![HOST.number.into()]
                                },
                            ),
                            Instance::new(2, vec![FILL.number.into()]),
                        ];
                        game.players[1 - seat].battle =
                            vec![Instance::new(20, vec![ENEMY.number.into()]).with_suspended(true)];
                        let mut engine = Engine::new(game, &registry);
                        let step = input(
                            &mut engine,
                            &registry,
                            Ok(Action::Attack {
                                attacker: 1,
                                target: if battle {
                                    crate::AttackTargetData::Digimon(20)
                                } else {
                                    crate::AttackTargetData::Player
                                },
                            }),
                        );
                        finish(&mut engine, &registry, step, accept);
                        let paid = inherited && accept;
                        let own = &engine.committed().players[seat].battle;
                        assert_eq!(own.iter().find(|i| i.iid == 2).unwrap().suspended, paid);
                        if battle {
                            assert_eq!(own.iter().any(|i| i.iid == 1), paid);
                            assert_eq!(
                                engine.committed().players[1 - seat].battle.is_empty(),
                                paid
                            );
                        } else {
                            assert_eq!(
                                engine.committed().players[1 - seat].security.len(),
                                if paid { 3 } else { 4 }
                            );
                        }
                    }
                }
            }
        }
    }
}
