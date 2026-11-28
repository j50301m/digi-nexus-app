//! BT26-037 Weatherdramon / ウェザドラモン — Digimon; Green; Lv.4; DP5000; play5.
//! Form: 超/アプモン; Attribute: ナビ; Traits: 天候 / セブンコード.
//! Digivolve: Green Lv.3 cost2 / Standard any color cost2.
//! effect (en): [Special Digivolution Condition] [App Fusion] [Weathermon] & [Rocketmon] & [Newsmon]: Cost 0
//! ＜Blocker＞ ＜Detach ([Seven Code] trait)＞ (When this Digimon would leave the battle area other than by your effects, by trashing 1 of its specified link cards, it doesn't leave.)[On Play] [When Digivolving] You may link 1 level 3 Digimon card with the [Navi], [System] or [Seven Code] trait from this Digimon's digivolution cards to this Digimon without paying the cost.
//! [Special Play Condition] Assembly -2: Lv.3 [Navi]/[System]/[Seven Code] trait Digimon card
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3 (Plug this card from the hand or battle area sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] This Digimon may battle 1 of your opponent's Digimon.
//! effect (ja): [特殊進化] 〔アプ合体〕「ウェザーモン」＆「ロケットモン」＆「ニュースモン」:コスト0
//! ≪ブロッカー≫≪分離《特徴「セブンコード」》≫（このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの指定のリンクカード1枚を破棄することで、離れない）【登場時】【進化時】このデジモンの進化元から、特徴「ナビ」/「システム」/「セブンコード」を持つLv.3のデジモンカード1枚をこのデジモンにコストを支払わずリンクできる。
//! [特殊登場] アセンブリ-2:特徴「ナビ」/「システム」/「セブンコード」を持つLv.3のデジモンカード
//! [リンクDP] DP+3000
//! [リンク条件] 〈リンク〉特徴「アプモン」:コスト3（手札/バトルエリアから、このカードをバトルエリアの指定のデジモンに横向きで差し込む）
//! [リンク中効果] 【リンク時】このデジモンと相手のデジモン1体でバトルできる。
//! effect (zh-Hant): 〔APP合體〕「ウェザーモン」＆「ロケットモン」＆「ニュースモン」:消耗值0《格擋》《分離《「七代碼」特徵》》（此數碼寶貝因我方效果以外的原因離開戰鬥區時，廢除1張此數碼寶貝指定的連線卡片，即不會離開）【登場時】【進化時】從此數碼寶貝的進化元中，1張擁有「導航」/「系統」/「七代碼」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。集結-2:擁有「ナビ」/「系統」/「七代碼」特徵Lv.3的數碼寶貝卡
//! DP+3000〈連線〉特徵「APP獸」：消耗值3（從手牌/戰鬥區，將這張卡片以橫向插入戰鬥區指定的數碼寶貝）【連線時】可使此數碼寶貝與對方1隻數碼寶貝進行對戰。
//! effect (zh-Hans): 〔应用合体〕“天气兽”&“火箭兽”&“新闻兽”：费用0
//! 《阻挡者》《分离《特征“七代码”》》（当此数码宝贝因我方效果以外的方式将要离开战斗区时，可丢弃此数码宝贝的1张指定的链接卡牌，并使此数码宝贝不会离开）
//! 【登场时】【进化时】可以从此数码宝贝的进化源中，不支付费用将1张拥有“导航”/“系统”/“七代码”特征的Lv.3数码宝贝卡牌与此数码宝贝链接。
//! 【组装-2：拥有“导航”/“系统”/“七代码”特征的Lv.3数码宝贝卡牌】
//! 〈链接〉特征“应用兽”：费用3（从手牌/战斗区中，将此卡牌以横向状态插入战斗区中指定的数码宝贝中）
//! 【DP+3000】
//! 【链接时】可以用此数码宝贝和对方的1只数码宝贝进行战斗。
//! Q&A: Q7017. Japanese card-list text takes priority; the Traditional Chinese website Link sentence differs from the Japanese official face.
use crate::card_query::catalog::bt26_037 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_037::*;
fn link(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let candidates = ctx.game.instance(&host).map_or(vec![], |i| {
        i.under_cards_with_ids(ctx.registry)
            .filter(|(_, id, d)| {
                d.is_digimon_card()
                    && d.printed_level().equal_to(3)
                    && (query::NAVI.matches(d)
                        || query::SYSTEM.matches(d)
                        || query::CODE.matches(d))
                    && ctx.link_condition_ok(&id.to_string(), ctx.controller, &host)
            })
            .map(|(index, _, _)| LinkCandidate::OwnStack(index))
            .collect::<Vec<_>>()
    });
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let selected =
            ctx.choose_link_sources_prompt(Some(host.clone()), &candidates, (1, 1), &LINK)?;
        let placement = selected.first().and_then(|(_, source)| match source {
            LinkCardSource::OwnStack(card) => Some(LinkPlacement::Digivolution {
                host,
                card: card.clone(),
            }),
            _ => None,
        });
        Ok(ops_or_nothing(
            Simultaneous::LinkWithoutPaying {
                placements: placement.into_iter().collect(),
            }
            .into_ops(),
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn linked(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let candidates = ctx.all_digimons(Filter::opponent_digimon());
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&BATTLE_GATE, |ctx| {
        Ok(ctx
            .pick_from_iids_prompt(candidates, 1, 1, &TARGET)?
            .first()
            .cloned()
            .map_or(Outcome::Nothing, |target| {
                Outcome::Sequence(vec![Op::BattleByEffect {
                    attacker: host,
                    target,
                    comparison: BattleComparison::Rules,
                }])
            }))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-037",
    name: "ウェザドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::AppSuper,
    attribute: Attribute::Navi,
    traits: &[TypeTrait::WEATHER, TypeTrait::SEVEN_CODE],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Blocker＞ ＜Detach ([Seven Code] trait)＞ (When this Digimon would leave the battle area other than by your effects, by trashing 1 of its specified link cards, it doesn't leave.)",
                "≪ブロッカー≫≪分離《特徴「セブンコード」》≫（このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの指定のリンクカード1枚を破棄することで、離れない）",
                "《格擋》《分離《「七代碼」特徵》》（此數碼寶貝因我方效果以外的原因離開戰鬥區時，廢除1張此數碼寶貝指定的連線卡片，即不會離開）",
                "《阻挡者》《分离《特征“七代码”》》（当此数码宝贝因我方效果以外的方式将要离开战斗区时，可丢弃此数码宝贝的1张指定的链接卡牌，并使此数码宝贝不会离开）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may link 1 level 3 Digimon card with the [Navi], [System] or [Seven Code] trait from this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【登場時】【進化時】このデジモンの進化元から、特徴「ナビ」/「システム」/「セブンコード」を持つLv.3のデジモンカード1枚をこのデジモンにコストを支払わずリンクできる。",
                "【登場時】【進化時】從此數碼寶貝的進化元中，1張擁有「導航」/「系統」/「七代碼」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【登场时】【进化时】可以从此数码宝贝的进化源中，不支付费用将1张拥有“导航”/“系统”/“七代码”特征的Lv.3数码宝贝卡牌与此数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[2],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] This Digimon may battle 1 of your opponent's Digimon.",
                "【リンク時】このデジモンと相手のデジモン1体でバトルできる。",
                "【連線時】可使此數碼寶貝與對方1隻數碼寶貝進行對戰。",
                "【链接时】可以用此数码宝贝和对方的1只数码宝贝进行战斗。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: link,
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: link,
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: linked,
            },
        ),
    ],
    properties: &[
        Property::Blocker,
        Property::Detach {
            trait_: &query::DETACH,
        },
    ],
    app_fusion: &[
        AppFusionReq {
            from_name: "ウェザーモン",
            link_card: "ロケットモン",
            cost: 0,
        },
        AppFusionReq {
            from_name: "ウェザーモン",
            link_card: "ニュースモン",
            cost: 0,
        },
        AppFusionReq {
            from_name: "ロケットモン",
            link_card: "ウェザーモン",
            cost: 0,
        },
        AppFusionReq {
            from_name: "ロケットモン",
            link_card: "ニュースモン",
            cost: 0,
        },
        AppFusionReq {
            from_name: "ニュースモン",
            link_card: "ウェザーモン",
            cost: 0,
        },
        AppFusionReq {
            from_name: "ニュースモン",
            link_card: "ロケットモン",
            cost: 0,
        },
    ],
    assembly: Some(AssemblyReq {
        discount: 2,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            is: |d| {
                d.is_digimon_card()
                    && d.printed_level().equal_to(3)
                    && (query::ASSEMBLY_NAVI.matches(&d)
                        || query::ASSEMBLY_SYSTEM.matches(&d)
                        || query::ASSEMBLY_CODE.matches(&d))
            },
            count: 1,
            level: None,
        }]),
    }),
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
        number: "T538-037-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-037-HOST",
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
        number: "T538-037-DELETE",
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
            let choice = if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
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
        assert!(e.refusals().is_empty(), "{:?}", e.refusals());
    }

    static AID: CardDef = CardDef {
        number: "T538-037-AID",
        name: "ウェザーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        form: Form::AppStandard,
        attribute: Attribute::Navi,
        traits: &[TypeTrait::SEVEN_CODE],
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
    static SUP: CardDef = CardDef {
        number: "T538-037-SUP",
        name: "ロケットモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        form: Form::AppStandard,
        attribute: Attribute::Navi,
        traits: &[TypeTrait::SEVEN_CODE],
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
    static SPA: CardDef = CardDef {
        number: "T538-037-SPA",
        name: "ニュースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        form: Form::AppStandard,
        attribute: Attribute::Navi,
        traits: &[TypeTrait::SEVEN_CODE],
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
    static NO_LINK: CardDef = CardDef {
        number: "T538-037-NOLINK",
        name: "No Link",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        form: Form::AppStandard,
        traits: &[TypeTrait::SEVEN_CODE],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T538-037-EVO",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        effects: &[Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &FILL, &HOST, &DELETE, &AID, &SUP, &SPA, &NO_LINK, &EVOLUTION,
        ])
    }
    #[test]
    fn all_six_app_fusion_pairs_work_after_actual_link_and_link_one_source_for_free() {
        let r = registry();
        for seat in 0..2 {
            for top in [&AID, &SUP, &SPA] {
                for link in [&AID, &SUP, &SPA] {
                    if top.number == link.number {
                        continue;
                    }
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![Instance::new(1, vec![top.number.into()])];
                    g.players[seat].hand = vec![link.number.into(), CARD.number.into()];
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
                    let action = crate::legal_actions(e.game(),&r).expect("legal actions").into_iter()
                        .find(|a|matches!(a,Action::AppFusion{player,hand_idx:0,target:1,..}if *player==seat))
                        .expect("the actual linked pair offers App Fusion");
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, true);
                    assert_eq!(e.committed().memory, if seat == 0 { 9 } else { -9 });
                    let host = &e.committed().players[seat].battle[0];
                    assert_eq!(host.stack_top().map(String::as_str), Some(CARD.number));
                    assert_eq!(host.links().get(0).map(String::as_str), Some(top.number));
                    assert_eq!(
                        host.stack(),
                        vec![link.number.to_string(), CARD.number.to_string()]
                    );
                    assert_eq!(e.committed().players[seat].deck.len(), 11);
                }
            }
        }
    }
    #[test]
    fn normal_any_color_standard_evolution_and_assembly_use_real_under_link_sources() {
        let r = registry();
        for seat in 0..2 {
            for assembly in [false, true] {
                for has_link in [false, true] {
                    let mut g = setup(seat);
                    let source = if has_link { AID.number } else { NO_LINK.number };
                    g.players[seat].hand = vec![CARD.number.into()];
                    if assembly {
                        g.players[seat].trash = vec![source.into()];
                    } else {
                        g.players[seat].battle = vec![Instance::new(1, vec![source.into()])];
                    }
                    let mut e = Engine::new(g, &r);
                    let a = if assembly {
                        Action::Assembly {
                            player: seat,
                            hand_idx: 0,
                            trash_indices: vec![],
                        }
                    } else {
                        Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }
                    };
                    let step = input(&mut e, &r, Ok(a));
                    finish(&mut e, &r, step, true);
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 {
                            if assembly { 7 } else { 8 }
                        } else if assembly {
                            -7
                        } else {
                            -8
                        }
                    );
                    let host = &e.committed().players[seat].battle[0];
                    assert_eq!(host.links().len(), usize::from(has_link));
                    assert_eq!(host.stack().len(), if has_link { 1 } else { 2 });
                }
            }
        }
    }

    #[test]
    fn linking_can_battle_and_decline_without_suspending_the_host() {
        let r = registry();
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![AID.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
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
                finish(&mut e, &r, step, accept);
                assert_eq!(
                    e.committed().players[1 - seat].battle.len(),
                    usize::from(!accept)
                );
                assert!(!e.committed().players[seat].battle[0].suspended);
                assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 6000);
            }
        }
    }
    #[test]
    fn printed_top_blocker_pays_suspension_and_retargets_but_under_role_does_not_block() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST]);
        for seat in 0..2 {
            for top in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    if top {
                        vec![CARD.number.into()]
                    } else {
                        vec![CARD.number.into(), HOST.number.into()]
                    },
                )];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                if top {
                    assert_eq!(step, StepResult::AwaitDecision);
                    let d = e.decision().expect("actual block window");
                    assert_eq!(d.chooser, seat);
                    assert_eq!(d.prompt.intent, PickIntent::Block);
                    assert_eq!(answer(&mut e, &r, Answer::Iids(vec![1])), StepResult::Idle);
                } else {
                    assert_eq!(step, StepResult::Idle);
                }
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if top { 5 } else { 4 }
                );
                assert_eq!(
                    e.committed().players[seat].battle[0].suspended,
                    top,
                    "actual blocking paid suspension"
                );
                assert_eq!(
                    e.events()
                        .iter()
                        .any(|ev| matches!(ev, ClientEvent::Blocked { .. })),
                    top,
                    "the battle really retargeted to the blocker"
                );
            }
        }
    }

    #[test]
    fn printed_detach_pays_the_actual_link_for_opponent_effects_but_not_own_effects() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &AID, &DELETE]);
        for seat in 0..2 {
            for own in [false, true] {
                let actor = if own { seat } else { 1 - seat };
                let mut g = setup(actor);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]).with_links(vec![AID.number.into()]),
                ];
                g.players[actor]
                    .battle
                    .push(Instance::new(20, vec![DELETE.number.into()]));
                let mut e = Engine::new(g, &r);
                let mut step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                for _ in 0..12 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("actual detach cost");
                    assert_eq!(d.chooser, seat);
                    let requested = crate::card_test_choices::first_complete_selection(&d.kind);
                    step = answer(&mut e, &r, requested);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1),
                    !own
                );
                assert_eq!(e.events().iter().any(|event|matches!(event,ClientEvent::EffectActivated{prevent_kw:Some(kw),..} if kw=="Detach")),!own);
                if !own {
                    assert!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .expect("surviving host")
                            .links()
                            .is_empty()
                    );
                    assert!(
                        e.committed().players[seat]
                            .trash
                            .iter()
                            .any(|c| c.as_str() == AID.number)
                    );
                }
            }
        }
    }
}
