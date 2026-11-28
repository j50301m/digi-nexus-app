//! BT26-056 Cerberusmon: Werewolf Mode / ケルベロモン：人狼モード — digimon; black / purple; Lv.5; DP 8000; play cost absent (D).
//! Form: 完全体; Attribute: ワクチン種; Traits: 魔人型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["black", "purple"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Cerberusmon]: Cost 1[Digivolve] Lv.4 w/[TS] trait: Cost 3
//! ＜Jamming＞ ＜Reboot＞ ＜Blocker＞[On Deletion] You may play 1 level 4 or lower Digimon card with the [Titan] trait from your trash without paying the cost.(Rule) Trait: Has [Dark Animal] Type.
//! [DUAL Effect] ＜Use Req. ([TS] trait)＞ (Specified cards let you ignore color requirements.) [Main] Trash 1 card in your hand. Then, ＜De-Digivolve 3＞ 1 of your opponent's Digimon.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ケルベロモン」:コスト1〔進化〕特徴「TS」を持つLv.4:コスト3
//! ≪ジャミング≫≪再起動≫≪ブロッカー≫【消滅時】自分のトラッシュから、特徴「タイタン族」を持つLv.4以下のデジモンカード1枚をコストを支払わず登場できる。〈ルール〉特徴:タイプ「魔獣型」を持つ。
//! [デュアル効果] ≪使用条件《特徴「TS」》≫（指定のカードで色条件を無視できる）【メイン】自分の手札1枚を破棄する。その後、相手のデジモン1体を≪退化3≫。
//! [デュアルルール] ≪アーツ進化≫（使用後、破棄する代わりに自分のカードをこのカードにコストを支払わず進化できる）
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「沙路比獸」:消耗值1〔進化〕擁有「TS」特徵Lv.4:消耗值3《干擾》《再起動》《格擋》【消滅時】從我方廢卡區中，1張擁有「泰坦族」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。〈規則〉特徵:擁有「魔獸型」類型。
//! [DUAL顔色]黑[DUAL消耗値]3《使用條件《「TS」特徵》》（以指定的卡片可以無視顏色條件）【主要】廢除我方手牌1張。之後，將對方1隻數碼寶貝《退化3》。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“刻耳柏洛兽”：费用1
//! 〔进化〕拥有“TS”特征的Lv.4：费用3
//! 《干扰》《重启》《阻挡者》
//! 【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“泰坦族”特征且等级不高于Lv.4的数码宝贝卡牌。
//! <规则>特征：拥有类型“魔兽型”。
//! 选项：地狱分离
//! 《使用条件《特征“TS”》》（我方存在指定的卡牌可以无视颜色条件）
//! 【主要】丢弃我方的1张手牌。此后，将对方的1只数码宝贝《退化3》。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7059.
use crate::card_query::catalog::bt26_056 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_056::*;
static DUAL: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let n = u8::from(ctx.game.hand_len(ctx.controller) > 0);
        Ok(vec![Op::TrashFromHand {
            player: ctx.controller,
            indices: ctx.pick_cards_prompt(ctx.controller, CardZone::Hand, n, n, &HAND)?,
        }])
    },
    next: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDEVOLVE)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 3 }])
            }))
    }),
};
fn use_requirement(card: &FieldCard<'_>) -> bool {
    (card.is_digimon() || card.is_tamer()) && query::USE_TS.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-056",
    name: "ケルベロモン：人狼モード",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::WIZARD, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ケルベロモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Jamming＞ ＜Reboot＞ ＜Blocker＞",
                "≪ジャミング≫≪再起動≫≪ブロッカー≫",
                "《干擾》《再起動》《格擋》",
                "《干扰》《重启》《阻挡者》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with the [Titan] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴「タイタン族」を持つLv.4以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「泰坦族」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“泰坦族”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "dual-main",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trash 1 card in your hand. Then, ＜De-Digivolve 3＞ 1 of your opponent's Digimon.",
                "【メイン】自分の手札1枚を破棄する。その後、相手のデジモン1体を≪退化3≫。",
                "【主要】廢除我方手牌1張。之後，將對方1隻數碼寶貝《退化3》。",
                "【主要】丢弃我方的1张手牌。此后，将对方的1只数码宝贝《退化3》。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                play_one_card_from_zones_gated(
                    ctx,
                    &[Zone::Trash],
                    |d| {
                        d.is_digimon_card()
                            && d.printed_level().at_most(4)
                            && query::PLAY_TITAN.matches(&d)
                    },
                    &PLAY,
                )
            },
        },
    )],
    rule_traits: &["魔獣型"],
    properties: &[
        Property::Jamming,
        Property::Reboot,
        Property::Blocker,
        Property::ArtsDigivolve,
    ],
    use_requirement: Some(use_requirement),
    dual: Some(DualSide {
        name: "インフェルノディバイド",
        colors: &[Color::Black],
        use_cost: CardNumber::new(3),
        option_effect: &[Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &DUAL,
        })],
    }),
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
        ..body("T539-056-FILL", 3, 1000)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Purple],
        traits: &[TypeTrait::TS],
        ..body("T539-056-HOST", 4, 4000)
    };
    static RECRUIT: CardDef = CardDef {
        traits: &[TypeTrait::TITAN],
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..body("T539-056-RECRUIT", 4, 4000)
    };
    static HIGH: CardDef = CardDef {
        traits: &[TypeTrait::TITAN],
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        ..body("T539-056-HIGH", 5, 5000)
    };
    static BOSS: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-056-BOSS", 6, 15000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-056-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-056-ENEMY", 5, 10000)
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
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 + 1 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn actual_dual_use_trashes_hand_then_devolves_three_and_can_arts_evolve_without_payment() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &HIGH, &BOSS, &SEC]);
        for seat in 0..2 {
            for arts in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                g.players[seat].hand = vec![CARD.number.into(), FILL.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(
                    20,
                    vec![
                        FILL.number.into(),
                        HOST.number.into(),
                        HIGH.number.into(),
                        BOSS.number.into(),
                    ],
                )];
                let mut e = Engine::new(g, &r);
                assert!(
                    !crate::legal_actions(e.game(), &r)
                        .unwrap()
                        .iter()
                        .any(|a| matches!(a, Action::PlayFromHand { idx: 0, .. }))
                );
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::UseOption {
                        player: seat,
                        hand_idx: 0,
                    }),
                );
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                        Answer::Number(0)
                    } else if matches!(d.kind.selection_kind(), DecisionKind::ChooseNumber { .. }) {
                        Answer::Number(3)
                    } else if !arts && d.prompt.intent == PickIntent::ArtsDigivolve {
                        Answer::Iids(vec![])
                    } else if !arts && matches!(d.kind, DecisionKind::Optional { .. }) {
                        Answer::Optional(None)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
                assert_eq!(e.committed().players[seat].hand.len(), usize::from(arts));
                assert_eq!(
                    e.committed().players[1 - seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(FILL.number)
                );
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(if arts { CARD.number } else { HOST.number })
                );
            }
        }
    }
    #[test]
    fn battle_deletion_revives_only_a_titan_digimon_of_level_four_or_lower() {
        let r = Registry::new(vec![&CARD, &FILL, &RECRUIT, &HIGH, &ENEMY, &SEC]);
        for seat in 0..2 {
            for valid in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[seat].trash =
                    vec![if valid { RECRUIT.number } else { HIGH.number }.into()];
                g.players[1 - seat].battle =
                    vec![Instance::new(20, vec![ENEMY.number.into()]).with_suspended(true)];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Digimon(20),
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == RECRUIT.number)),
                    valid
                );
                assert!(
                    !e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1)
                );
            }
        }
    }
    #[test]
    fn printed_jamming_survives_security_battle_and_reboot_unsuspends_on_the_other_turn() {
        let r = Registry::new(vec![&CARD, &FILL, &BOSS, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[1 - seat].security = vec![SecCard::down(BOSS.number.into()); 5];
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
            assert!(e.committed().players[seat].battle[0].suspended);
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            assert!(!e.committed().players[seat].battle[0].suspended);
            assert_eq!(e.committed().turn, 1 - seat);
        }
    }
    #[test]
    fn printed_blocker_pays_suspension_and_prevents_the_player_check() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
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
            assert_eq!(step, StepResult::AwaitDecision);
            assert_eq!(e.decision().unwrap().prompt.intent, PickIntent::Block);
            let step = answer(&mut e, &r, Answer::Iids(vec![1]));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].security.len(), 5);
            assert!(e.committed().players[seat].battle[0].suspended);
            assert!(e.committed().players[1 - seat].battle.is_empty());
        }
    }
}
