//! BT26-028 Medicmon / メディックモン — digimon; yellow; Lv.4; DP 5000; play cost 5.
//! Form: 超/アプモン; Attribute: ライフ; Traits: メディカル / セブンコード.
//! Digivolve: [{"colors": ["yellow"], "cost": 2, "level": 3}, {"colors": [], "cost": 2, "level": null}].
//! effect (en): [Special Digivolution Condition] [App Fusion] [Aidmon] & [Supplemon] & [Spamon]: Cost 0
//! ＜Barrier＞ ＜Detach ([Seven Code] trait)＞ (When this Digimon would leave the battle area other than by your effects, by trashing 1 of its specified link cards, it doesn't leave.)[On Play] [When Digivolving] You may link 1 level 3 Digimon card with the [Life], [System] or [Seven Code] trait from this Digimon's digivolution cards to this Digimon without paying the cost.
//! [Special Play Condition] Assembly -2: Lv.3 [Life]/[System]/[Seven Code] trait Digimon card
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3 (Plug this card from the hand or battle area sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] Until your opponent's turn ends, 1 of their Digimon can't activate [When Digivolving] effects and gets -3000 DP.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔アプ合体〕「エイドモン」＆「サプリモン」＆「スパモン」:コスト0
//! ≪防壁≫≪分離《特徴「セブンコード」》≫（このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの指定のリンクカード1枚を破棄することで、離れない）【登場時】【進化時】このデジモンの進化元から、特徴「ライフ」/「システム」/「セブンコード」を持つLv.3のデジモンカード1枚をこのデジモンにコストを支払わずリンクできる。
//! [特殊登場] アセンブリ-2:特徴「ライフ」/「システム」/「セブンコード」を持つLv.3のデジモンカード
//! [リンクDP] DP+3000
//! [リンク条件] 〈リンク〉特徴「アプモン」:コスト3（手札/バトルエリアから、このカードをバトルエリアの指定のデジモンに横向きで差し込む）
//! [リンク中効果] 【リンク時】相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、DP-3000。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔APP合體〕「エイドモン」＆「サプリモン」＆「スパモン」:消耗值0《壁壘》《分離《「七代碼」特徵》》（此數碼寶貝因我方效果以外的原因離開戰鬥區時，廢除1張此數碼寶貝指定的連線卡片，即不會離開）【登場時】【進化時】從此數碼寶貝的進化元中，1張擁有「生活」/「系統」/「七代碼」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。集結-2:擁有「生活」/「系統」/「七代碼」特徵Lv.3的數碼寶貝卡
//! DP+3000〈連線〉特徵「APP獸」：消耗值3（從手牌/戰鬥區，將這張卡片以橫向插入戰鬥區指定的數碼寶貝）【連線時】在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果、DP-3000。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔应用合体〕“救护兽”&“补药兽”&“水疗兽”：费用0
//! 《屏障》《分离《特征“七代码”》》（当此数码宝贝因我方效果以外的方式将要离开战斗区时，可丢弃此数码宝贝的1张指定的链接卡牌，并使此数码宝贝不会离开）
//! 【登场时】【进化时】可以从此数码宝贝的进化源中，不支付费用将1张拥有“生活”/“系统”/“七代码”特征的Lv.3数码宝贝卡牌与此数码宝贝链接。
//! 【组装-2：拥有“生活”/“系统”/“七代码”特征的Lv.3数码宝贝卡牌】
//! 〈链接〉特征“应用兽”：费用3（从手牌/战斗区中，将此卡牌以横向状态插入战斗区中指定的数码宝贝中）
//! 【DP+3000】
//! 【链接时】直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果，且其DP-3000。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q6987, Q6988, Q6989, Q6990, Q6991, Q6992, Q6993, Q7207.
use crate::card_query::catalog::bt26_028 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_028::*;
fn link(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let candidates = ctx.game.instance(&host).map_or(vec![], |i| {
        i.under_cards_with_ids(ctx.registry)
            .filter(|(_, id, d)| {
                d.is_digimon_card()
                    && d.printed_level().equal_to(3)
                    && (query::LIFE.matches(d)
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
fn linked(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![
                Op::Restrict {
                    iid: iid.clone(),
                    restriction: Restriction::WhenDigivolvingEffects,
                    duration: until_their_turn_end(ctx),
                },
                Op::ModifyDp {
                    iid,
                    delta: -3000,
                    duration: until_their_turn_end(ctx),
                },
            ])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-028",
    name: "メディックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::AppSuper,
    attribute: Attribute::Life,
    traits: &[TypeTrait::MEDICAL, TypeTrait::SEVEN_CODE],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
                "＜Barrier＞ ＜Detach ([Seven Code] trait)＞ (When this Digimon would leave the battle area other than by your effects, by trashing 1 of its specified link cards, it doesn't leave.)",
                "≪防壁≫≪分離《特徴「セブンコード」》≫（このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの指定のリンクカード1枚を破棄することで、離れない）",
                "《壁壘》《分離《「七代碼」特徵》》（此數碼寶貝因我方效果以外的原因離開戰鬥區時，廢除1張此數碼寶貝指定的連線卡片，即不會離開）",
                "《屏障》《分离《特征“七代码”》》（当此数码宝贝因我方效果以外的方式将要离开战斗区时，可丢弃此数码宝贝的1张指定的链接卡牌，并使此数码宝贝不会离开）",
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
                "[On Play] [When Digivolving] You may link 1 level 3 Digimon card with the [Life], [System] or [Seven Code] trait from this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【登場時】【進化時】このデジモンの進化元から、特徴「ライフ」/「システム」/「セブンコード」を持つLv.3のデジモンカード1枚をこのデジモンにコストを支払わずリンクできる。",
                "【登場時】【進化時】從此數碼寶貝的進化元中，1張擁有「生活」/「系統」/「七代碼」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【登场时】【进化时】可以从此数码宝贝的进化源中，不支付费用将1张拥有“生活”/“系统”/“七代码”特征的Lv.3数码宝贝卡牌与此数码宝贝链接。",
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
                "[When Linking] Until your opponent's turn ends, 1 of their Digimon can't activate [When Digivolving] effects and gets -3000 DP.",
                "【リンク時】相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、DP-3000。",
                "【連線時】在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果、DP-3000。",
                "【链接时】直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果，且其DP-3000。",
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
                run: |ctx| linked(ctx),
            },
        ),
    ],
    properties: &[
        Property::Barrier,
        Property::Detach {
            trait_: &query::DETACH,
        },
    ],
    app_fusion: &[
        AppFusionReq {
            from_name: "エイドモン",
            link_card: "サプリモン",
            cost: 0,
        },
        AppFusionReq {
            from_name: "エイドモン",
            link_card: "スパモン",
            cost: 0,
        },
        AppFusionReq {
            from_name: "サプリモン",
            link_card: "エイドモン",
            cost: 0,
        },
        AppFusionReq {
            from_name: "サプリモン",
            link_card: "スパモン",
            cost: 0,
        },
        AppFusionReq {
            from_name: "スパモン",
            link_card: "エイドモン",
            cost: 0,
        },
        AppFusionReq {
            from_name: "スパモン",
            link_card: "サプリモン",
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
                    && (query::ASSEMBLY_LIFE.matches(&d)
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
        number: "T538-028-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-028-HOST",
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
        number: "T538-028-DELETE",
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
            let choice = if d.prompt.intent == PickIntent::Block {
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
        number: "T538-028-AID",
        name: "エイドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        form: Form::AppStandard,
        attribute: Attribute::Life,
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
        number: "T538-028-SUP",
        name: "サプリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        form: Form::AppStandard,
        attribute: Attribute::Life,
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
        number: "T538-028-SPA",
        name: "スパモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        form: Form::AppStandard,
        attribute: Attribute::Life,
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
        number: "T538-028-NOLINK",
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
        number: "T538-028-EVO",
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
    fn linked_dp_lock_blocks_digivolution_effect_without_spending_the_attack_use() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![AID.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
            g.players[1 - seat].hand = vec![EVOLUTION.number.into()];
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
            assert_eq!(crate::effective_dp(e.game(), &r, 20), 6000);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 6000);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            let hand = e.committed().players[1 - seat].hand.len();
            let step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: 1 - seat,
                    hand_idx: 0,
                    target: 20,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[1 - seat].hand.len(), hand);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[1 - seat].hand.len(), hand + 1);
        }
    }
    static BIG_BATTLE: CardDef = CardDef {
        number: "T538-028-BIG-BATTLE",
        name: "Larger opponent",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        ..CardDef::EMPTY
    };
    #[test]
    fn q7207_actual_battle_can_pay_barrier_then_detach_and_decline_both() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &AID, &BIG_BATTLE]);
        for seat in 0..2 {
            for pay in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]).with_links(vec![AID.number.into()]),
                ];
                g.players[1 - seat].battle =
                    vec![Instance::new(20, vec![BIG_BATTLE.number.into()]).with_suspended(true)];
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Digimon(20),
                    }),
                );
                let mut barrier_selected = false;
                for _ in 0..16 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("actual battle prevention window");
                    assert_eq!(d.chooser, seat);
                    let requested = match d.kind.selection_kind() {
                        DecisionKind::ChooseReaction { options } => {
                            if !pay {
                                Answer::Number(options.len() as i32)
                            } else {
                                let wanted = if barrier_selected {
                                    "Detach"
                                } else {
                                    "Barrier"
                                };
                                let selected=options.iter().position(|o|matches!(&o.label,ReactionLabel::Keyword(kw) if kw==wanted)).expect("the printed keyword is actually offered");
                                if wanted == "Barrier" {
                                    barrier_selected = true;
                                }
                                Answer::Number(selected as i32)
                            }
                        }
                        _ => crate::card_test_choices::first_complete_selection(&d.kind),
                    };
                    step = answer(&mut e, &r, requested);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1),
                    pay
                );
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if pay { 4 } else { 5 }
                );
                for keyword in ["Barrier", "Detach"] {
                    assert_eq!(e.events().iter().any(|ev|matches!(ev,ClientEvent::EffectActivated{prevent_kw:Some(kw),..} if kw==keyword)),pay,"Q7207: both actual costs can resolve in the same battle window");
                }
                if pay {
                    assert!(e.committed().players[seat].battle[0].links().is_empty());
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
