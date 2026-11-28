//! BT26-019 Mailmon / メールモン — digimon; blue; Lv.3; DP 4000; play cost 4.
//! Form: 並/アプモン; Attribute: ソーシャル; Traits: メール / セブンコード.
//! Digivolve: [{"colors": ["blue"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0
//! ＜Detach ([Seven Code] trait)＞ (When this Digimon would leave the battle area other than by your effects, by trashing 1 of its specified link cards, it doesn't leave.)[When Attacking] If your hand has 7 or fewer cards, ＜Draw 1＞.
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3 (Plug this card from the hand or battle area sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「アプモン」を持つLv.2:コスト0
//! ≪分離《特徴「セブンコード」》≫（このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの指定のリンクカード1枚を破棄することで、離れない）【アタック時】自分の手札が7枚以下なら、≪1ドロー≫。
//! [リンクDP] DP+3000
//! [リンク条件] 〈リンク〉特徴「アプモン」:コスト3（手札/バトルエリアから、このカードをバトルエリアの指定のデジモンに横向きで差し込む）
//! [リンク中効果] 【リンク時】相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「APP獸」特徵Lv.2:消耗值0《分離《「七代碼」特徵》》（此數碼寶貝因我方效果以外的原因離開戰鬥區時，廢除1張此數碼寶貝指定的連線卡片，即不會離開）【攻擊時】若我方手牌在7張卡片以下，《1抽》。
//! DP+3000〈連線〉特徵「APP獸」：消耗值3（從手牌/戰鬥區，將這張卡片以橫向插入戰鬥區指定的數碼寶貝）【連線時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“应用兽”特征的Lv.2：费用0
//! 《分离《特征“七代码”》》（当此数码宝贝因我方效果以外的方式将要离开战斗区时，可丢弃此数码宝贝的1张指定的链接卡牌，并使此数码宝贝不会离开）
//! 【攻击时】若我方持有的手牌不多于7张，则《抽1张卡》。
//! [链接DP] DP+3000
//! [链接条件] 〈链接〉特征“应用兽”：费用3（从手牌/战斗区中，将此卡牌以横向状态插入战斗区中指定的数码宝贝中）
//! [链接中效果] 【链接时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_019 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_019::*;
fn linked(ctx: &Ctx) -> RunResult {
    let candidates = ctx
        .game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    Ok(ctx
        .pick_from_iids_prompt(candidates, 1, 1, &TARGET)?
        .first()
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Restrict {
                iid: iid.clone(),
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-019",
    name: "メールモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::AppStandard,
    attribute: Attribute::Social,
    traits: &[TypeTrait::MAIL, TypeTrait::SEVEN_CODE],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If your hand has 7 or fewer cards, ＜Draw 1＞.",
                "【アタック時】自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】若我方持有的手牌不多于7张，则《抽1张卡》。",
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
                "[When Linking] 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【リンク時】相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【連線時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【链接时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(if ctx.game.hand_len(ctx.controller) <= 7 {
                        Outcome::Sequence(vec![Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        }])
                    } else {
                        Outcome::Nothing
                    })
                },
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
        number: "T538-019-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-019-HOST",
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
        number: "T538-019-DELETE",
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
            } else if !accept && matches!(d.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    d.kind,
                    DecisionKind::ChooseCards {
                        allow_none: true,
                        ..
                    }
                )
            {
                Answer::Indices(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(
            e.refusals()
                .iter()
                .all(|r| r.iid == Some(1) && r.reason == FailReason::Prevented),
            "{:?}",
            e.refusals()
        );
    }

    static APP: CardDef = CardDef {
        number: "T538-019-APP",
        name: "App host",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        form: Form::AppStandard,
        ..CardDef::EMPTY
    };
    static CODE: CardDef = CardDef {
        number: "T538-019-CODE",
        name: "Code",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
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
    static TAMER: CardDef = CardDef {
        number: "T538-019-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    #[test]
    fn top_attack_draw_checks_hand_limit() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &APP, &CODE, &TAMER]);
        for seat in 0..2 {
            for hand in [7, 8] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[seat].hand = vec![FILL.number.into(); hand];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(e.committed().players[seat].hand.len(), 8);
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    if hand == 7 { 11 } else { 12 }
                );
            }
        }
    }
    #[test]
    fn actual_link_pays_three_adds_dp_and_locks_a_digimon_or_tamer() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &APP, &CODE, &TAMER]);
        for seat in 0..2 {
            for tamer in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![APP.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(
                    20,
                    vec![if tamer { TAMER.number } else { HOST.number }.into()],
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
                assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 12000);
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .links()
                        .get(0)
                        .map(String::as_str),
                    Some(CARD.number)
                );
                let b = CardBoard::test_full(e.game(), seat);
                assert!(b.restricted(&r, &b.test_reference(20), Restriction::Suspend));
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, true);
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, true);
                let b = CardBoard::test_full(e.game(), seat);
                assert!(!b.restricted(&r, &b.test_reference(20), Restriction::Suspend));
            }
        }
    }
    #[test]
    fn detach_consumes_a_real_link_added_by_public_action_to_stop_opponent_deletion() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &APP, &CODE, &TAMER]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[seat].hand = vec![CODE.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![DELETE.number.into()])];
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
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, true);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                finish(&mut e, &r, step, accept);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1),
                    accept
                );
                assert!(
                    e.committed().players[seat]
                        .trash
                        .iter()
                        .any(|c| c.as_str() == CODE.number)
                );
                if accept {
                    assert_eq!(e.committed().players[seat].battle[0].links().len(), 0);
                    assert_eq!(
                        e.refusals(),
                        &[Refusal {
                            iid: Some(1),
                            reason: FailReason::Prevented
                        }]
                    );
                } else {
                    assert!(e.refusals().is_empty());
                }
            }
        }
    }
    static TRY_SUSPEND: CardDef = CardDef {
        number: "T538-019-TRY-SUSPEND",
        name: "Suspend partner",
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
                    Ok(Outcome::Sequence(vec![Op::Suspend {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_link_suspend_lock_refuses_the_opponent_effect_until_its_turn_end() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &APP, &TRY_SUSPEND]);
        for seat in 0..2 {
            let opp = 1 - seat;
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![APP.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[opp].battle = vec![
                Instance::new(20, vec![HOST.number.into()]),
                Instance::new(21, vec![TRY_SUSPEND.number.into()]),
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
            finish(&mut e, &r, step, true);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, false);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 21 }));
            assert_eq!(step, StepResult::Idle);
            assert!(
                !e.committed().players[opp]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .expect("locked target")
                    .suspended
            );
            for _ in 0..2 {
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, false);
            }
            assert_eq!(
                input(&mut e, &r, Ok(Action::ActivateMain { iid: 21 })),
                StepResult::Idle
            );
            assert!(
                e.committed().players[opp]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .expect("expired target")
                    .suspended
            );
        }
    }
}
