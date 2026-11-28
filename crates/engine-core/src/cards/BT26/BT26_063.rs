//! BT26-063 Tellermon / テラーモン — digimon; purple; Lv.3; DP 4000; play cost 4.
//! Form: 並/アプモン; Attribute: エンタメ; Traits: 占い / セブンコード.
//! Digivolve: [{"colors": ["purple"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0
//! ＜Detach ([Seven Code] trait)＞ (When this Digimon would leave the battle area other than by your effects, by trashing 1 of its specified link cards, it doesn't leave.)[Your Turn] [Once Per Turn] When this Digimon gets linked, reveal the top 3 cards of your deck. Add 1 card with the [Entertainment], [Open] or [Seven Code] trait among them to the hand. Return the rest to the top or bottom of the deck.
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3 (Plug this card from the hand or battle area sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] Delete 1 of your opponent's Digimon with the lowest level.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「アプモン」を持つLv.2:コスト0
//! ≪分離《特徴「セブンコード」》≫（このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの指定のリンクカード1枚を破棄することで、離れない）【自分のターン】[ターン1回]このデジモンがリンクしたとき、自分のデッキの上から3枚オープンする。その中の特徴「エンタメ」/「開放」/「セブンコード」を持つカード1枚を手札に加える。残りはデッキの上か下だけに戻す。
//! [リンクDP] DP+3000
//! [リンク条件] 〈リンク〉特徴「アプモン」:コスト3（手札/バトルエリアから、このカードをバトルエリアの指定のデジモンに横向きで差し込む）
//! [リンク中効果] 【リンク時】最もLv.の低い相手のデジモン1体を消滅させる。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「APP獸」特徵Lv.2:消耗值0《分離《「七代碼」特徵》》（此數碼寶貝因我方效果以外的原因離開戰鬥區時，廢除1張此數碼寶貝指定的連線卡片，即不會離開）【我方回合】［每回合1次］此數碼寶貝連線時，從我方卡組最上面翻開3張卡片。將其中1張擁有「娛樂」/「開放」/「七代碼」特徵的卡片加入手牌。其餘卡片只放回卡組上面或下面。
//! DP+3000〈連線〉特徵「APP獸」：消耗值3（從手牌/戰鬥區，將這張卡片以橫向插入戰鬥區指定的數碼寶貝）【連線時】消滅對方1隻Lv.最低的數碼寶貝。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“应用兽”特征的Lv.2：费用0
//! 《分离《特征“七代码”》》（当此数码宝贝因我方效果以外的方式将要离开战斗区时，可丢弃此数码宝贝的1张指定的链接卡牌，并使此数码宝贝不会离开）
//! 【我方的回合】[每回合1次]当此数码宝贝进行链接时，翻开我方卡组最上方的3张卡牌。将其中1张拥有“娱乐”/“解放”/“七代码”特征的卡牌加入手牌。剩余的卡牌仅放回到卡组最上方或最下方。
//! 〈链接〉特征“应用兽”：费用3（从手牌/战斗区中，将此卡牌以横向状态插入战斗区中指定的数码宝贝中）
//! 【DP+3000】
//! 【链接时】消灭对方1只Lv.数值最低的数码宝贝。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_063 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_063::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let picks = pick_cards_from_revealed_where(
                ctx,
                &revealed,
                |d| {
                    query::ENTERTAINMENT.matches(d)
                        || query::OPEN.matches(d)
                        || query::CODE.matches(d)
                },
                1,
                1,
                &SEARCH,
            )?;
            let rest = if ctx.pick_mode_prompt(&[&TOP, &BOTTOM], &RETURN)? == 0 {
                RevealRemainder::DeckTop
            } else {
                RevealRemainder::DeckBottom
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(picks)],
                rest,
            }]))
        },
    ))
}
fn linked(ctx: &Ctx) -> RunResult {
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    let min = CardNumber::lowest(ids.iter().map(|i| ctx.level(i)));
    if !min.exists() {
        return Ok(Outcome::Nothing);
    }
    let targets = ids
        .into_iter()
        .filter(|i| ctx.level(i).equal_to(min))
        .collect();
    Ok(ctx
        .pick_from_iids_prompt(targets, 1, 1, &DELETE)?
        .first()
        .cloned()
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-063",
    name: "テラーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::AppStandard,
    attribute: Attribute::Entertainment,
    traits: &[TypeTrait::FORTUNE_TELLING, TypeTrait::SEVEN_CODE],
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
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, reveal the top 3 cards of your deck. Add 1 card with the [Entertainment], [Open] or [Seven Code] trait among them to the hand. Return the rest to the top or bottom of the deck.",
                "【自分のターン】[ターン1回]このデジモンがリンクしたとき、自分のデッキの上から3枚オープンする。その中の特徴「エンタメ」/「開放」/「セブンコード」を持つカード1枚を手札に加える。残りはデッキの上か下だけに戻す。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，從我方卡組最上面翻開3張卡片。將其中1張擁有「娛樂」/「開放」/「七代碼」特徵的卡片加入手牌。其餘卡片只放回卡組上面或下面。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，翻开我方卡组最上方的3张卡牌。将其中1张拥有“娱乐”/“解放”/“七代码”特征的卡牌加入手牌。剩余的卡牌仅放回到卡组最上方或最下方。",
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
                "[When Linking] Delete 1 of your opponent's Digimon with the lowest level.",
                "【リンク時】最もLv.の低い相手のデジモン1体を消滅させる。",
                "【連線時】消滅對方1隻Lv.最低的數碼寶貝。",
                "【链接时】消灭对方1只Lv.数值最低的数码宝贝。",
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
        ..body("T539-063-FILL", 3, 1000)
    };
    static LINK: CardDef = CardDef {
        number: "T539-063-LINK",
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
        ..body("T539-063-HIT", 3, 3000)
    };
    static OTHER: CardDef = CardDef {
        ..body("T539-063-OTHER", 3, 3000)
    };
    static HOST: CardDef = CardDef {
        form: Form::AppStandard,
        ..body("T539-063-HOST", 4, 7000)
    };
    static LOW: CardDef = CardDef {
        ..body("T539-063-LOW", 3, 3000)
    };
    static HIGH: CardDef = CardDef {
        ..body("T539-063-HIGH", 5, 8000)
    };
    static DELETE: CardDef = CardDef {
        number: "T539-063-DELETE",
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
        number: "T539-063-SEC",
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
    fn actual_host_link_reveals_three_adds_one_and_returns_all_remaining_to_the_chosen_end_once() {
        let r = Registry::new(vec![&CARD, &FILL, &LINK, &HIT, &OTHER, &SEC]);
        for seat in 0..2 {
            for bottom in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[seat].hand = vec![LINK.number.into(), LINK.number.into()];
                g.players[seat].deck = vec![
                    FILL.number.into(),
                    FILL.number.into(),
                    OTHER.number.into(),
                    HIT.number.into(),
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
                assert!(
                    e.committed().players[seat]
                        .hand
                        .iter()
                        .any(|c| c.as_str() == HIT.number)
                );
                assert_eq!(e.committed().players[seat].deck.len(), 4);
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 7000);
                let deck = e.committed().players[seat]
                    .deck
                    .iter()
                    .map(|c| c.number().clone())
                    .collect::<Vec<_>>();
                let pos = deck.iter().position(|c| c == OTHER.number).unwrap();
                assert_eq!(pos < 2, bottom);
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
                assert_eq!(e.committed().players[seat].deck.len(), 4);
            }
        }
    }
    #[test]
    fn linking_this_card_deletes_only_one_lowest_tie_and_adds_its_link_dp() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &LOW, &HIGH, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![LOW.number.into()]),
                Instance::new(21, vec![LOW.number.into()]),
                Instance::new(22, vec![HIGH.number.into()]),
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
            finish(&mut e, &r, step, false, true);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 10000);
            assert!(
                !e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 21 || i.iid == 22)
            );
            assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
        }
    }
    #[test]
    fn detach_can_pay_a_seven_code_link_for_an_opponent_effect_but_not_own_deletion() {
        let r = Registry::new(vec![&CARD, &FILL, &LINK, &DELETE, &SEC]);
        for seat in 0..2 {
            for own in [false, true] {
                for accept in [false, true] {
                    let actor = if own { seat } else { 1 - seat };
                    let mut g = setup(actor);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into()])
                            .with_links(vec![LINK.number.into()]),
                    ];
                    g.players[actor]
                        .battle
                        .push(Instance::new(20, vec![DELETE.number.into()]));
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                    finish(&mut e, &r, step, false, accept);
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1),
                        !own && accept
                    );
                }
            }
        }
    }
}
