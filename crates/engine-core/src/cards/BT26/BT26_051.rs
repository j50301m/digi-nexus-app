//! BT26-051 Gomimon / ゴミモン — digimon; black; Lv.3; DP 4000; play cost 4.
//! Form: 並/アプモン; Attribute: ツール; Traits: ごみ箱 / セブンコード.
//! Digivolve: [{"colors": ["black"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0
//! ＜Detach ([Seven Code] trait)＞ (When this Digimon would leave the battle area other than by your effects, by trashing 1 of its specified link cards, it doesn't leave.)[Your Turn] [Once Per Turn] When this Digimon gets linked, 1 of your Digimon with the [Social], [Tool], [Open] or [Seven Code] trait gains ＜Collision＞ and +3000 DP for the turn.
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3 (Plug this card from the hand or battle area sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] ＜De-Digivolve 2＞ 1 of your opponent's Digimon.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「アプモン」を持つLv.2:コスト0
//! ≪分離《特徴「セブンコード」》≫（このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの指定のリンクカード1枚を破棄することで、離れない）【自分のターン】[ターン1回]このデジモンがリンクしたとき、ターン終了まで、特徴「ソーシャル」/「ツール」/「開放」/「セブンコード」を持つ自分のデジモン1体は≪衝突≫を得て、DP+3000。
//! [リンクDP] DP+3000
//! [リンク条件] 〈リンク〉特徴「アプモン」:コスト3（手札/バトルエリアから、このカードをバトルエリアの指定のデジモンに横向きで差し込む）
//! [リンク中効果] 【リンク時】相手のデジモン1体を≪退化2≫。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「APP獸」特徵Lv.2:消耗值0《分離《「七代碼」特徵》》（此數碼寶貝因我方效果以外的原因離開戰鬥區時，廢除1張此數碼寶貝指定的連線卡片，即不會離開）【我方回合】［每回合1次］此數碼寶貝連線時，在回合結束前，我方1隻擁有「社交」/「工具」/「開放」/「七代碼」特徵的數碼寶貝獲得《衝突》、DP值+3000。
//! DP+3000〈連線〉特徵「APP獸」：消耗值3（從手牌/戰鬥區，將這張卡片以橫向插入戰鬥區指定的數碼寶貝）【連線時】將對方1隻數碼寶貝《退化2》。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“应用兽”特征的Lv.2：费用0
//! 《分离《特征“七代码”》》（当此数码宝贝因我方效果以外的方式将要离开战斗区时，可丢弃此数码宝贝的1张指定的链接卡牌，并使此数码宝贝不会离开）
//! 【我方的回合】[每回合1次]当此数码宝贝进行链接时，直到回合结束为止，我方1只拥有“社交”/“工具”/“解放”/“七代码”特征的数码宝贝获得《冲突》效果，且DP+3000。
//! 〈链接〉特征“应用兽”：费用3（从手牌/战斗区中，将此卡牌以横向状态插入战斗区中指定的数码宝贝中）
//! 【DP+3000】
//! 【链接时】将对方的1只数码宝贝《退化2》。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_051 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_051::*;
fn trigger(ctx: &Ctx) -> bool {
    let Some(host) = ctx.self_iid.as_ref() else {
        return false;
    };
    match &ctx.event {
        Event::Linked { members } => members.iter().any(|m| &m.host == host),
        _ => false,
    }
}
fn grant(ctx: &Ctx) -> RunResult {
    let candidates = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                query::SOCIAL.matches(&d)
                    || query::TOOL.matches(&d)
                    || query::OPEN.matches(&d)
                    || query::CODE.matches(&d)
            })
        })
        .collect();
    Ok(ctx
        .pick_from_iids_prompt(candidates, 1, 1, &TARGET)?
        .first()
        .cloned()
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![iid.clone()],
                    keyword: Kw::Collision,
                    duration: Duration::ThisTurn,
                },
                Op::ModifyDp {
                    iid,
                    delta: 3000,
                    duration: Duration::ThisTurn,
                },
            ])
        }))
}
fn linking(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIG)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 2 }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-051",
    name: "ゴミモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::AppStandard,
    attribute: Attribute::Tool,
    traits: &[TypeTrait::TRASH_BIN, TypeTrait::SEVEN_CODE],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["アプモン"],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Detach ([Seven Code] trait)＞ (When this Digimon would leave the battle area other than by your effects, by trashing 1 of its specified link cards, it doesn't leave.)",
                "≪分離《特徴「セブンコード」》≫（このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの指定のリンクカード1枚を破棄することで、離れない）",
                "《分離《「七代碼」特徵》》（此數碼寶貝因我方效果以外的原因離開戰鬥區時，廢除1張此數碼寶貝指定的連線卡片，即不會離開）",
                "《分离《特征“七代码”》》（当此数码宝贝因我方效果以外的方式将要离开战斗区时，可丢弃此数码宝贝的1张指定的链接卡牌，并使此数码宝贝不会离开）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, 1 of your Digimon with the [Social], [Tool], [Open] or [Seven Code] trait gains ＜Collision＞ and +3000 DP for the turn.",
                "【自分のターン】[ターン1回]このデジモンがリンクしたとき、ターン終了まで、特徴「ソーシャル」/「ツール」/「開放」/「セブンコード」を持つ自分のデジモン1体は≪衝突≫を得て、DP+3000。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，在回合結束前，我方1隻擁有「社交」/「工具」/「開放」/「七代碼」特徵的數碼寶貝獲得《衝突》、DP值+3000。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，直到回合结束为止，我方1只拥有“社交”/“工具”/“解放”/“七代码”特征的数码宝贝获得《冲突》效果，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] ＜De-Digivolve 2＞ 1 of your opponent's Digimon.",
                "【リンク時】相手のデジモン1体を≪退化2≫。",
                "【連線時】將對方1隻數碼寶貝《退化2》。",
                "【链接时】将对方的1只数码宝贝《退化2》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(trigger)),
                run: |ctx| grant(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| linking(ctx),
            },
        ),
    ],
    properties: &[Property::Detach {
        trait_: &query::DETACH,
    }],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        name_exact: None,
        in_text: None,
        cost: 3,
    }),
    link_dp: 3000,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-051-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-051-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::SHAMAN, TypeTrait::TB, TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static DELETE: CardDef = CardDef {
        number: "T538-051-DELETE",
        name: "Delete",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid) -> Game {
        let mut g = Game::new();
        g.turn = seat;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual pause");
            let choice = if let DecisionKind::ChooseNumber { max, .. } = &d.kind {
                Answer::Number(*max)
            } else if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &d.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &d.kind
            {
                Answer::Indices(
                    constraints
                        .complete_order(
                            &(0..options.len()).collect::<Vec<_>>(),
                            &(0..options.len()).collect::<Vec<_>>(),
                        )
                        .unwrap(),
                )
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static APP: CardDef = CardDef {
        number: "T538-051-APP",
        name: "App",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        form: Form::AppStandard,
        attribute: Attribute::Tool,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            name_exact: None,
            in_text: None,
            cost: 1,
        }),
        ..CardDef::EMPTY
    };
    static EVO4: CardDef = CardDef {
        number: "T538-051-EVO4",
        name: "Four",
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static EVO5: CardDef = CardDef {
        number: "T538-051-EVO5",
        name: "Five",
        card_type: CardType::Digimon,
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    #[test]
    fn the_host_link_trigger_grants_collision_and_dp_once() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &APP, &EVO4, &EVO5]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[seat].hand = vec![APP.number.into(), APP.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Link {
                    player: seat,
                    source: LinkSource::Hand(0),
                    target: 1,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 7000);
            assert!(crate::has_keyword(e.game(), &r, 1, Property::Collision));
            let step = input(
                &mut e,
                &r,
                Ok(Action::Link {
                    player: seat,
                    source: LinkSource::Hand(0),
                    target: 1,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 7000);
        }
    }
    #[test]
    fn linking_this_card_to_an_appmon_de_digivolves_two_and_adds_link_dp() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &APP, &EVO4, &EVO5]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![APP.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(
                20,
                vec![FILL.number.into(), EVO4.number.into(), EVO5.number.into()],
            )];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Link {
                    player: seat,
                    source: LinkSource::Hand(0),
                    target: 1,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(
                e.committed().players[1 - seat].battle[0].stack(),
                vec![FILL.number.to_string()]
            );
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 6000);
            assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
        }
    }
    #[test]
    fn actual_link_granted_collision_requires_a_real_block_and_rejects_declining_it() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &APP]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[seat].hand = vec![APP.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Link {
                    player: seat,
                    source: LinkSource::Hand(0),
                    target: 1,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(
                input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player
                    })
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().expect("forced block").prompt.intent,
                PickIntent::Block
            );
            assert_eq!(
                answer(&mut e, &r, Answer::Iids(vec![])),
                StepResult::AwaitDecision,
                "Collision rejects declining an available block"
            );
            assert_eq!(
                e.decision().expect("same block window").prompt.intent,
                PickIntent::Block
            );
            let step = answer(&mut e, &r, Answer::Iids(vec![20]));
            finish(&mut e, &r, step, false);
            assert_eq!(e.committed().players[1 - seat].security.len(), 5);
            assert!(
                e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::Blocked { .. }))
            );
            assert!(e.committed().players[seat].battle.is_empty());
        }
    }

    static SPECIFIED_LINK: CardDef = CardDef {
        number: "T538-051-SPECIFIED-LINK",
        name: "Specified link",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        traits: &[TypeTrait::SEVEN_CODE],
        ..CardDef::EMPTY
    };
    static DELETE_HOST: CardDef = CardDef {
        number: "T538-051-DELETE-HOST",
        name: "Deletion partner",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn printed_detach_consumes_a_specified_link_for_opponent_deletion_but_not_own_deletion() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &HOST,
            &APP,
            &SPECIFIED_LINK,
            &DELETE_HOST,
        ]);
        for seat in 0..2 {
            for opponent in [false, true] {
                for specified in [false, true] {
                    let actor = if opponent { 1 - seat } else { seat };
                    let link = if specified { &SPECIFIED_LINK } else { &APP };
                    let mut g = setup(actor);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into()])
                            .with_links(vec![link.number.into()]),
                    ];
                    g.players[actor]
                        .battle
                        .push(Instance::new(20, vec![DELETE_HOST.number.into()]));
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                    finish(&mut e, &r, step, true);
                    let survives = opponent && specified;
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1),
                        survives
                    );
                    assert_eq!(
                        e.events().iter().any(|ev| matches!(
                            ev,
                            ClientEvent::EffectActivated { prevent_kw: Some(kw), .. } if kw == "Detach"
                        )),
                        survives
                    );
                    if survives {
                        assert!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .find(|i| i.iid == 1)
                                .expect("host")
                                .links()
                                .is_empty()
                        );
                        assert!(
                            e.committed().players[seat]
                                .trash
                                .iter()
                                .any(|c| c.as_str() == link.number)
                        );
                    }
                }
            }
        }
    }
}
