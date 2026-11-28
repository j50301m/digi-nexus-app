//! BT26-080 Bacchusmon / バッカスモン — digimon; purple / green; Lv.6; DP 13000; play cost absent (D).
//! Form: 究極体; Attribute: ウィルス種; Traits: 神人型 / オリンポス十二神 / イリアス / TS.
//! Digivolve: [{"colors": ["purple", "green", "black"], "cost": 5, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Play cost 12 [Bacchusmon]: Cost 2
//! ＜Security A. +1＞ ＜Succession ([Bacchusmon])＞ (This Digimon gains all effects other than ＜Succession＞ on its topmost specified digivolution card.)[When Digivolving] By suspending 1 Digimon, this Digimon may attack without suspending.[When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with the same orientation as this Digimon.
//! [DUAL Effect] ＜Use Req. ([TS] trait)＞ (Specified cards let you ignore color requirements.) [Main] You may unsuspend 1 Digimon. Then, delete all of your opponent's unsuspended Digimon with the lowest DP.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕登場コスト12の「バッカスモン」:コスト2
//! ≪Sアタック+1≫≪継承《「バッカスモン」》≫（このデジモンの進化元の指定のカードのうち最も上にある1枚の≪継承≫以外の効果全てを得る）【進化時】デジモン1体をレストさせることで、このデジモンでレストせずアタックできる。【アタック時】[ターン1回]このデジモンと同じ表示形式の相手のデジモン1体を消滅させる。
//! [デュアル効果] ≪使用条件《特徴「TS」》≫（指定のカードで色条件を無視できる）【メイン】デジモン1体をアクティブにできる。その後、最もDPの低いアクティブ状態の相手のデジモン全てを消滅させる。
//! [デュアルルール] ≪アーツ進化≫（使用後、破棄する代わりに自分のカードをこのカードにコストを支払わず進化できる）
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕登場消耗值12的「巴克科斯獸」:消耗值2《S攻擊+1》《繼承《「巴克科斯獸」》》（獲得此數碼寶貝進化元中最上面一張指定卡片內《繼承》以外的全數效果）【進化時】使1隻數碼寶貝休息，此數碼寶貝可以不置為休息狀態進行攻擊。【攻擊時】［每回合1次］消滅對方1隻與此數碼寶貝相同表現形式的數碼寶貝。
//! [DUAL顔色]紫[DUAL消耗値]5《使用條件《「TS」特徵》》（以指定的卡片可以無視顏色條件）【主要】1隻數碼寶貝可置為活動狀態。之後，消滅對方全數DP值最低活動狀態的數碼寶貝。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕登场费用12的“巴克科斯兽”：费用2
//! 《安防攻击+1》《继承《“巴克科斯兽”》》（获得此数码宝贝进化源的指定卡牌中最上方的1张的《继承》以外的所有效果）
//! 【进化时】可将1只数码宝贝转换为休息状态，并可以不将此数码宝贝转换为休息状态而进行攻击。
//! 【攻击时】[每回合1次]消灭对方1只表示形式与此数码宝贝相同的数码宝贝。
//! 选项：死亡逆转
//! 《使用条件《特征“TS”》》（我方存在指定的卡牌可以无视颜色条件）
//! 【主要】可以将1只数码宝贝转换为活跃状态。此后，消灭对方所有DP最低的活跃状态数码宝贝。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7112, Q7113, Q7114.
use crate::card_query::catalog::bt26_080 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_080::*;
static EVOLVE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| ctx.all_digimons(Filter::any_digimon()),
        prompt: &FEE,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(attacker) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        ctx.optional_selection(&ATTACK, |_| {
            Ok(Outcome::Sequence(vec![Op::ForceAttack {
                attacker,
                end_of_turn: false,
                suspend: false,
                digimon_only: false,
            }]))
        })
        .map(|o| o.unwrap_or(Outcome::Nothing))
    }),
});
fn attack(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.as_ref().and_then(|id| ctx.game.instance(id)) else {
        return Ok(Outcome::Nothing);
    };
    let targets = ctx.all_digimons(Filter::opponent_digimon().suspended(host.suspended()));
    Ok(ctx
        .pick_from_iids_prompt(targets, 1, 1, &DELETE)?
        .first()
        .cloned()
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}
static DUAL: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_from_iids_or_none_prompt(ctx.all_digimons(Filter::any_digimon()), 1, &UNSUSPEND)?
            .into_iter()
            .map(|iid| Op::Unsuspend { iid })
            .collect())
    },
    next: &EffectStage::Process(|ctx, _| {
        let ids = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
        let min = CardNumber::lowest(ids.iter().map(|i| ctx.dp(i)));
        let targets = ids
            .into_iter()
            .filter(|i| ctx.dp(i).equal_to(min))
            .collect();
        Ok(Outcome::Sequence(
            Simultaneous::Delete { targets }.into_ops(),
        ))
    }),
};
fn use_requirement(card: &FieldCard<'_>) -> bool {
    (card.is_digimon() || card.is_tamer()) && query::USE_TS.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-080",
    name: "バッカスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[
        TypeTrait::SHAMAN,
        TypeTrait::OLYMPOS_XII,
        TypeTrait::ILIAD,
        TypeTrait::TS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("バッカスモン"),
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
                "＜Security A. +1＞ ",
                "≪Sアタック+1≫",
                "《S攻擊+1》",
                "《安防攻击+1》",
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
                "[When Digivolving] By suspending 1 Digimon, this Digimon may attack without suspending.",
                "【進化時】デジモン1体をレストさせることで、このデジモンでレストせずアタックできる。",
                "【進化時】使1隻數碼寶貝休息，此數碼寶貝可以不置為休息狀態進行攻擊。",
                "【进化时】可将1只数码宝贝转换为休息状态，并可以不将此数码宝贝转换为休息状态而进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with the same orientation as this Digimon.",
                "【アタック時】[ターン1回]このデジモンと同じ表示形式の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻與此數碼寶貝相同表現形式的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只表示形式与此数码宝贝相同的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "dual-main",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may unsuspend 1 Digimon. Then, delete all of your opponent's unsuspended Digimon with the lowest DP.",
                "【メイン】デジモン1体をアクティブにできる。その後、最もDPの低いアクティブ状態の相手のデジモン全てを消滅させる。",
                "【主要】1隻數碼寶貝可置為活動狀態。之後，消滅對方全數DP值最低活動狀態的數碼寶貝。",
                "【主要】可以将1只数码宝贝转换为活跃状态。此后，消灭对方所有DP最低的活跃状态数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EVOLVE,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| attack(ctx),
            },
        ),
    ],
    properties: &[
        Property::SecurityAttack(1),
        Property::Succession {
            name: &query::SUCCESSION,
            level: None,
        },
        Property::ArtsDigivolve,
    ],
    use_requirement: Some(use_requirement),
    dual: Some(DualSide {
        name: "リバース・オブ・ザ・デッド",
        colors: &[Color::Purple],
        use_cost: CardNumber::new(5),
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
        ..body("T539-080-FILL", 3, 1000)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-080-HOST", 5, 7000)
    };
    static RECRUIT: CardDef = CardDef {
        traits: &[TypeTrait::TS],
        play_cost: CardNumber::new(5),
        ..body("T539-080-RECRUIT", 3, 3000)
    };
    static STORE: CardDef = CardDef {
        number: "T539-080-STORE",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        ..body("T539-080-LOW", 3, 3000)
    };
    static HIGH: CardDef = CardDef {
        ..body("T539-080-HIGH", 5, 9000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-080-SEC",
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
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a)
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn exact_cost_twelve_bacchus_evolves_for_two_and_succession_runs_its_real_free_play_box() {
        let base = &crate::cards::card_bt25_077::CARD;
        let r = Registry::new(vec![&CARD, base, &FILL, &RECRUIT, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![base.number.into()])];
            g.players[seat].hand = vec![CARD.number.into(), RECRUIT.number.into()];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            for _ in 0..64 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                    Answer::Number(0)
                } else if d.prompt.label.as_ref() == Some(COST.text()) {
                    Answer::Optional(None)
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a)
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(e.committed().memory, if seat == 0 { 8 } else { -8 });
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == RECRUIT.number))
            );
        }
    }
    #[test]
    fn attack_deletes_only_same_orientation_and_printed_security_attack_checks_twice() {
        let r = Registry::new(vec![&CARD, &FILL, &LOW, &SEC]);
        for seat in 0..2 {
            for suspended_enemy in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![LOW.number.into()]).with_suspended(suspended_enemy),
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
                assert_eq!(
                    e.committed().players[1 - seat].battle.is_empty(),
                    suspended_enemy
                );
                assert_eq!(e.committed().players[1 - seat].security.len(), 3);
            }
        }
    }
    #[test]
    fn dual_can_unsuspend_either_side_before_deleting_all_unsuspended_lowest_dp_ties() {
        let r = Registry::new(vec![&CARD, &FILL, &STORE, &LOW, &HIGH, &SEC]);
        for seat in 0..2 {
            for own in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![STORE.number.into()]),
                    Instance::new(2, vec![LOW.number.into()]).with_suspended(true),
                ];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![LOW.number.into()]).with_suspended(true),
                    Instance::new(21, vec![LOW.number.into()]),
                    Instance::new(22, vec![HIGH.number.into()]),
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
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let a = if d.prompt.label.as_ref() == Some(UNSUSPEND.text()) {
                        Answer::Iids(vec![if own { 2 } else { 20 }])
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a)
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20),
                    own
                );
                assert!(
                    !e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 21)
                );
                assert!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 22)
                );
                assert_eq!(e.committed().memory, if seat == 0 { 5 } else { -5 });
            }
        }
    }
    #[test]
    fn actual_evolution_can_pay_an_opponent_suspend_then_attack_without_suspending_the_host() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &LOW, &HIGH, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![LOW.number.into()]),
                    Instance::new(21, vec![HIGH.number.into()]),
                ];
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::Digivolve {
                        player: seat,
                        hand_idx: 0,
                        target: 1,
                    }),
                );
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                        Answer::Number(0)
                    } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                        Answer::Optional(None)
                    } else if d.prompt.label.as_ref() == Some(FEE.text()) {
                        Answer::Iids(vec![20])
                    } else if matches!(d.kind.selection_kind(), DecisionKind::ChooseMode { .. }) {
                        Answer::Number(0)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a)
                }
                assert_eq!(step, StepResult::Idle);
                assert!(!e.committed().players[seat].battle[0].suspended);
                assert_eq!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 20)
                        .unwrap()
                        .suspended,
                    accept
                );
                assert_eq!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 21),
                    !accept
                );
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if accept { 3 } else { 5 }
                );
            }
        }
    }
}
