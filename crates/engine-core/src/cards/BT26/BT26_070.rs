//! BT26-070 NightChiropmon / ナイトキロプモン — digimon; purple; Lv.4; DP 5000; play cost 5.
//! Form: 成熟期; Attribute: ウィルス種; Traits: 獣人型 / グローイングドーン / ビートブレイク.
//! Digivolve: [{"colors": ["purple"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[Glowing Dawn] trait: Cost 2
//! [On Play] [When Digivolving] ＜Draw 1＞ and trash 1 card in your hand.[Main] [Once Per Turn] By trashing 2 bottom face-down cards from under any of your Tamers, you may use 1 Option card with the [Glowing Dawn] trait from your trash with the cost reduced by 2.
//! inherited_effect (en): ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「グローイングドーン」を持つLv.3:コスト2
//! 【登場時】【進化時】≪1ドロー≫し、自分の手札1枚を破棄する。【メイン】[ターン1回]自分のテイマーの下にある裏向きのカードを下から2枚破棄することで、自分のトラッシュから、特徴「グローイングドーン」を持つオプションカード1枚を支払うコスト-2で使用できる。
//! inherited_effect (ja): ≪道連れ≫（このデジモンだけがバトルで消滅したとき、バトルした相手のデジモンを消滅させる）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「灼熱黎明」特徵Lv.3:消耗值2【登場時】【進化時】《1抽》、廢除我方手牌1張。【主要】［每回合1次］從最下面廢除2張我方馴獸師下面背面朝上的卡片，從我方廢卡區中，1張擁有「灼熱黎明」特徵的行動卡耗費消耗值-2即可使用。
//! inherited_effect (zh-Hant): 《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“光辉黎明”特征的Lv.3：费用2
//! 【登场时】【进化时】《抽1张卡》，并丢弃我方的1张手牌。
//! 【主要】[每回合1次]可丢弃我方驯兽师下方正面朝下的卡牌中最下方的2张，并可以从我方的废弃区中，以需支付的费用-2使用1张拥有“光辉黎明”特征的选项卡牌。
//! inherited_effect (zh-Hans): 《同归于尽》（当因战斗仅有此数码宝贝被消灭时，消灭进行战斗的对方数码宝贝）
//! security_effect (zh-Hans): none
//! Q&A: Q7092, Q7093.
use crate::card_query::catalog::bt26_070 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_070::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 2 }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        let candidates = ctx
            .game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(_, id)| {
                ctx.registry.get(id).is_some_and(|d| {
                    d.is_option_card() && query::GD.matches(&d) && ctx.option_card_usable_free(p, d)
                })
            })
            .map(|(i, id)| (i, id.clone()))
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(index) = ctx
            .pick_from_cards_prompt(
                candidates.iter().map(|(_, id)| id.clone()).collect(),
                0,
                1,
                &USE,
            )?
            .first()
            .and_then(|i| candidates.get(*i))
            .map(|(i, _)| *i)
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::UseOptionFree {
            player: p,
            source: OptionUseSource::Trash(index),
            payment: Payment::PrintedCost { discount: 2 },
            used_to_security: false,
            waive_color: false,
        }]))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT26-070",
    name: "ナイトキロプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[
        TypeTrait::BEASTKIN,
        TypeTrait::GLOWING_DAWN,
        TypeTrait::BEATBREAK,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["グローイングドーン"],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜Draw 1＞ and trash 1 card in your hand.",
                "【登場時】【進化時】≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【登場時】【進化時】《1抽》、廢除我方手牌1張。",
                "【登场时】【进化时】《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターン1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] By trashing 2 bottom face-down cards from under any of your Tamers, you may use 1 Option card with the [Glowing Dawn] trait from your trash with the cost reduced by 2.",
                "【メイン】[ターン1回]自分のテイマーの下にある裏向きのカードを下から2枚破棄することで、自分のトラッシュから、特徴「グローイングドーン」を持つオプションカード1枚を支払うコスト-2で使用できる。",
                "【主要】［每回合1次］從最下面廢除2張我方馴獸師下面背面朝上的卡片，從我方廢卡區中，1張擁有「灼熱黎明」特徵的行動卡耗費消耗值-2即可使用。",
                "【主要】[每回合1次]可丢弃我方驯兽师下方正面朝下的卡牌中最下方的2张，并可以从我方的废弃区中，以需支付的费用-2使用1张拥有“光辉黎明”特征的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)",
                "≪道連れ≫（このデジモンだけがバトルで消滅したとき、バトルした相手のデジモンを消滅させる）",
                "《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）",
                "《同归于尽》（当因战斗仅有此数码宝贝被消灭时，消灭进行战斗的对方数码宝贝）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PAY,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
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
        ..body("T539-070-FILL", 3, 1000)
    };
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T539-070-BLUE", 5, 7000)
    };
    static STORE: CardDef = CardDef {
        number: "T539-070-STORE",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T539-070-OPTION",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::GLOWING_DAWN],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static WRONG: CardDef = CardDef {
        number: "T539-070-WRONG",
        colors: &[Color::Blue],
        card_type: CardType::Option,
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::GLOWING_DAWN],
        effects: OPTION.effects,
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-070-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-070-ENEMY", 5, 10000)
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
            } else if matches!(
                d.kind.selection_kind(),
                DecisionKind::ChooseDigimonMulti { .. }
            ) {
                Answer::Iids(vec![2, 2])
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
    fn actual_play_and_evolution_draw_before_the_mandatory_hand_trash() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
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
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    11 - usize::from(evolve)
                );
                assert_eq!(e.committed().players[seat].hand.len(), usize::from(evolve));
                assert_eq!(e.committed().players[seat].trash.len(), 1);
            }
        }
    }
    fn stored(iid: crate::Iid, cards: Vec<CardId>) -> Instance {
        Instance::new(iid, vec![STORE.number.into()]).with_stored_facedown(cards)
    }
    fn stored_count(g: &Game, seat: Pid) -> usize {
        g.players[seat]
            .battle
            .iter()
            .map(|i| i.stored_facedown().len())
            .sum()
    }
    #[test]
    fn main_fee_requires_two_and_uses_only_a_color_legal_option_at_minus_two_once() {
        let r = Registry::new(vec![&CARD, &FILL, &STORE, &OPTION, &WRONG, &SEC]);
        for seat in 0..2 {
            for count in 0..=3 {
                for valid in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].battle = vec![
                            Instance::new(1, vec![CARD.number.into()]),
                            stored(2, vec![FILL.number.into(); count]),
                        ];
                        g.players[seat].trash =
                            vec![if valid { OPTION.number } else { WRONG.number }.into()];
                        let mut e = Engine::new(g, &r);
                        let action = Action::ActivateMain { iid: 1 };
                        if count < 2 {
                            assert!(
                                !crate::legal_actions(e.game(), &r)
                                    .unwrap()
                                    .contains(&action)
                            );
                            assert_eq!(stored_count(e.committed(), seat), count);
                            continue;
                        }
                        let step = input(&mut e, &r, Ok(action.clone()));
                        finish(&mut e, &r, step, accept);
                        let paid = accept;
                        let used = paid && valid;
                        assert_eq!(
                            stored_count(e.committed(), seat),
                            count - 2 * usize::from(paid)
                        );
                        assert_eq!(
                            e.committed().players[seat].trash.len(),
                            1 + 2 * usize::from(paid)
                        );
                        assert_eq!(
                            e.committed().memory,
                            if seat == 0 {
                                10 - 2 * i32::from(used)
                            } else {
                                -10 + 2 * i32::from(used)
                            }
                        );
                        if paid {
                            assert!(
                                !crate::legal_actions(e.game(), &r)
                                    .unwrap()
                                    .contains(&action)
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn two_separate_main_uses_split_tamer_costs_and_never_combine_the_discount() {
        let r = Registry::new(vec![&CARD, &FILL, &STORE, &OPTION, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(4, vec![CARD.number.into()]),
                stored(2, vec![FILL.number.into()]),
                stored(3, vec![FILL.number.into()]),
                stored(5, vec![FILL.number.into(); 2]),
            ];
            g.players[seat].trash = vec![OPTION.number.into()];
            let mut e = Engine::new(g, &r);
            for (iid, expected) in [(1, 8), (4, 6)] {
                let mut step = input(&mut e, &r, Ok(Action::ActivateMain { iid }));
                for _ in 0..48 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let inner = match &d.kind {
                        DecisionKind::Optional { selection } => selection.as_ref(),
                        kind => kind,
                    };
                    let a = if matches!(inner, DecisionKind::ChooseDigimonMulti { .. }) {
                        Answer::Iids(if iid == 1 { vec![2, 3] } else { vec![5, 5] })
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 { expected } else { -expected }
                );
            }
            assert_eq!(stored_count(e.committed(), seat), 0);
            assert_eq!(e.committed().players[seat].trash.len(), 5);
        }
    }
    #[test]
    fn inherited_retaliation_deletes_the_winning_battler_but_top_card_has_no_retaliation() {
        let r = Registry::new(vec![&CARD, &FILL, &BLUE, &ENEMY, &SEC]);
        for seat in 0..2 {
            for buried in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![if buried {
                    Instance::new(1, vec![CARD.number.into(), BLUE.number.into()])
                } else {
                    Instance::new(1, vec![CARD.number.into()])
                }];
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
                assert!(e.committed().players[seat].battle.is_empty());
                assert_eq!(
                    e.committed().players[1 - seat].battle.len(),
                    usize::from(!buried)
                );
            }
        }
    }
}
