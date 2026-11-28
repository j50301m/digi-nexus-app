//! BT26-075 ScourgeChiropmon / スカージキロプモン — digimon; purple / yellow; Lv.5; DP 8000; play cost absent (D).
//! Form: 完全体; Attribute: ウィルス種; Traits: マシーン型 / グローイングドーン / ビートブレイク.
//! Digivolve: [{"colors": ["purple", "yellow"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[Glowing Dawn] trait: Cost 3
//! ＜Execute＞ ＜Ascension＞ (When this Digimon is deleted, you may place this card as the top security card.)[Security] [On Deletion] By trashing the bottom face-down card from under any of your Tamers, you may play 1 [Glowing Dawn] trait card with a play cost of 5 or less from your trash without paying the cost.
//! [DUAL Effect] ＜Use Req. ([Glowing Dawn] trait)＞ (Specified cards let you ignore color requirements.) [Main] Delete 1 of your opponent's Digimon with the lowest level.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「グローイングドーン」を持つLv.4:コスト3
//! ≪エグゼキュート≫≪天昇≫（このデジモンが消滅したとき、このカードをセキュリティの上に置ける）【セキュリティ】【消滅時】自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、自分のトラッシュから、特徴「グローイングドーン」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。
//! [デュアル効果] ≪使用条件《特徴「グローイングドーン」》≫（指定のカードで色条件を無視できる）【メイン】最もLv.の低い相手のデジモン1体を消滅させる。
//! [デュアルルール] ≪アーツ進化≫（使用後、破棄する代わりに自分のカードをこのカードにコストを支払わず進化できる）
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「灼熱黎明」特徵Lv.4:消耗值3《執行》《昇天》（此數碼寶貝消滅時，可將這張卡片放置在安全區上面）
//! [DUAL顔色]紫[DUAL消耗値]4《使用條件《「灼熱黎明」特徵》》（以指定的卡片可以無視顏色條件）【主要】消滅對方1隻Lv.最低的數碼寶貝。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】【消滅時】從最下面廢除1張我方馴獸師下面背面朝上的卡片，從我方廢卡區中，1張擁有「灼熱黎明」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。
//! effect (zh-Hans): 〔进化〕拥有“光辉黎明”特征的Lv.4：费用3
//! 《处决》《升天》（当此数码宝贝被消灭时，可以将此卡牌置于安防区的最上方）
//! 【安防】【消灭时】可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以从我方的废弃区中，不支付费用登场1张拥有“光辉黎明”特征且登场费用不高于5的卡牌。
//! 选项：绝望爆裂
//! 《使用条件《特征“光辉黎明”》》（我方存在指定的卡牌可以无视颜色条件）
//! 【主要】消灭对方1只Lv.数值最低的数码宝贝。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7100, Q7101, Q7102, Q7103.
use crate::card_query::catalog::bt26_075 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_075::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(
            pick_free_play_from_zones_offered(
                ctx,
                &[Zone::Trash],
                |d| d.printed_play_cost().at_most(5) && query::PLAY_GD.matches(&d),
                &PLAY,
            )?
            .into_iter()
            .collect(),
        ))
    }),
});
fn dual(ctx: &Ctx) -> RunResult {
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    let min = CardNumber::lowest(ids.iter().map(|i| ctx.level(i)));
    if !min.exists() {
        return Ok(Outcome::Nothing);
    }
    let ids = ids
        .into_iter()
        .filter(|i| ctx.level(i).equal_to(min))
        .collect();
    Ok(ctx
        .pick_from_iids_prompt(ids, 1, 1, &DELETE)?
        .first()
        .cloned()
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}
fn use_requirement(card: &FieldCard<'_>) -> bool {
    (card.is_digimon() || card.is_tamer()) && query::USE_GD.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-075",
    name: "スカージキロプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[
        TypeTrait::MACHINE,
        TypeTrait::GLOWING_DAWN,
        TypeTrait::BEATBREAK,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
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
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Execute＞ ＜Ascension＞ (When this Digimon is deleted, you may place this card as the top security card.)",
                "≪エグゼキュート≫≪天昇≫（このデジモンが消滅したとき、このカードをセキュリティの上に置ける）",
                "《執行》《昇天》（此數碼寶貝消滅時，可將這張卡片放置在安全區上面）",
                "《处决》《升天》（当此数码宝贝被消灭时，可以将此卡牌置于安防区的最上方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Security] [On Deletion]",
                "【セキュリティ】【消滅時】",
                "【安全區】【消滅時】",
                "【安防】【消灭时】",
            )),
            text: PromptText::new(
                "[Security] [On Deletion] By trashing the bottom face-down card from under any of your Tamers, you may play 1 [Glowing Dawn] trait card with a play cost of 5 or less from your trash without paying the cost.",
                "【セキュリティ】【消滅時】自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、自分のトラッシュから、特徴「グローイングドーン」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。",
                "【安全區】【消滅時】從最下面廢除1張我方馴獸師下面背面朝上的卡片，從我方廢卡區中，1張擁有「灼熱黎明」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
                "【安防】【消灭时】可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以从我方的废弃区中，不支付费用登场1张拥有“光辉黎明”特征且登场费用不高于5的卡牌。",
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
                "[Main] Delete 1 of your opponent's Digimon with the lowest level.",
                "【メイン】最もLv.の低い相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻Lv.最低的數碼寶貝。",
                "【主要】消灭对方1只Lv.数值最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
    ],
    properties: &[
        Property::Execute,
        Property::Ascension,
        Property::ArtsDigivolve,
    ],
    use_requirement: Some(use_requirement),
    dual: Some(DualSide {
        name: "デスペアブラスト",
        colors: &[Color::Purple],
        use_cost: CardNumber::new(4),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dual(ctx),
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
        ..body("T539-075-FILL", 3, 1000)
    };
    static STORE: CardDef = CardDef {
        number: "T539-075-STORE",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static RECRUIT: CardDef = CardDef {
        number: "T539-075-RECRUIT",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::GLOWING_DAWN],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        ..body("T539-075-LOW", 3, 3000)
    };
    static HIGH: CardDef = CardDef {
        ..body("T539-075-HIGH", 5, 6000)
    };
    static DELETER: CardDef = CardDef {
        number: "T539-075-DELETE",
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
        number: "T539-075-SEC",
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
        accept: bool,
        ascension_first: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                let n = if ascension_first {
                    options
                        .iter()
                        .position(|o| o.keyword.as_deref() == Some("Ascension"))
                        .unwrap_or(0)
                } else {
                    options
                        .iter()
                        .position(|o| o.keyword.is_none())
                        .unwrap_or(0)
                };
                Answer::Number(n as i32)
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
    fn q7100_ascension_first_departs_the_other_pending_box_but_reviving_first_can_finish_both() {
        let r = Registry::new(vec![&CARD, &FILL, &STORE, &RECRUIT, &DELETER, &SEC]);
        for seat in 0..2 {
            for ascension_first in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(2, vec![STORE.number.into()])
                        .with_stored_facedown(vec![FILL.number.into()]),
                ];
                g.players[seat].trash = vec![RECRUIT.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![DELETER.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                finish(&mut e, &r, step, true, ascension_first);
                assert_eq!(e.committed().players[seat].security.len(), 6);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == RECRUIT.number)),
                    !ascension_first
                );
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap()
                        .stored_facedown()
                        .len(),
                    usize::from(ascension_first)
                );
            }
        }
    }
    #[test]
    fn security_pays_stored_cost_and_revives_before_the_revealed_digimon_battle() {
        let r = Registry::new(vec![&CARD, &FILL, &STORE, &RECRUIT, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].security = vec![SecCard::down(CARD.number.into())];
                g.players[seat].battle = vec![
                    Instance::new(2, vec![STORE.number.into()])
                        .with_stored_facedown(vec![FILL.number.into()]),
                ];
                g.players[seat].trash = vec![RECRUIT.number.into()];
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
                finish(&mut e, &r, step, accept, false);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == RECRUIT.number)),
                    accept
                );
                assert!(e.committed().players[1 - seat].battle.is_empty());
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap()
                        .stored_facedown()
                        .len(),
                    usize::from(!accept)
                );
            }
        }
    }
    #[test]
    fn actual_dual_use_pays_four_and_deletes_one_lowest_level_tie() {
        let r = Registry::new(vec![&CARD, &FILL, &STORE, &LOW, &HIGH, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![STORE.number.into()])];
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
                Ok(Action::UseOption {
                    player: seat,
                    hand_idx: 0,
                }),
            );
            finish(&mut e, &r, step, true, false);
            assert_eq!(e.committed().players[1 - seat].battle.len(), 2);
            assert!(
                !e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert_eq!(e.committed().memory, if seat == 0 { 6 } else { -6 });
        }
    }

    #[test]
    fn printed_execute_attacks_an_unsuspended_enemy_at_turn_end_without_checking_security() {
        let r = Registry::new(vec![&CARD, &LOW, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![LOW.number.into()])];
            let mut e = Engine::new(g, &r);
            let mut step = input(&mut e, &r, Ok(Action::Pass));
            for _ in 0..64 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let decision = e.decision().unwrap();
                let choice = if let DecisionKind::ChooseMode { target_iids, .. } =
                    decision.kind.selection_kind()
                {
                    Answer::Number(
                        target_iids
                            .iter()
                            .position(|target| *target == Some(20))
                            .unwrap_or(0) as i32,
                    )
                } else if matches!(decision.kind, DecisionKind::ChoosePendingEffect { .. }) {
                    Answer::Number(0)
                } else if decision.prompt.intent == PickIntent::Block {
                    Answer::Iids(vec![])
                } else {
                    crate::card_test_choices::first_complete_selection(&decision.kind)
                };
                step = answer(&mut e, &r, choice);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(e.committed().players[1 - seat].battle.is_empty());
            assert!(
                e.committed().players[1 - seat]
                    .trash
                    .iter()
                    .any(|n| n == LOW.number)
            );
            assert_eq!(e.committed().players[1 - seat].security.len(), 5);
            assert_eq!(e.committed().turn, 1 - seat);
        }
    }
}
