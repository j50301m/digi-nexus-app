//! BT26-101 Cross Arts / クロスアーツ — option; white; play cost 4.
//! Form: None; Attribute: None; Traits: ADAMAS / TS.
//! Digivolve: [].
//! effect (en): ＜Use Req. ([TS] trait)＞ (Specified cards let you ignore color requirements.)[Main] If you have a Tamer with [Dan Yuki] or [Kanan Yuki] in its name, all of your [TS] trait Digimon gain ＜Blocker＞ and +3000 DP until your opponent's turn ends. Then, activate 1 of the effects below:・Delete 1 of your opponent's Digimon with as much DP as 1 of your [TS] trait Digimon or less.・1 of your [TS] trait Digimon unsuspends.
//! inherited_effect (en): none
//! security_effect (en): [Security] You may play 1 play cost 4 or lower [TS] trait card from your hand or trash without paying the cost.
//! effect (ja): ≪使用条件《特徴「TS」》≫（指定のカードで色条件を無視できる）【メイン】名称に「結城ダン」/「結城カナン」を含む自分のテイマーがいるなら、相手のターン終了まで、特徴「TS」を持つ自分のデジモン全ては≪ブロッカー≫を得て、DP+3000。その後、以下の効果から1つを発揮する。・特徴「TS」を持つ自分のデジモン1体のDP以下の相手のデジモン1体を消滅させる。・特徴「TS」を持つ自分のデジモン1体をアクティブにする。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】自分の手札/トラッシュから、特徴「TS」を持つ登場コスト4以下のカード1枚をコストを支払わず登場できる。
//! effect (zh-Hant): 《使用條件《「TS」特徵》》（以指定的卡片可以無視顏色條件）【主要】若場上存在我方名稱包含「結城丹」/「結城卡娜」的馴獸師，在對方回合結束前，我方全數擁有「TS」特徵的數碼寶貝獲得《格擋》、DP值+3000。之後，發揮以下其中1種効果。・消滅對方1隻DP值低於等於我方1隻擁有「TS」特徵的數碼寶貝的數碼寶貝。・將我方1隻擁有「TS」特徵的數碼寶貝置為活動狀態。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】從我方手牌/廢卡區中，1張擁有「TS」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。
//! effect (zh-Hans): 《使用条件《特征“TS”》》（我方存在指定的卡牌可以无视颜色条件）
//! 【主要】若我方场上存在名称中包含“结城丹”/“结城卡娜”的驯兽师，则直到对方的回合结束为止，我方所有拥有“TS”特征的数码宝贝获得《阻挡者》效果，且DP+3000。此后，发动以下的1个效果。
//! ·消灭对方1只DP不高于我方1只拥有“TS”特征的数码宝贝DP的数码宝贝。
//! ·将我方1只拥有“TS”特征的数码宝贝转换为活跃状态。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“TS”特征且登场费用不高于4的卡牌。
//! Q&A: Q7182.
use crate::card_query::catalog::bt26_101 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_101::*;
fn buff(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    if !ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && (query::DAN.matches(&d) || query::KANAN.matches(&d)))
    }) {
        return Ok(vec![]);
    }
    let ids = ctx.all_digimons(Filter::your_digimon().with_trait(&query::GRANT_TS));
    let mut ops = ids
        .iter()
        .cloned()
        .map(|iid| Op::ModifyDp {
            iid,
            delta: 3000,
            duration: until_their_turn_end(ctx),
        })
        .collect::<Vec<_>>();
    ops.push(Op::GrantKeyword {
        targets: ids,
        keyword: Kw::Blocker,
        duration: until_their_turn_end(ctx),
    });
    Ok(ops)
}
fn choose(ctx: &Ctx) -> RunResult {
    if ctx.pick_mode_prompt(&[&DELETE_MODE, &UNSUSPEND_MODE], &MODE)? == 0 {
        let own = ctx.all_digimons(Filter::your_digimon().with_trait(&query::PICK_TS));
        let Some(host) = ctx
            .pick_from_iids_prompt(own, 1, 1, &HOST)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let cap = ctx.dp(&host);
        let ids = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|i| ctx.dp(i).at_most(cap))
            .collect();
        Ok(ctx
            .pick_from_iids_prompt(ids, 1, 1, &DELETE)?
            .first()
            .cloned()
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Delete { iid }])
            }))
    } else {
        Ok(ctx
            .pick_digimon_prompt(
                Filter::your_digimon().with_trait(&query::PICK_TS),
                false,
                &UNSUSPEND,
            )?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Unsuspend { iid }])
            }))
    }
}
static MAIN: EffectStage = EffectStage::Then {
    run: |ctx, _| buff(ctx),
    next: &EffectStage::Process(|ctx, _| choose(ctx)),
};
fn use_requirement(card: &FieldCard<'_>) -> bool {
    (card.is_digimon() || card.is_tamer()) && query::USE_TS.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-101",
    name: "クロスアーツ",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::ADAMAS, TypeTrait::TS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] If you have a Tamer with [Dan Yuki] or [Kanan Yuki] in its name, all of your [TS] trait Digimon gain ＜Blocker＞ and +3000 DP until your opponent's turn ends. Then, activate 1 of the effects below:・Delete 1 of your opponent's Digimon with as much DP as 1 of your [TS] trait Digimon or less.・1 of your [TS] trait Digimon unsuspends.",
                "【メイン】名称に「結城ダン」/「結城カナン」を含む自分のテイマーがいるなら、相手のターン終了まで、特徴「TS」を持つ自分のデジモン全ては≪ブロッカー≫を得て、DP+3000。その後、以下の効果から1つを発揮する。・特徴「TS」を持つ自分のデジモン1体のDP以下の相手のデジモン1体を消滅させる。・特徴「TS」を持つ自分のデジモン1体をアクティブにする。",
                "【主要】若場上存在我方名稱包含「結城丹」/「結城卡娜」的馴獸師，在對方回合結束前，我方全數擁有「TS」特徵的數碼寶貝獲得《格擋》、DP值+3000。之後，發揮以下其中1種効果。・消滅對方1隻DP值低於等於我方1隻擁有「TS」特徵的數碼寶貝的數碼寶貝。・將我方1隻擁有「TS」特徵的數碼寶貝置為活動狀態。",
                "【主要】若我方场上存在名称中包含“结城丹”/“结城卡娜”的驯兽师，则直到对方的回合结束为止，我方所有拥有“TS”特征的数码宝贝获得《阻挡者》效果，且DP+3000。此后，发动以下的1个效果。\n·消灭对方1只DP不高于我方1只拥有“TS”特征的数码宝贝DP的数码宝贝。\n·将我方1只拥有“TS”特征的数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 play cost 4 or lower [TS] trait card from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴「TS」を持つ登場コスト4以下のカード1枚をコストを支払わず登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「TS」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“TS”特征且登场费用不高于4的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(
                        ctx,
                        &[Zone::Hand, Zone::Trash],
                        |d| d.printed_play_cost().at_most(4) && query::SEC_TS.matches(&d),
                        &PLAY,
                    )
                },
            },
        ),
    ],
    use_requirement: Some(use_requirement),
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
        ..body("T539-101-FILL", 3, 1000)
    };
    static TS: CardDef = CardDef {
        traits: &[TypeTrait::TS],
        ..body("T539-101-TS", 4, 4000)
    };
    static DAN: CardDef = CardDef {
        number: "T539-101-DAN",
        name: "結城ダン＆結城カナン",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        ..body("T539-101-TARGET", 5, 6000)
    };
    static HIGH: CardDef = CardDef {
        ..body("T539-101-HIGH", 5, 9000)
    };
    static RECRUIT: CardDef = CardDef {
        number: "T539-101-RECRUIT",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::TS],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static COSTLY: CardDef = CardDef {
        number: "T539-101-COSTLY",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::TS],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-101-SEC",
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
    fn actual_use_applies_named_tamer_buff_before_dp_comparison_and_otherwise_still_resolves_the_mode()
     {
        let r = Registry::new(vec![&CARD, &FILL, &TS, &DAN, &TARGET, &HIGH, &SEC]);
        for seat in 0..2 {
            for named in [false, true] {
                for unsuspend in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![TS.number.into()]).with_suspended(true),
                        Instance::new(2, vec![if named { DAN.number } else { SEC.number }.into()]),
                    ];
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[1 - seat].battle = vec![
                        Instance::new(20, vec![TARGET.number.into()]),
                        Instance::new(21, vec![HIGH.number.into()]),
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
                    for _ in 0..48 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let d = e.decision().unwrap();
                        let a = if d.prompt.label.as_ref() == Some(MODE.text()) {
                            Answer::Number(i32::from(unsuspend))
                        } else {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        };
                        step = answer(&mut e, &r, a)
                    }
                    assert_eq!(step, StepResult::Idle);
                    assert_eq!(
                        crate::effective_dp(e.game(), &r, 1),
                        if named { 7000 } else { 4000 }
                    );
                    assert_eq!(
                        crate::has_keyword(e.game(), &r, 1, Property::Blocker),
                        named
                    );
                    assert_eq!(e.committed().players[seat].battle[0].suspended, !unsuspend);
                    assert_eq!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 20),
                        unsuspend || !named
                    );
                    assert!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 21)
                    );
                    assert_eq!(e.committed().memory, if seat == 0 { 6 } else { -6 });
                }
            }
        }
    }
    #[test]
    fn security_plays_only_ts_cost_four_or_lower_from_hand_or_trash() {
        let r = Registry::new(vec![&CARD, &FILL, &RECRUIT, &COSTLY, &SEC]);
        for seat in 0..2 {
            for trash in [false, true] {
                for valid in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(1 - seat);
                        g.players[seat].security = vec![SecCard::down(CARD.number.into())];
                        if trash {
                            g.players[seat].trash =
                                vec![if valid { RECRUIT.number } else { COSTLY.number }.into()]
                        } else {
                            g.players[seat].hand =
                                vec![if valid { RECRUIT.number } else { COSTLY.number }.into()]
                        }
                        g.players[1 - seat].battle =
                            vec![Instance::new(20, vec![FILL.number.into()])];
                        let mut e = Engine::new(g, &r);
                        let step = input(
                            &mut e,
                            &r,
                            Ok(Action::Attack {
                                attacker: 20,
                                target: crate::AttackTargetData::Player,
                            }),
                        );
                        finish(&mut e, &r, step, accept);
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == RECRUIT.number)),
                            valid && accept
                        );
                    }
                }
            }
        }
    }
}
