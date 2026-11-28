//! BT26-032 Ceresmon / ケレスモン — digimon; yellow / green; Lv.6; DP 13000; play cost None.
//! Form: 究極体; Attribute: データ種; Traits: 神人型 / オリンポス十二神 / イリアス / TS.
//! Digivolve: [{"colors": ["yellow", "green"], "cost": 5, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Play cost 12 [Ceresmon]: Cost 2
//! ＜Alliance＞ ＜Succession ([Ceresmon])＞ (This Digimon gains all effects other than ＜Succession＞ on its topmost specified digivolution card.)[When Digivolving] All of your opponent's suspended Digimon get -5000 DP until their turn ends. Then, by suspending 1 Digimon, if it's your turn, you may play or use 1 [Vegetation] or [TS] trait card from your hand with the cost reduced by 5.(Rule) Trait: Has [Vegetation] Type.
//! [DUAL Effect] ＜Use Req. ([TS] trait)＞ (Specified cards let you ignore color requirements.) [Main] You may suspend 2 of your opponent's Digimon or Tamers. Then, 3 of their Digimon or Tamers can't unsuspend until their turn ends.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕登場コスト12の「ケレスモン」:コスト2
//! ≪連携≫≪継承《「ケレスモン」》≫（このデジモンの進化元の指定のカードのうち最も上にある1枚の≪継承≫以外の効果全てを得る）【進化時】相手のターン終了まで、レスト状態の相手のデジモン全てをDP-5000。その後、デジモン1体をレストさせることで、自分のターンなら、自分の手札から、特徴「植物型」/「TS」を持つカード1枚を支払うコスト-5で登場/使用できる。〈ルール〉特徴:タイプ「植物型」を持つ。
//! [デュアル効果] ≪使用条件《特徴「TS」》≫（指定のカードで色条件を無視できる）【メイン】相手のデジモン/テイマー2体をレストできる。その後、相手のターン終了まで、相手のデジモン/テイマー3体はアクティブにならない。
//! [デュアルルール] ≪アーツ進化≫（使用後、破棄する代わりに自分のカードをこのカードにコストを支払わず進化できる）
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕登場消耗值12的「刻瑞斯獸」:消耗值2《聯手》《繼承《「刻瑞斯獸」》》（獲得此數碼寶貝進化元中最上面一張指定卡片內《繼承》以外的全數效果）【進化時】在對方回合結束前，對方全數休息狀態的數碼寶貝的DP值-5000。之後，使1隻數碼寶貝休息，若是我方回合，從我方手牌中，1張擁有「植物型」/「TS」特徵的卡片耗費消耗值-5即可登場/使用。〈規則〉特徵:擁有「植物型」類型。
//! [DUAL顔色]綠[DUAL消耗値]5《使用條件《「TS」特徵》》（以指定的卡片可以無視顏色條件）【主要】可使對方2隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方3隻數碼寶貝/馴獸師無法為活動狀態。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕登场费用12的“刻瑞斯兽”：费用2
//! 《联协》《继承《“刻瑞斯兽”》》（获得此数码宝贝进化源的指定卡牌中最上方的1张的《继承》以外的所有效果）
//! 【进化时】直到对方的回合结束为止，对方所有休息状态的数码宝贝DP-5000。此后，可将1只数码宝贝转换为休息状态，且若在我方的回合中，则可以从我方的手牌中，以需支付的费用-5登场/使用1张拥有“植物型”/“TS”特征的卡牌。
//! <规则>特征：拥有类型“植物型”。
//! 选项：饥饿
//! 《使用条件《特征“TS”》》（我方存在指定的卡牌可以无视颜色条件）
//! 【主要】可以将对方的2只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的3只数码宝贝/驯兽师无法转换为活跃状态。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7000, Q7001, Q7002, Q7003.
use crate::card_query::catalog::bt26_032 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_032::*;

fn enemy_fields(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}
static EVOLVE: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(vec![Op::AddTimedDigimonAura {
            controller: ctx.controller,
            dp: -5000,
            restriction: None,
            max_digivolution_cards: None,
            max_level: None,
            suspended: Some(true),
            side: AuraSide::Opponent,
            duration: until_their_turn_end(ctx),
        }])
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST),
        payment: CostPlan::One(CostPart::SuspendField {
            may_decline: false,
            candidates: |ctx| ctx.all_digimons(Filter::any_digimon()),
            prompt: &SUSPEND_COST,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            if ctx.game.turn() != ctx.controller {
                return Ok(Outcome::Nothing);
            }
            let mut ops = vec![];
            play_or_use_discounted_step(
                ctx,
                &mut ops,
                PlayUsePermission::PlayOrUse,
                |d| query::PLANT.matches(&d) || query::TS.matches(&d),
                5,
                &PLAY,
            )?;
            Ok(ops_or_nothing(ops))
        }),
    }),
};
fn dual_main(ctx: &Ctx) -> RunResult {
    let candidates = enemy_fields(ctx);
    let picked = ctx.pick_from_iids_or_none_prompt(candidates, 2, &SUSPEND)?;
    let ops = Simultaneous::Suspend { targets: picked }.into_ops();
    let lock = |ctx: &Ctx| {
        Ok(ops_or_nothing(
            ctx.pick_from_iids_prompt(enemy_fields(ctx), 3, 3, &LOCK)?
                .into_iter()
                .map(|iid| Op::Restrict {
                    iid,
                    restriction: Restriction::Unsuspend,
                    duration: until_their_turn_end(ctx),
                })
                .collect(),
        ))
    };
    if ops.is_empty() {
        lock(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| lock(ctx)))
    }
}
fn use_requirement(card: &FieldCard<'_>) -> bool {
    (card.is_digimon() || card.is_tamer()) && query::USE_TS.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-032",
    name: "ケレスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[
        TypeTrait::SHAMAN,
        TypeTrait::OLYMPOS_XII,
        TypeTrait::ILIAD,
        TypeTrait::TS,
    ],
    rule_traits: &["植物型"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ケレスモン"),
            source_play_cost: Some(PlayCostBound::Exactly(12)),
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
            text: PromptText::new(
                "＜Alliance＞ ＜Succession ([Ceresmon])＞ (This Digimon gains all effects other than ＜Succession＞ on its topmost specified digivolution card.)",
                "≪連携≫≪継承《「ケレスモン」》≫（このデジモンの進化元の指定のカードのうち最も上にある1枚の≪継承≫以外の効果全てを得る）",
                "《聯手》《繼承《「刻瑞斯獸」》》（獲得此數碼寶貝進化元中最上面一張指定卡片內《繼承》以外的全數效果）",
                "《联协》《继承《“刻瑞斯兽”》》（获得此数码宝贝进化源的指定卡牌中最上方的1张的《继承》以外的所有效果）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] All of your opponent's suspended Digimon get -5000 DP until their turn ends. Then, by suspending 1 Digimon, if it's your turn, you may play or use 1 [Vegetation] or [TS] trait card from your hand with the cost reduced by 5.",
                "【進化時】相手のターン終了まで、レスト状態の相手のデジモン全てをDP-5000。その後、デジモン1体をレストさせることで、自分のターンなら、自分の手札から、特徴「植物型」/「TS」を持つカード1枚を支払うコスト-5で登場/使用できる。",
                "【進化時】在對方回合結束前，對方全數休息狀態的數碼寶貝的DP值-5000。之後，使1隻數碼寶貝休息，若是我方回合，從我方手牌中，1張擁有「植物型」/「TS」特徵的卡片耗費消耗值-5即可登場/使用。",
                "【进化时】直到对方的回合结束为止，对方所有休息状态的数码宝贝DP-5000。此后，可将1只数码宝贝转换为休息状态，且若在我方的回合中，则可以从我方的手牌中，以需支付的费用-5登场/使用1张拥有“植物型”/“TS”特征的卡牌。",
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
                "[Main] You may suspend 2 of your opponent's Digimon or Tamers. Then, 3 of their Digimon or Tamers can't unsuspend until their turn ends.",
                "【メイン】相手のデジモン/テイマー2体をレストできる。その後、相手のターン終了まで、相手のデジモン/テイマー3体はアクティブにならない。",
                "【主要】可使對方2隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方3隻數碼寶貝/馴獸師無法為活動狀態。",
                "【主要】可以将对方的2只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的3只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EVOLVE,
        },
    )],
    properties: &[
        Property::Alliance,
        Property::Succession {
            name: &query::SUCCESSION,
            level: None,
        },
        Property::ArtsDigivolve,
    ],
    use_requirement: Some(use_requirement),
    dual: Some(DualSide {
        name: "ファミス",
        colors: &[Color::Green],
        use_cost: CardNumber::new(5),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dual_main(ctx),
        })],
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-032-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-032-HOST",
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
        number: "T538-032-DELETE",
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
            let choice = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if accept
                && d.prompt.label.as_ref() == Some(SUSPEND_COST.text())
                && matches!(d.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options.contains(&20))
            {
                Answer::Iids(vec![20])
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(
            step,
            StepResult::Idle,
            "remaining decision: {:?}; refusals: {:?}",
            e.decision(),
            e.refusals()
        );
    }

    static SOURCE: CardDef = CardDef {
        number: "T538-032-SOURCE",
        name: "ケレスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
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
    static TAMER: CardDef = CardDef {
        number: "T538-032-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static PLANT: CardDef = CardDef {
        number: "T538-032-PLANT",
        name: "Plant",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(6),
        traits: &[TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    static SUSPENDER: CardDef = CardDef {
        number: "T538-032-SUSPENDER",
        name: "Suspend",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        dp: CardNumber::new(4000),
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
    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &FILL, &HOST, &DELETE, &SOURCE, &TAMER, &PLANT, &SUSPENDER,
        ])
    }
    #[test]
    fn exact_named_twelve_evolves_for_two_and_later_suspension_changes_the_live_aura() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![SOURCE.number.into()]),
                Instance::new(2, vec![SUSPENDER.number.into()]),
            ];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            finish(&mut e, &r, step, false);
            assert_eq!(e.committed().memory, if seat == 0 { 8 } else { -8 });
            assert_eq!(crate::effective_dp(e.game(), &r, 20), 9000);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
            finish(&mut e, &r, step, true);
            assert_eq!(crate::effective_dp(e.game(), &r, 20), 4000);
            assert!(crate::has_keyword(e.game(), &r, 1, Property::Alliance));
        }
    }
    #[test]
    fn paid_suspension_of_an_opponent_then_play_discount_and_succession_attack() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
            g.players[seat].hand = vec![CARD.number.into(), PLANT.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].battle.len(), 2);
            assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, false);
            assert_eq!(e.committed().players[seat].deck.len(), 10);
        }
    }
    #[test]
    fn dual_can_skip_suspension_but_still_locks_three_mixed_targets() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![TAMER.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![HOST.number.into()]),
                Instance::new(21, vec![TAMER.number.into()]),
                Instance::new(22, vec![HOST.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::UseOption {
                    player: seat,
                    hand_idx: 0,
                }),
            );
            let mut skipped = false;
            for _ in 0..20 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let choice = if d.prompt.label.as_ref() == Some(SUSPEND.text()) {
                    skipped = true;
                    Answer::Iids(vec![])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, choice);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(skipped);
            let b = CardBoard::test_full(e.game(), seat);
            for iid in [20, 21, 22] {
                assert!(b.restricted(&r, &b.test_reference(iid), Restriction::Unsuspend));
                assert!(
                    !e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .unwrap()
                        .suspended
                );
            }
            assert_eq!(e.committed().memory, if seat == 0 { 5 } else { -5 });
        }
    }
    static OBSERVER: CardDef = CardDef {
        number: "T538-032-OBSERVER",
        name: "Observer",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        dp: CardNumber::new(9000),
        traits: &[TypeTrait::TS],
        effects: &[Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| match &ctx.event {
                    Event::Suspended { members } => {
                        members.iter().any(|m| m.owner != ctx.controller)
                    }
                    _ => false,
                })),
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
    #[test]
    fn one_dual_two_target_suspend_emits_one_observer_trigger_and_rejects_a_partial_selection() {
        let r = Registry::new(vec![
            &CARD, &FILL, &HOST, &DELETE, &SOURCE, &TAMER, &PLANT, &SUSPENDER, &OBSERVER,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![OBSERVER.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![HOST.number.into()]),
                Instance::new(21, vec![TAMER.number.into()]),
                Instance::new(22, vec![HOST.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::UseOption {
                    player: seat,
                    hand_idx: 0,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(SUSPEND.text())
            );
            let before = serde_json::to_value(e.game()).unwrap();
            step = answer(&mut e, &r, Answer::Iids(vec![20]));
            assert_eq!(step, StepResult::AwaitDecision);
            assert_eq!(serde_json::to_value(e.game()).unwrap(), before);
            step = answer(&mut e, &r, Answer::Iids(vec![20, 21]));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].deck.len(), 11);
            assert_eq!(e.committed().players[seat].hand.len(), 1);
            assert!(e.committed().players[1 - seat].battle[0].suspended);
            assert!(e.committed().players[1 - seat].battle[1].suspended);
        }
    }
    static USE_OPTION: CardDef = CardDef {
        number: "T538-032-USE-OPTION",
        name: "Use partner",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::VEGETATION],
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
    static USE_DUAL: CardDef = CardDef {
        number: "T538-032-USE-DUAL",
        name: "Dual partner",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        traits: &[TypeTrait::VEGETATION],
        dual: Some(DualSide {
            name: "Dual option partner",
            colors: &[Color::Green],
            use_cost: CardNumber::new(6),
            option_effect: &[Effect::option_use(EffectProgram {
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
        }),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_benefit_uses_ordinary_and_dual_option_faces_with_discounted_payment() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &SOURCE, &USE_OPTION, &USE_DUAL]);
        for seat in 0..2 {
            for dual in [false, true] {
                let partner = if dual { &USE_DUAL } else { &USE_OPTION };
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                g.players[seat].hand = vec![CARD.number.into(), partner.number.into()];
                let action = Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                };
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(action));
                finish(&mut e, &r, step, true);
                let total_paid = 2 + (if dual { 6 } else { 7 } - 5) - 1;
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 {
                        10 - total_paid
                    } else {
                        -10 + total_paid
                    },
                    "actual Option-side payment then GainMemory1; no Digimon-side play cost"
                );
                assert!(
                    e.committed().players[seat]
                        .trash
                        .iter()
                        .any(|c| c.as_str() == partner.number),
                    "the Option completed and went to the trash"
                );
                assert!(
                    !e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == partner.number)),
                    "a DUAL benefit used its Option face"
                );
                assert!(e.events().iter().any(|event|matches!(event,ClientEvent::EffectActivated{source,timing,..} if source.card.as_deref()==Some(partner.number) && *timing==Some(EffectTiming::Main))));
            }
        }
    }
    #[test]
    fn printed_alliance_pays_an_actual_ally_and_checks_two_security() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![FILL.number.into()]),
            ];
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
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("Alliance ally")
                    .suspended
            );
            assert_eq!(e.committed().players[1 - seat].security.len(), 3);
        }
    }
}
