//! BT26-007 Swipemon / スワイプモン — digi-egg; white; Lv.2; DP None; play cost None.
//! Form: アプモン; Attribute: ナビ; Traits: スワイプ.
//! Digivolve: [].
//! effect (en): none
//! inherited_effect (en): [When Attacking] [Once Per Turn] You may link 1 [Seven Code] trait Digimon card from your hand or this Digimon's digivolution cards to this Digimon with the cost reduced by 2.
//! security_effect (en): none
//! effect (ja): none
//! inherited_effect (ja): 【アタック時】[ターン1回]自分の手札かこのデジモンの進化元から、特徴「セブンコード」を持つデジモンカード1枚をこのデジモンに支払うコスト-2でリンクできる。
//! security_effect (ja): none
//! effect (zh-Hant): -
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］從我方手牌中或從此數碼寶貝的進化元中，1張擁有「七代碼」特徵的數碼寶貝卡耗費消耗值-2即可與此數碼寶貝連線。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): none
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]可以从我方手牌中或此数码宝贝的进化源中，将1张拥有“七代码”特征的数码宝贝卡牌以需支付的费用-2与此数码宝贝链接。
//! security_effect (zh-Hans): none
//! Q&A: Q6962.
use crate::card_query::catalog::bt26_007::SEVEN_CODE;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_007::{GATE, PICK};
fn link(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut candidates = vec![];
    for (i, id) in ctx.game.own_hand().iter().enumerate() {
        if ctx
            .registry
            .get(id)
            .is_some_and(|d| d.is_digimon_card() && SEVEN_CODE.matches(&d))
            && ctx.link_condition_ok(id, ctx.controller, &host)
        {
            candidates.push(LinkCandidate::Hand(i));
        }
    }
    if let Some(inst) = ctx.game.instance(&host) {
        for (i, id, d) in inst.under_cards_with_ids(ctx.registry) {
            if d.is_digimon_card()
                && SEVEN_CODE.matches(&d)
                && ctx.link_condition_ok(&id.to_string(), ctx.controller, &host)
            {
                candidates.push(LinkCandidate::OwnStack(i));
            }
        }
    }
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        Ok(ctx
            .choose_link_sources_prompt(Some(host.clone()), &candidates, (1, 1), &PICK)?
            .first()
            .map_or(Outcome::Nothing, |(_, source)| {
                Outcome::Sequence(vec![Op::LinkCard {
                    host,
                    source: source.clone(),
                    discount: 2,
                }])
            }))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "BT26-007",
    name: "スワイプモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::White],
    level: CardNumber::new(2),
    form: Form::Appmon,
    attribute: Attribute::Navi,
    traits: &[TypeTrait::SWIPE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターン1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] You may link 1 [Seven Code] trait Digimon card from your hand or this Digimon's digivolution cards to this Digimon with the cost reduced by 2.",
            "【アタック時】[ターン1回]自分の手札かこのデジモンの進化元から、特徴「セブンコード」を持つデジモンカード1枚をこのデジモンに支払うコスト-2でリンクできる。",
            "【攻擊時】［每回合1次］從我方手牌中或從此數碼寶貝的進化元中，1張擁有「七代碼」特徵的數碼寶貝卡耗費消耗值-2即可與此數碼寶貝連線。",
            "【攻击时】[每回合1次]可以从我方手牌中或此数码宝贝的进化源中，将1张拥有“七代码”特征的数码宝贝卡牌以需支付的费用-2与此数码宝贝链接。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: link,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-007-F",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-007-H",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[
            TypeTrait::GLOWING_DAWN,
            TypeTrait::BAGRA_ARMY,
            TypeTrait::TS,
        ],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T538-007-T",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::GLOWING_DAWN, TypeTrait::DATA_SQUAD],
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

    static LINK: CardDef = CardDef {
        number: "T538-007-LINK",
        name: "Link",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        traits: &[TypeTrait::SEVEN_CODE],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            name_exact: None,
            in_text: None,
            cost: 3,
        }),
        ..CardDef::EMPTY
    };
    static NO_LINK: CardDef = CardDef {
        number: "T538-007-NOLINK",
        name: "No link",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        traits: &[TypeTrait::SEVEN_CODE],
        ..CardDef::EMPTY
    };
    #[test]
    fn attack_links_hand_or_real_source_for_one_cost_and_rejects_missing_link_box() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TAMER, &LINK, &NO_LINK]);
        for seat in 0..2 {
            for under in [false, true] {
                for has_link in [false, true] {
                    for accept in [false, true] {
                        let card = if has_link {
                            LINK.number
                        } else {
                            NO_LINK.number
                        };
                        let mut g = setup(seat);
                        let mut stack = vec![CARD.number.into()];
                        if under {
                            stack.push(card.into());
                        }
                        stack.push(HOST.number.into());
                        g.players[seat].battle = vec![Instance::new(1, stack)];
                        if !under {
                            g.players[seat].hand = vec![card.into()];
                        }
                        let mut e = Engine::new(g, &r);
                        let step = input(
                            &mut e,
                            &r,
                            Ok(Action::Attack {
                                attacker: 1,
                                target: crate::AttackTargetData::Player,
                            }),
                        );
                        finish(&mut e, &r, step, accept);
                        let linked = has_link && accept;
                        let host = e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .expect("carrier");
                        assert_eq!(host.links().len(), usize::from(linked));
                        if linked {
                            assert_eq!(host.links().get(0).expect("linked card"), card);
                        }
                        assert_eq!(
                            host.stack().len().saturating_sub(1),
                            if under && !linked { 2 } else { 1 }
                        );
                        assert_eq!(
                            e.committed().players[seat].hand.len(),
                            usize::from(!under && !linked)
                        );
                        assert_eq!(
                            e.committed().memory,
                            if seat == 0 {
                                10 - i32::from(linked)
                            } else {
                                -10 + i32::from(linked)
                            }
                        );
                    }
                }
            }
        }
    }
}
