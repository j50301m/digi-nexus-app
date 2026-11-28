//! BT26-084 Copipemon / コピペモン — digimon; white; Lv.3; DP 4000; play cost 4.
//! Form: 並/アプモン; Attribute: システム; Traits: コピペ / セブンコード.
//! Digivolve: [{"colors": ["purple"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0
//! ＜Detach ([Seven Code] trait)＞ (When this Digimon would leave the battle area other than by your effects, by trashing 1 of its specified link cards, it doesn't leave.)[Your Turn] [Once Per Turn] When this Digimon gets linked, reveal the top 3 cards of your deck. You may play or use 1 [Seven Code] trait card among them with the cost reduced by 3. Return the rest to the top or bottom of the deck.
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3 (Plug this card from the hand or battle area sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] You may link 1 non-white level 4 or lower [System] or [Seven Code] trait card from your trash to this Digimon without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「アプモン」を持つLv.2:コスト0
//! ≪分離《特徴「セブンコード」》≫（このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの指定のリンクカード1枚を破棄することで、離れない）【自分のターン】[ターン1回]このデジモンがリンクしたとき、自分のデッキの上から3枚オープンする。その中の特徴「セブンコード」を持つカード1枚を支払うコスト-3で登場/使用できる。残りはデッキの上か下だけに戻す。
//! [リンクDP] DP+3000
//! [リンク条件] 〈リンク〉特徴「アプモン」:コスト3（手札/バトルエリアから、このカードをバトルエリアの指定のデジモンに横向きで差し込む）
//! [リンク中効果] 【リンク時】自分のトラッシュから、白以外の特徴「システム」/「セブンコード」を持つLv.4以下のカード1枚をこのデジモンにコストを支払わずリンクできる。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「APP獸」特徵Lv.2:消耗值0《分離《「七代碼」特徵》》（此數碼寶貝因我方效果以外的原因離開戰鬥區時，廢除1張此數碼寶貝指定的連線卡片，即不會離開）【我方回合】［每回合1次］此數碼寶貝連線時，從我方卡組最上面翻開3張卡片。其中1張擁有「七代碼」特徵的卡片耗費消耗值-3即可登場/使用。其餘卡片只放回卡組上面或下面。
//! DP+3000〈連線〉特徵「APP獸」：消耗值3（從手牌/戰鬥區，將這張卡片以橫向插入戰鬥區指定的數碼寶貝）【連線時】從我方廢卡區中，1張白色以外擁有「系統」/「七代碼」特徵Lv.4以下的卡片不需耗費消耗值即可與此數碼寶貝連線。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“应用兽”特征的Lv.2：费用0
//! 《分离《特征“七代码”》》（当此数码宝贝因我方效果以外的方式将要离开战斗区时，可丢弃此数码宝贝的1张指定的链接卡牌，并使此数码宝贝不会离开）
//! 【我方的回合】[每回合1次]当此数码宝贝进行链接时，翻开我方卡组最上方的3张卡牌。可以以需支付的费用-3登场/使用其中1张拥有“七代码”特征的卡牌。剩余的卡牌仅放回到卡组最上方或最下方。
//! 〈链接〉特征“应用兽”：费用3（从手牌/战斗区中，将此卡牌以横向状态插入战斗区中指定的数码宝贝中）
//! 【DP+3000】
//! 【链接时】可以从我方的废弃区中，不支付费用将1张拥有“系统”/“七代码”特征且等级不高于Lv.4的白色以外的卡牌与此数码宝贝链接。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7125, Q7126, Q7127, Q7128.
use crate::card_query::catalog::bt26_084 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_084::*;
fn route(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let rest = if ctx.pick_mode_prompt(&[&TOP, &BOTTOM], &RETURN)? == 0 {
        RevealRemainder::DeckTop
    } else {
        RevealRemainder::DeckBottom
    };
    Ok(Outcome::Sequence(vec![Op::RouteRevealed {
        batch,
        routes: vec![],
        rest,
    }]))
}
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let picks = pick_cards_from_revealed_where(
                ctx,
                &cards,
                |d| {
                    query::CODE.matches(d)
                        && (d.is_digimon_card()
                            || d.is_tamer_card()
                            || (d.is_option_card()
                                && ctx.revealed_option_usable_free(ctx.controller, d)))
                },
                0,
                1,
                &PLAY,
            )?;
            let Some(offset) = picks.first().copied() else {
                return route(ctx, batch);
            };
            let option = cards
                .iter()
                .find(|r| r.offset == offset)
                .is_some_and(|d| d.is_option_card());
            let op = if option {
                Op::UseOptionFree {
                    player: ctx.controller,
                    source: OptionUseSource::Revealed {
                        batch: batch.clone(),
                        offset,
                    },
                    payment: Payment::PrintedCost { discount: 3 },
                    used_to_security: false,
                    waive_color: false,
                }
            } else {
                Op::PlayRevealedCardWithPayment {
                    batch: batch.clone(),
                    offset,
                    payment: Payment::PrintedCost { discount: 3 },
                    trigger_on_play: true,
                    enters_suspended: false,
                }
            };
            Ok(Outcome::then_sequence(vec![op], move |ctx, _| {
                route(ctx, batch)
            }))
        },
    ))
}
fn linked(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let sources = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, id)| {
            ctx.registry.get(id).is_some_and(|d| {
                !d.has_color(Color::White)
                    && d.printed_level().at_most(4)
                    && (query::SYSTEM.matches(&d) || query::LINK_CODE.matches(&d))
            }) && ctx.link_condition_ok(id, ctx.controller, &host)
        })
        .map(|(i, _)| LinkCandidate::Trash(i))
        .collect::<Vec<_>>();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK, |ctx| {
        let selected =
            ctx.choose_link_sources_prompt(Some(host.clone()), &sources, (1, 1), &LINK)?;
        Ok(selected
            .first()
            .and_then(|(_, source)| match source {
                LinkCardSource::Trash(index) => Some(LinkPlacement::Trash {
                    host,
                    index: *index,
                }),
                _ => None,
            })
            .map_or(Outcome::Nothing, |placement| {
                ops_or_nothing(
                    Simultaneous::LinkWithoutPaying {
                        placements: vec![placement],
                    }
                    .into_ops(),
                )
            }))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-084",
    name: "コピペモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::AppStandard,
    attribute: Attribute::System,
    traits: &[TypeTrait::COPY_PASTE, TypeTrait::SEVEN_CODE],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
            id: "detach",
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
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, reveal the top 3 cards of your deck. You may play or use 1 [Seven Code] trait card among them with the cost reduced by 3. Return the rest to the top or bottom of the deck.",
                "【自分のターン】[ターン1回]このデジモンがリンクしたとき、自分のデッキの上から3枚オープンする。その中の特徴「セブンコード」を持つカード1枚を支払うコスト-3で登場/使用できる。残りはデッキの上か下だけに戻す。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，從我方卡組最上面翻開3張卡片。其中1張擁有「七代碼」特徵的卡片耗費消耗值-3即可登場/使用。其餘卡片只放回卡組上面或下面。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，翻开我方卡组最上方的3张卡牌。可以以需支付的费用-3登场/使用其中1张拥有“七代码”特征的卡牌。剩余的卡牌仅放回到卡组最上方或最下方。",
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
                "[When Linking] You may link 1 non-white level 4 or lower [System] or [Seven Code] trait card from your trash to this Digimon without paying the cost.",
                "【リンク時】自分のトラッシュから、白以外の特徴「システム」/「セブンコード」を持つLv.4以下のカード1枚をこのデジモンにコストを支払わずリンクできる。",
                "【連線時】從我方廢卡區中，1張白色以外擁有「系統」/「七代碼」特徵Lv.4以下的卡片不需耗費消耗值即可與此數碼寶貝連線。",
                "【链接时】可以从我方的废弃区中，不支付费用将1张拥有“系统”/“七代码”特征且等级不高于Lv.4的白色以外的卡牌与此数码宝贝链接。",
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
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::Linked{members} if members.iter().any(|m|Some(m.host.clone())==ctx.self_iid)),
                )),
                run: |ctx| reveal(ctx),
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
    properties: &[Property::Detach {
        trait_: &query::DETACH,
    }],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(n: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number: n,
            name: n,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-084-FILL", 3, 1000)
    };
    static LINK: CardDef = CardDef {
        number: "T539-084-LINK",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        form: Form::AppStandard,
        traits: &[TypeTrait::SEVEN_CODE],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 3,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 3000,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static HIT: CardDef = CardDef {
        traits: &[TypeTrait::SEVEN_CODE],
        play_cost: CardNumber::new(5),
        ..body("T539-084-HIT", 3, 3000)
    };
    static OPTION: CardDef = CardDef {
        number: "T539-084-OPTION",
        card_type: CardType::Option,
        colors: &[Color::White],
        traits: &[TypeTrait::SEVEN_CODE],
        play_cost: CardNumber::new(5),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static LINKRED: CardDef = CardDef {
        number: "T539-084-LINKRED",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::AppStandard,
        traits: &[TypeTrait::SEVEN_CODE],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 3,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 3000,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        ..body("T539-084-OTHER", 3, 3000)
    };
    static HOST: CardDef = CardDef {
        form: Form::AppStandard,
        ..body("T539-084-HOST", 4, 7000)
    };
    static DELETE: CardDef = CardDef {
        number: "T539-084-DELETE",
        card_type: CardType::Tamer,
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
    static SEC: CardDef = CardDef {
        number: "T539-084-SEC",
        card_type: CardType::Tamer,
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
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        g
    }
    fn finish<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        bottom: bool,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if !accept
                && d.prompt.cause_deletion.is_some()
                && matches!(d.kind.selection_kind(), DecisionKind::ChooseCards { .. })
            {
                Answer::Indices(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if d.prompt.label.as_ref() == Some(RETURN.text()) {
                Answer::Number(i32::from(bottom))
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &d.kind
            {
                let ids = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(constraints.complete_order(&ids, &ids).unwrap())
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn host_link_plays_or_uses_one_revealed_card_at_minus_three_before_returning_the_held_remainder()
     {
        let r = Registry::new(vec![&CARD, &FILL, &LINK, &HIT, &OPTION, &OTHER, &SEC]);
        for seat in 0..2 {
            for option in [false, true] {
                for bottom in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    g.players[seat].hand = vec![LINK.number.into()];
                    g.players[seat].deck = vec![
                        OTHER.number.into(),
                        OTHER.number.into(),
                        FILL.number.into(),
                        if option { OPTION.number } else { HIT.number }.into(),
                        FILL.number.into(),
                    ];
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
                    finish(&mut e, &r, step, bottom, true);
                    assert_eq!(e.committed().memory, if seat == 0 { 5 } else { -5 });
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.stack_top().is_some_and(|c| c == HIT.number)),
                        !option
                    );
                    if option {
                        assert_eq!(
                            e.committed().players[seat].hand,
                            vec![OTHER.number.to_owned()]
                        );
                        assert!(
                            e.committed().players[seat]
                                .trash
                                .iter()
                                .any(|c| c.as_str() == OPTION.number)
                        );
                    }
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        if option { 3 } else { 4 }
                    );
                }
            }
        }
    }
    #[test]
    fn linking_this_card_can_free_link_only_non_white_qualified_trash_cards_with_a_real_link_condition()
     {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &LINK, &LINKRED, &HIT, &SEC]);
        for seat in 0..2 {
            for n in [LINKRED.number, LINK.number, HIT.number] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash = vec![n.into()];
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
                finish(&mut e, &r, step, false, true);
                assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .links()
                        .iter()
                        .any(|c| c.as_str() == LINKRED.number),
                    n == LINKRED.number
                );
            }
        }
    }
    #[test]
    fn detach_keeps_opponent_effect_deletion_out_but_does_not_prevent_own_effects() {
        let r = Registry::new(vec![&CARD, &FILL, &LINK, &DELETE, &SEC]);
        for seat in 0..2 {
            for own in [false, true] {
                let actor = if own { seat } else { 1 - seat };
                let mut g = setup(actor);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]).with_links(vec![LINK.number.into()]),
                ];
                g.players[actor]
                    .battle
                    .push(Instance::new(20, vec![DELETE.number.into()]));
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                finish(&mut e, &r, step, false, true);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1),
                    !own
                );
            }
        }
    }
}
