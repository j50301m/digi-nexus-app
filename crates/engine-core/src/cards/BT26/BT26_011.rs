//! BT26-011 Buraimon / ブライモン — digimon; red; Lv.4; DP 5000; play cost 5.
//! Form: 成熟期; Attribute: ワクチン種; Traits: 鳥人型 / イリアス / TS.
//! Digivolve: [{"colors": ["red"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2
//! ＜Raid＞[On Play] [When Digivolving] By trashing 1 card with [Chronomon] in its text or the [Shaman] trait from your hand, ＜Draw 2＞.
//! inherited_effect (en): ＜Raid＞ (When this Digimon attacks, you may change the attack target to 1 of your opponent's unsuspended Digimon with the highest DP.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.3:コスト2
//! ≪突進≫【登場時】【進化時】自分の手札から、「クロノモン」の記述があるか特徴「神人型」を持つカード1枚を破棄することで、≪2ドロー≫。
//! inherited_effect (ja): ≪突進≫（このデジモンがアタックしたとき、アタックの対象を最もDPの高いアクティブ状態の相手のデジモン1体に変更できる）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.3:消耗值2《突進》【登場時】【進化時】從我方手牌中，廢除1張有記載「柯羅諾獸」或擁有「神人型」特徵的卡片，《2抽》。
//! inherited_effect (zh-Hant): 《突進》（此數碼寶貝攻擊時，可將攻擊對象變為對手1隻DP值最高活動狀態的數碼寶貝）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.3：费用2
//! 《突进》
//! 【登场时】【进化时】可从我方的手牌中，丢弃1张记述有“时空兽”或拥有“神人型”特征的卡牌，并《抽2张卡》。
//! inherited_effect (zh-Hans): 《突进》（当此数码宝贝进行攻击时，可以将攻击对象变更为对方1只DP最高的活跃状态数码宝贝）
//! security_effect (zh-Hans): none
//! Q&A: Q6965.
use crate::card_query::catalog::bt26_011 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_011::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| query::CHRONOMON.matches(&d) || query::SHAMAN.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }]))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT26-011",
    name: "ブライモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::BIRDKIN, TypeTrait::ILIAD, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(3),
            cost: 2,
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
            text: PromptText::new("＜Raid＞", "≪突進≫", "《突進》", "《突进》"),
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
                "[On Play] [When Digivolving] By trashing 1 card with [Chronomon] in its text or the [Shaman] trait from your hand, ＜Draw 2＞.",
                "【登場時】【進化時】自分の手札から、「クロノモン」の記述があるか特徴「神人型」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】【進化時】從我方手牌中，廢除1張有記載「柯羅諾獸」或擁有「神人型」特徵的卡片，《2抽》。",
                "【登场时】【进化时】可从我方的手牌中，丢弃1张记述有“时空兽”或拥有“神人型”特征的卡牌，并《抽2张卡》。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Raid＞ (When this Digimon attacks, you may change the attack target to 1 of your opponent's unsuspended Digimon with the highest DP.)",
                "≪突進≫（このデジモンがアタックしたとき、アタックの対象を最もDPの高いアクティブ状態の相手のデジモン1体に変更できる）",
                "《突進》（此數碼寶貝攻擊時，可將攻擊對象變為對手1隻DP值最高活動狀態的數碼寶貝）",
                "《突进》（当此数码宝贝进行攻击时，可以将攻击对象变更为对方1只DP最高的活跃状态数码宝贝）",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
    ],
    properties: &[Property::Raid],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Raid)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-011-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-011-HOST",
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
        number: "T538-011-DELETE",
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

    #[test]
    fn play_and_evolution_trash_a_qualified_hand_card_before_drawing_two() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].hand = vec![CARD.number.into(), HOST.number.into()];
                    if evolve {
                        g.players[seat].battle = vec![Instance::new(1, vec![FILL.number.into()])];
                    }
                    let mut e = Engine::new(g, &r);
                    let action = if evolve {
                        Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }
                    } else {
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    };
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, accept);
                    assert_eq!(
                        e.committed().players[seat]
                            .trash
                            .iter()
                            .any(|card| card.as_str() == HOST.number),
                        accept
                    );
                    assert_eq!(
                        e.committed().players[seat].hand.len(),
                        1 + usize::from(evolve) + usize::from(accept)
                    );
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        12 - usize::from(evolve) - 2 * usize::from(accept)
                    );
                    let id = e.committed().players[seat].battle[0].iid;
                    assert!(crate::has_keyword(e.game(), &r, id, Property::Raid));
                }
            }
        }
    }
    #[test]
    fn inherited_raid_changes_the_attack_to_an_unsuspended_higher_dp_target() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
            let mut e = Engine::new(g, &r);
            assert!(crate::has_keyword(e.game(), &r, 1, Property::Raid));
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[1 - seat].battle.is_empty());
            assert_eq!(e.committed().players[1 - seat].security.len(), 5);
        }
    }
    #[test]
    fn printed_raid_retargets_the_actual_player_attack_to_the_highest_unsuspended_enemy() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![HOST.number.into()]),
                Instance::new(21, vec![FILL.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            let d = e.decision().expect("actual Raid offer");
            let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind() else {
                panic!("expected Raid target choice")
            };
            assert_eq!(options, &vec![20]);
            step = answer(&mut e, &r, Answer::Iids(vec![20]));
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[seat].battle.is_empty());
            assert_eq!(e.committed().players[1 - seat].security.len(), 5);
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
        }
    }
}
