//! EX13-013 WarGrowlmon / メガログラウモン — digimon; red; Lv.5; DP 8000; play cost 8.
//! Form: Ultimate; Attribute: Virus; Traits: サイボーグ型.
//! Digivolve: [{"colors": ["red"], "cost": 3, "level": 4}].
//! effect (en): ＜Engage＞ (At the end of your turn, this Digimon may attack.)[When Digivolving] [When Attacking] Delete 1 of your opponent's Digimon with 5000 DP or less. If this effect didn't delete, this Digimon gains ＜Piercing＞ and +3000 DP for the turn.[End of Attack] [On Deletion] You may play 1 Tamer card with [Guilmon] in its text from your hand or trash without paying the cost.
//! inherited_effect (en): [All Turns] [Once Per Turn] When any of your opponent's Digimon are deleted, if this Digimon has [Gallantmon] in its name, trash their top security card.
//! security_effect (en): none
//! effect (ja): ≪急襲≫（自分のターン終了時、このデジモンでアタックできる）【進化時】【アタック時】DP5000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、ターン終了まで、このデジモンは≪貫通≫を得て、DP+3000。【アタック終了時】【消滅時】自分の手札/トラッシュから、「ギルモン」の記述があるテイマーカード1枚をコストを支払わず登場できる。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]相手のデジモンが消滅したとき、このデジモンが名称に「デュークモン」を含むなら、相手のセキュリティを上から1枚破棄する。
//! security_effect (ja): none
//! effect (zh-Hant): 《突襲》（我方回合結束時，可使用此數碼寶貝進行攻擊）【進化時】【攻擊時】消滅對方1隻DP值5000以下的數碼寶貝。若以此效果沒有消滅，在回合結束前，此數碼寶貝獲得《貫通》、DP值+3000。【攻擊結束時】【消滅時】從我方手牌/廢卡區中，1張有記載「基爾獸」的馴獸師卡不需耗費消耗值即可登場。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］對方的數碼寶貝消滅時，若此數碼寶貝的名稱包含「紅蓮騎士獸」，從對方安全區最上面廢除1張卡片。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《急袭》（当我方的回合结束时，可以用此数码宝贝进行攻击）
//! 【进化时】【攻击时】消灭对方1只DP不高于5000的数码宝贝。若通过此效果没有消灭，则直到回合结束为止，此数码宝贝获得《贯通》效果，且DP+3000。
//! 【攻击结束时】【消灭时】可以从我方的手牌/废弃区中，不支付费用登场1张记述有“基尔兽”的驯兽师卡牌。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当对方的数码宝贝被消灭时，若此数码宝贝的名称中包含“公爵兽”，则丢弃对方安防区最上方的1张卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7238, Q7239, Q7240.
use crate::card_query::catalog::ex13_013 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_013::*;
fn delete_or_buff(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE,
    )?;
    delete_or_else(ctx, target, move |_| {
        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![me.clone()],
                keyword: Kw::Piercing,
                duration: Duration::ThisTurn,
            },
            Op::ModifyDp {
                iid: me,
                delta: 3000,
                duration: Duration::ThisTurn,
            },
        ]))
    })
}
fn play_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |card| card.is_tamer_card() && query::GUILMON.matches(&card),
        &PLAY,
    )
}
static DELETE_BUFF: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| delete_or_buff(ctx),
};
static PLAY_TAMER: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: play_tamer,
};

pub static CARD: CardDef = CardDef {
    number: "EX13-013",
    name: "メガログラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::CYBORG],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
            text: PromptText::new(
                "＜Engage＞ (At the end of your turn, this Digimon may attack.)",
                "≪急襲≫（自分のターン終了時、このデジモンでアタックできる）",
                "《突襲》（我方回合結束時，可使用此數碼寶貝進行攻擊）",
                "《急袭》（当我方的回合结束时，可以用此数码宝贝进行攻击）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] Delete 1 of your opponent's Digimon with 5000 DP or less. If this effect didn't delete, this Digimon gains ＜Piercing＞ and +3000 DP for the turn.",
                "【進化時】【アタック時】DP5000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、ターン終了まで、このデジモンは≪貫通≫を得て、DP+3000。",
                "【進化時】【攻擊時】消滅對方1隻DP值5000以下的數碼寶貝。若以此效果沒有消滅，在回合結束前，此數碼寶貝獲得《貫通》、DP值+3000。",
                "【进化时】【攻击时】消灭对方1只DP不高于5000的数码宝贝。若通过此效果没有消灭，则直到回合结束为止，此数码宝贝获得《贯通》效果，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack] [On Deletion]",
                "【アタック終了時】【消滅時】",
                "【攻擊結束時】【消滅時】",
                "【攻击结束时】【消灭时】",
            )),
            text: PromptText::new(
                "[End of Attack] [On Deletion] You may play 1 Tamer card with [Guilmon] in its text from your hand or trash without paying the cost.",
                "【アタック終了時】【消滅時】自分の手札/トラッシュから、「ギルモン」の記述があるテイマーカード1枚をコストを支払わず登場できる。",
                "【攻擊結束時】【消滅時】從我方手牌/廢卡區中，1張有記載「基爾獸」的馴獸師卡不需耗費消耗值即可登場。",
                "【攻击结束时】【消灭时】可以从我方的手牌/废弃区中，不支付费用登场1张记述有“基尔兽”的驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon are deleted, if this Digimon has [Gallantmon] in its name, trash their top security card.",
                "【お互いのターン】[ターン1回]相手のデジモンが消滅したとき、このデジモンが名称に「デュークモン」を含むなら、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］對方的數碼寶貝消滅時，若此數碼寶貝的名稱包含「紅蓮騎士獸」，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当对方的数码宝贝被消灭时，若此数码宝贝的名称中包含“公爵兽”，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        DELETE_BUFF.at(When::WhenDigivolving),
        DELETE_BUFF.at(When::WhenAttacking),
        PLAY_TAMER.at(When::EndOfAttack),
        PLAY_TAMER.at(When::OnDeletion),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event.deletions().iter().any(|m| {
                        m.owner != ctx.controller && m.facts.as_ref().is_some_and(|d| d.is_digimon)
                    })
                })),
                run: |ctx| {
                    Ok(
                        if ctx
                            .self_iid
                            .as_ref()
                            .and_then(|iid| top_card_def(ctx.game, ctx.registry, iid))
                            .is_some_and(|d| query::GALLANTMON.matches(&d))
                        {
                            Outcome::Sequence(vec![Op::TrashSecurityTop {
                                player: 1 - ctx.controller,
                                n: 1,
                            }])
                        } else {
                            Outcome::Nothing
                        },
                    )
                },
            },
        ),
    ],
    properties: &[Property::Engage],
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
        ..body("T540-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T540-EGG-SEC",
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
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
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
        colors: &[Color::Red],
        ..body("T540-013-SOURCE", "Source", 4)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-013-HOST", "デュークモンX抗体", 6)
    };
    static OTHER: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-013-OTHER", "Other", 6)
    };
    static LOW: CardDef = CardDef {
        dp: CardNumber::new(5000),
        ..body("T540-013-LOW", "Low", 4)
    };
    static HIGH: CardDef = CardDef {
        dp: CardNumber::new(7000),
        ..body("T540-013-HIGH", "High", 4)
    };
    static IMMUNE: CardDef = CardDef {
        dp: CardNumber::new(5000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
            },
        }],
        ..body("T540-013-IMMUNE", "Immune", 4)
    };
    static TAMER: CardDef = CardDef {
        number: "T540-013-TAMER",
        name: "ギルモン",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static NOT_TAMER: CardDef = body("T540-013-NOT-TAMER", "ギルモン", 3);
    static DELETE_SELF: CardDef = CardDef {
        number: "T540-013-DELETE-SELF",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ctx
                        .all_digimons(Filter::your_digimon())
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::Delete { iid }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static DELETE_ENEMY: CardDef = CardDef {
        number: "T540-013-DELETE-ENEMY",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ctx
                        .all_digimons(Filter::any_digimon().min_dp(5000).max_dp(5000))
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::Delete { iid }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_evolution_must_delete_a_legal_target_and_gains_the_fallback_only_without_a_deletion()
    {
        let bonus = &crate::cards::card_ex13_007::CARD;
        let registry = Registry::new(vec![
            &CARD, &SOURCE, &LOW, &HIGH, &IMMUNE, bonus, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for target in [&LOW, &HIGH, &IMMUNE] {
                for boosted in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle = vec![Instance::new(
                        1,
                        if boosted {
                            vec![bonus.number.into(), SOURCE.number.into()]
                        } else {
                            vec![SOURCE.number.into()]
                        },
                    )];
                    game.players[seat].hand = vec![CARD.number.into()];
                    game.players[1 - seat].battle =
                        vec![Instance::new(20, vec![target.number.into()])];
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
                    finish(&mut engine, &registry, step, true);
                    let deleted =
                        target.number != IMMUNE.number && (target.number == LOW.number || boosted);
                    assert_eq!(
                        engine.committed().players[1 - seat].battle.is_empty(),
                        deleted
                    );
                    assert_eq!(
                        crate::effective_dp(engine.committed(), &registry, 1),
                        CARD.dp.test_value() + if deleted { 0 } else { 3000 }
                    );
                    assert_eq!(
                        crate::has_keyword(engine.committed(), &registry, 1, Property::Piercing),
                        !deleted
                    );
                }
            }
        }
    }
    #[test]
    fn actual_attack_end_or_deletion_can_play_only_a_guilmon_text_tamer_from_either_zone() {
        let registry = Registry::new(vec![&CARD, &TAMER, &NOT_TAMER, &DELETE_SELF, &FILL, &SEC]);
        for seat in 0..2 {
            for deletion in [false, true] {
                for trash in [false, true] {
                    for matching in [false, true] {
                        for accept in [false, true] {
                            let mut game = setup(seat);
                            game.players[seat].battle = vec![
                                Instance::new(1, vec![CARD.number.into()]),
                                Instance::new(9, vec![DELETE_SELF.number.into()]),
                            ];
                            let target = if matching {
                                TAMER.number
                            } else {
                                NOT_TAMER.number
                            };
                            if trash {
                                game.players[seat].trash = vec![target.into()]
                            } else {
                                game.players[seat].hand = vec![target.into()]
                            };
                            let mut engine = Engine::new(game, &registry);
                            let action = if deletion {
                                Action::ActivateMain { iid: 9 }
                            } else {
                                Action::Attack {
                                    attacker: 1,
                                    target: crate::AttackTargetData::Player,
                                }
                            };
                            let step = input(&mut engine, &registry, Ok(action));
                            finish(&mut engine, &registry, step, accept);
                            assert_eq!(
                                engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.stack_top().is_some_and(|c| c == TAMER.number)),
                                matching && accept
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn inherited_opponent_deletion_on_either_turn_trashes_one_security_only_once_for_gallantmon() {
        let registry = Registry::new(vec![
            &CARD,
            &HOST,
            &OTHER,
            &LOW,
            &DELETE_SELF,
            &DELETE_ENEMY,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for inherited in [false, true] {
                    for matching in [false, true] {
                        let actor = if own_turn { seat } else { 1 - seat };
                        let mut game = setup(actor);
                        let host = if matching { HOST.number } else { OTHER.number };
                        game.players[seat].battle = vec![Instance::new(
                            1,
                            if inherited {
                                vec![CARD.number.into(), host.into()]
                            } else {
                                vec![host.into()]
                            },
                        )];
                        game.players[1 - seat].battle = vec![
                            Instance::new(20, vec![LOW.number.into()]),
                            Instance::new(21, vec![LOW.number.into()]),
                        ];
                        game.players[actor]
                            .battle
                            .push(Instance::new(9, vec![DELETE_ENEMY.number.into()]));
                        let mut engine = Engine::new(game, &registry);
                        for _ in 0..2 {
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, true);
                        }
                        assert_eq!(
                            engine.committed().players[1 - seat].security.len(),
                            if inherited && matching { 4 } else { 5 }
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn engage_can_start_a_real_end_turn_attack_and_run_its_attack_end_box() {
        let registry = Registry::new(vec![&CARD, &TAMER, &FILL, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                game.players[seat].hand = vec![TAMER.number.into()];
                let mut engine = Engine::new(game, &registry);
                let step = input(&mut engine, &registry, Ok(Action::Pass));
                finish(&mut engine, &registry, step, accept);
                assert_eq!(
                    engine.committed().players[1 - seat].security.len(),
                    if accept { 4 } else { 5 }
                );
                assert_eq!(
                    engine.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == TAMER.number)),
                    accept
                );
            }
        }
    }
}
