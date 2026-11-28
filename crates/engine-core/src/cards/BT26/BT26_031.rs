//! BT26-031 Murasamemon / ムラサメモン — digimon; yellow / blue; Lv.5; DP 8000; play cost None.
//! Form: 完全体; Attribute: ウィルス種; Traits: 獣人型 / グローイングドーン / ビートブレイク.
//! Digivolve: [{"colors": ["yellow", "blue"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[Glowing Dawn] trait: Cost 3
//! [When Digivolving] By trashing the top security card of 1 player with the most security cards, 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.[When Digivolving] [When Attacking] [Once Per Turn] By trashing the bottom face-down card from under any of your Tamers, ＜Recovery +1＞.
//! [DUAL Effect] ＜Use Req. ([Glowing Dawn] trait)＞ (Specified cards let you ignore color requirements.) [Main] 1 of your opponent's Digimon gets -8000 DP until their turn ends. By trashing your top security card, it further gets -5000 DP.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「グローイングドーン」を持つLv.4:コスト3
//! 【進化時】最もセキュリティ枚数が多いプレイヤー1人のセキュリティを上から1枚破棄することで、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。【進化時】【アタック時】[ターン1回]自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、≪リカバリー+1≫。
//! [デュアル効果] ≪使用条件《特徴「グローイングドーン」》≫（指定のカードで色条件を無視できる）【メイン】相手のターン終了まで、相手のデジモン1体をDP-8000。自分のセキュリティを上から1枚破棄することで、このDPマイナス効果の数値-5000。
//! [デュアルルール] ≪アーツ進化≫（使用後、破棄する代わりに自分のカードをこのカードにコストを支払わず進化できる）
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「灼熱黎明」特徵Lv.4:消耗值3【進化時】從其中一位安全區卡片張數較多的玩家的安全區最上面廢除1張卡片，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。【進化時】【攻擊時】［每回合1次］從最下面廢除1張我方馴獸師下面背面朝上的卡片，《復活+1》。
//! [DUAL顔色]黃[DUAL消耗値]4《使用條件《「灼熱黎明」特徵》》（以指定的卡片可以無視顏色條件）【主要】在對方回合結束前，對方1隻數碼寶貝的DP值-8000。從我方安全區最上面廢除1張卡片，此DP值減少效果的數值-5000。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“光辉黎明”特征的Lv.4：费用3
//! 【进化时】可丢弃安防卡牌张数最多的1名玩家安防区最上方的1张卡牌，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。
//! 【进化时】【攻击时】[每回合1次]可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并《恢复+1》。
//! 选项：豪之斩·丛时雨
//! 《使用条件《特征“光辉黎明”》》（我方存在指定的卡牌可以无视颜色条件）
//! 【主要】直到对方的回合结束为止，对方1只数码宝贝的DP-8000。可丢弃我方安防区最上方的1张卡牌，并使此DP减少效果的数值再-5000。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q6997, Q6998, Q6999.
use crate::card_query::catalog::bt26_031 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_031::*;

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
static LOCK: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashMostSecurityTop {
        may_decline: false,
        prompt: &WHO,
        own_label: &OWN,
        opponent_label: &OPP,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(
            ctx.pick_from_iids_prompt(enemy_fields(ctx), 1, 1, &TARGET)?
                .into_iter()
                .map(|iid| Op::Restrict {
                    iid,
                    restriction: Restriction::Suspend,
                    duration: until_their_turn_end(ctx),
                })
                .collect(),
        ))
    }),
});
static RECOVERY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RECOVER),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
static DEBUFF_TARGET: Capture<(), Option<Iid>> = Capture::new(
    |ctx, _| {
        Ok(Some(ctx.pick_digimon_prompt(
            Filter::opponent_digimon(),
            false,
            &DEBUFF,
        )?))
    },
    &EffectStage::Then {
        run: |ctx, input| {
            Ok(input
                .captured()
                .clone()
                .into_iter()
                .map(|iid| Op::ModifyDp {
                    iid,
                    delta: -8000,
                    duration: until_their_turn_end(ctx),
                })
                .collect())
        },
        next: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&MORE),
            payment: CostPlan::One(CostPart::TrashSecurityTop {
                opponent: false,
                count: 1,
            }),
            benefit: &EffectStage::Process(|ctx, input| {
                Ok(ops_or_nothing(
                    input
                        .captured()
                        .clone()
                        .into_iter()
                        .map(|iid| Op::ModifyDp {
                            iid,
                            delta: -5000,
                            duration: until_their_turn_end(ctx),
                        })
                        .collect(),
                ))
            }),
        }),
    },
);
static DUAL_MAIN: EffectStage = DEBUFF_TARGET.stage();
fn use_requirement(card: &FieldCard<'_>) -> bool {
    (card.is_digimon() || card.is_tamer()) && query::USE_GD.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-031",
    name: "ムラサメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[
        TypeTrait::BEASTKIN,
        TypeTrait::GLOWING_DAWN,
        TypeTrait::BEATBREAK,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["グローイングドーン"],
            level: Some(4),
            cost: 3,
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
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By trashing the top security card of 1 player with the most security cards, 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【進化時】最もセキュリティ枚数が多いプレイヤー1人のセキュリティを上から1枚破棄することで、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【進化時】從其中一位安全區卡片張數較多的玩家的安全區最上面廢除1張卡片，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【进化时】可丢弃安防卡牌张数最多的1名玩家安防区最上方的1张卡牌，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing the bottom face-down card from under any of your Tamers, ＜Recovery +1＞.",
                "【進化時】【アタック時】[ターン1回]自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、≪リカバリー+1≫。",
                "【進化時】【攻擊時】［每回合1次］從最下面廢除1張我方馴獸師下面背面朝上的卡片，《復活+1》。",
                "【进化时】【攻击时】[每回合1次]可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并《恢复+1》。",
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
                "[Main] 1 of your opponent's Digimon gets -8000 DP until their turn ends. By trashing your top security card, it further gets -5000 DP.",
                "【メイン】相手のターン終了まで、相手のデジモン1体をDP-8000。自分のセキュリティを上から1枚破棄することで、このDPマイナス効果の数値-5000。",
                "【主要】在對方回合結束前，對方1隻數碼寶貝的DP值-8000。從我方安全區最上面廢除1張卡片，此DP值減少效果的數值-5000。",
                "【主要】直到对方的回合结束为止，对方1只数码宝贝的DP-8000。可丢弃我方安防区最上方的1张卡牌，并使此DP减少效果的数值再-5000。",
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
                stages: &LOCK,
            },
        ),
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &RECOVERY,
            },
        ),
    ],
    properties: &[Property::ArtsDigivolve],
    use_requirement: Some(use_requirement),
    dual: Some(DualSide {
        name: "豪ノ斬・叢時雨",
        colors: &[Color::Yellow],
        use_cost: CardNumber::new(4),
        option_effect: &[Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &DUAL_MAIN,
        })],
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-031-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-031-HOST",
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
        number: "T538-031-DELETE",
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
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static SOURCE: CardDef = CardDef {
        number: "T538-031-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        traits: &[TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T538-031-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        traits: &[TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T538-031-BIG",
        name: "Big",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(20000),
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &SOURCE, &TAMER, &BIG])
    }
    #[test]
    fn evolution_trashes_a_most_security_player_and_locks_a_tamer() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].security = vec![SecCard::down(FILL.number.into()); 2];
            g.players[1 - seat].security = vec![SecCard::down(FILL.number.into()); 4];
            g.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![TAMER.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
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
            assert_eq!(e.committed().players[1 - seat].security.len(), 3);
            assert_eq!(e.committed().players[seat].security.len(), 2);
            let b = CardBoard::test_full(e.game(), seat);
            assert!(b.restricted(&r, &b.test_reference(20), Restriction::Suspend));
            assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
        }
    }
    #[test]
    fn attack_pays_the_bottom_stored_card_before_recovering_once() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![TAMER.number.into()])
                    .with_stored_facedown(vec![FILL.number.into(), HOST.number.into()]),
            ];
            g.players[1 - seat].security = vec![SecCard::down(TAMER.number.into()); 5];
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
            assert_eq!(e.committed().players[seat].security.len(), 6);
            assert_eq!(
                e.committed().players[seat].battle[1].stored_facedown(),
                &[FILL.number.to_string()]
            );
            assert_eq!(e.committed().players[seat].trash[0], HOST.number);
        }
    }
    #[test]
    fn dual_pays_four_and_the_optional_cost_changes_only_the_selected_target() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![TAMER.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![BIG.number.into()]),
                Instance::new(21, vec![BIG.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            assert!(
                !crate::legal_actions(e.game(), &r)
                    .unwrap()
                    .iter()
                    .any(|a| matches!(a, Action::PlayFromHand { .. }))
            );
            let step = input(
                &mut e,
                &r,
                Ok(Action::UseOption {
                    player: seat,
                    hand_idx: 0,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().memory, if seat == 0 { 6 } else { -6 });
            assert_eq!(e.committed().players[seat].security.len(), 4);
            assert_eq!(crate::effective_dp(e.game(), &r, 20), 7000);
            assert_eq!(crate::effective_dp(e.game(), &r, 21), 20000);
            assert!(
                e.committed().players[seat]
                    .trash
                    .iter()
                    .any(|card| card.as_str() == CARD.number)
            );
        }
    }
    #[test]
    fn tied_most_security_cost_lets_the_controller_choose_either_player_before_locking() {
        let r = registry();
        for seat in 0..2 {
            for choose_own in [false, true] {
                let mut g = setup(seat);
                for p in &mut g.players {
                    p.security = vec![SecCard::down(FILL.number.into()); 3];
                }
                g.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![TAMER.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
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
                let mut selected = false;
                for _ in 0..24 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("cost choice");
                    let a = if d.prompt.label.as_ref() == Some(WHO.text()) {
                        selected = true;
                        let DecisionKind::ChooseMode { labels, .. } = d.kind.selection_kind()
                        else {
                            panic!("tied owner choice")
                        };
                        let wanted = if choose_own { OWN.text() } else { OPP.text() };
                        let ix = labels
                            .iter()
                            .position(|t| t == wanted)
                            .expect("both tied players offered");
                        Answer::Number(ix as i32)
                    } else if d.prompt.label.as_ref() == Some(RECOVER.text()) {
                        Answer::Optional(None)
                    } else if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                        Answer::Number(0)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert!(selected);
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if choose_own { 2 } else { 3 }
                );
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if choose_own { 3 } else { 2 }
                );
                let b = CardBoard::test_full(e.game(), seat);
                assert!(b.restricted(&r, &b.test_reference(20), Restriction::Suspend));
            }
        }
    }
    #[test]
    fn actual_evolution_then_attack_shares_the_stored_trash_recovery_use() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].security = vec![SecCard::down(FILL.number.into()); 2];
            g.players[seat].battle =
                vec![
                    Instance::new(1, vec![SOURCE.number.into()]),
                    Instance::new(2, vec![TAMER.number.into()])
                        .with_stored_facedown(vec![FILL.number.into(); 2]),
                ];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![TAMER.number.into()])];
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
            assert_eq!(e.committed().players[seat].security.len(), 3);
            assert_eq!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("Tamer")
                    .stored_facedown()
                    .len(),
                1
            );
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].security.len(), 3);
            assert_eq!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("still payable Tamer")
                    .stored_facedown()
                    .len(),
                1,
                "same shared frame cannot pay twice in one turn"
            );
        }
    }
}
