//! BT26-082 Ravemon / レイヴモン — digimon; purple; Lv.6; DP 12000; play cost 12.
//! Form: 究極体; Attribute: ワクチン種; Traits: サイボーグ型 / セイバーズ.
//! Digivolve: [{"colors": ["purple"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Crowmon]/Lv.5 w/[DATA SQUAD] trait: Cost 3
//! {Security} [End of Opponent's Turn] Play this card without paying the cost.[When Digivolving] [End of Attack] By deleting this Digimon or trashing 2 bottom face-down cards from under any of your Tamers, delete 1 of your opponent's highest DP Digimon.[On Deletion] Your opponent trashes 1 card in their hand. Then, if their hand has 7 or fewer cards, you may place this card face up as the bottom security card.(Rule) Trait: Has [Birdkin] Type.
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ヤタガラモン」/特徴「セイバーズ」を持つLv.5:コスト3
//! {セキュリティ}【相手のターン終了時】このカードをコストを支払わず登場させる。【進化時】【アタック終了時】このデジモンを消滅させるか、自分のテイマーの下にある裏向きのカードを下から2枚破棄することで、最もDPの高い相手のデジモン1体を消滅させる。【消滅時】相手は自身の手札1枚を破棄する。その後、相手の手札が7枚以下なら、このカードをセキュリティの下に表向きで置ける。〈ルール〉特徴:タイプ「鳥人型」を持つ。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「八咫鴉獸」/擁有「拯救隊」特徵Lv.5:消耗值3｛安全區｝【對方回合結束時】這張卡片不需耗費消耗值即可登場。【進化時】【攻擊結束時】消滅此數碼寶貝、或從最下面廢除2張我方馴獸師下面背面朝上的卡片，並消滅對方1隻DP值最高的數碼寶貝。【消滅時】對方廢除自身手牌1張。之後，若對方手牌在7張以下，可將這張卡片正面朝上放置在安全區下面。〈規則〉特徵:擁有「鳥人型」類型。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“八咫乌兽”/拥有“拯救队”特征的Lv.5：费用3
//! {安防}【对方的回合结束时】不支付费用登场此卡牌。
//! 【进化时】【攻击结束时】可消灭此数码宝贝，或丢弃我方驯兽师下方正面朝下的卡牌中最下方的2张，并消灭对方1只DP最高的数码宝贝。
//! 【消灭时】对方丢弃其1张手牌。此后，若对方持有的手牌不多于7张，则可以将此卡牌正面朝上置于安防区的最下方。
//! <规则>特征：拥有类型“鸟人型”。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7117, Q7118, Q7119, Q7120, Q7121, Q7122, Q7123.
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_082::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::Either {
        first: (&SELF, AlternativeCost::DeleteSelf),
        second: (
            &STORED,
            AlternativeCost::TrashOwnTamerStored {
                count: StoredAlternativeCount::Two,
            },
        ),
        prompt: &PAYMENT,
    },
    benefit: &EffectStage::Process(|ctx, _| {
        let ids = ctx.all_digimons(Filter::opponent_digimon());
        let max = CardNumber::highest(ids.iter().map(|i| ctx.dp(i)));
        let targets = ids
            .into_iter()
            .filter(|i| ctx.dp(i).equal_to(max))
            .collect();
        Ok(ctx
            .pick_from_iids_prompt(targets, 1, 1, &DELETE)?
            .first()
            .cloned()
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Delete { iid }])
            }))
    }),
});
static BOX: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    stages: &PAY,
};
static DELETION: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let p = 1 - ctx.controller;
        let n = u8::from(ctx.game.hand_len(p) > 0);
        Ok(vec![Op::TrashFromHand {
            player: p,
            indices: ctx.pick_cards_for_prompt(p, p, CardZone::Hand, n, n, &HAND)?,
        }])
    },
    next: &EffectStage::Process(|ctx, _| {
        if ctx.game.hand_len(1 - ctx.controller) > 7 {
            return Ok(Outcome::Nothing);
        }
        let Some(index) = ctx.source_trash_index() else {
            return Ok(Outcome::Nothing);
        };
        ctx.optional_selection(&SECURITY, |_| {
            Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
                player: ctx.controller,
                index,
                top: false,
                face_up: true,
            }]))
        })
        .map(|o| o.unwrap_or(Outcome::Nothing))
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT26-082",
    name: "レイヴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::CYBORG, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ヤタガラモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["セイバーズ"],
            level: Some(5),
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
                "{Security} [End of Opponent's Turn]",
                "{セキュリティ}【相手のターン終了時】",
                "｛安全區｝【對方回合結束時】",
                "{安防}【对方的回合结束时】",
            )),
            text: PromptText::new(
                "{Security} [End of Opponent's Turn] Play this card without paying the cost.",
                "{セキュリティ}【相手のターン終了時】このカードをコストを支払わず登場させる。",
                "｛安全區｝【對方回合結束時】這張卡片不需耗費消耗值即可登場。",
                "{安防}【对方的回合结束时】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [End of Attack]",
                "【進化時】【アタック終了時】",
                "【進化時】【攻擊結束時】",
                "【进化时】【攻击结束时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [End of Attack] By deleting this Digimon or trashing 2 bottom face-down cards from under any of your Tamers, delete 1 of your opponent's highest DP Digimon.",
                "【進化時】【アタック終了時】このデジモンを消滅させるか、自分のテイマーの下にある裏向きのカードを下から2枚破棄することで、最もDPの高い相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊結束時】消滅此數碼寶貝、或從最下面廢除2張我方馴獸師下面背面朝上的卡片，並消滅對方1隻DP值最高的數碼寶貝。",
                "【进化时】【攻击结束时】可消灭此数码宝贝，或丢弃我方驯兽师下方正面朝下的卡牌中最下方的2张，并消灭对方1只DP最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Your opponent trashes 1 card in their hand. Then, if their hand has 7 or fewer cards, you may place this card face up as the bottom security card.",
                "【消滅時】相手は自身の手札1枚を破棄する。その後、相手の手札が7枚以下なら、このカードをセキュリティの下に表向きで置ける。",
                "【消滅時】對方廢除自身手牌1張。之後，若對方手牌在7張以下，可將這張卡片正面朝上放置在安全區下面。",
                "【消灭时】对方丢弃其1张手牌。此后，若对方持有的手牌不多于7张，则可以将此卡牌正面朝上置于安防区的最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ctx
                        .security_slot()
                        .map_or(Outcome::Nothing, |(player, index)| {
                            Outcome::Sequence(vec![Op::PlaySecurityCardSelf { player, index }])
                        }))
                },
            },
        ),
        BOX.at(When::WhenDigivolving),
        BOX.at(When::EndOfAttack),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELETION,
            },
        ),
    ],
    rule_traits: &["鳥人型"],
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
        ..body("T539-082-FILL", 3, 1000)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Purple],
        traits: &[TypeTrait::DATA_SQUAD],
        ..body("T539-082-HOST", 5, 7000)
    };
    static STORE: CardDef = CardDef {
        number: "T539-082-STORE",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        ..body("T539-082-HIGH", 6, 15000)
    };
    static LOW: CardDef = CardDef {
        ..body("T539-082-LOW", 4, 4000)
    };
    static DELETER: CardDef = CardDef {
        number: "T539-082-DELETE",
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
        number: "T539-082-SEC",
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
        stored: bool,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if let DecisionKind::ChooseGrouped { combos, zones, .. } =
                d.kind.selection_kind()
            {
                Answer::Indices(
                    combos
                        .iter()
                        .find(|c| {
                            c.iter().any(|i| {
                                zones.get(*i)
                                    == Some(&if stored {
                                        CardZone::UnderTamer
                                    } else {
                                        CardZone::Battle
                                    })
                            })
                        })
                        .unwrap()
                        .clone(),
                )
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
    fn security_zone_plays_this_card_at_opponents_end_turn_but_stays_on_its_own_turn() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for opponent in [false, true] {
                let mut g = setup(if opponent { 1 - seat } else { seat });
                g.players[seat].security = vec![
                    SecCard::up(CARD.number.into()),
                    SecCard::down(SEC.number.into()),
                ];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, false, true);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == CARD.number)),
                    opponent
                );
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if opponent { 1 } else { 2 }
                );
            }
        }
    }
    #[test]
    fn actual_evolution_pays_self_or_two_stored_cards_and_deletes_one_highest_dp_tie() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &STORE, &HIGH, &LOW, &SEC]);
        for seat in 0..2 {
            for stored in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![HOST.number.into()]),
                        Instance::new(2, vec![STORE.number.into()])
                            .with_stored_facedown(vec![FILL.number.into(); 2]),
                    ];
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[1 - seat].battle = vec![
                        Instance::new(20, vec![HIGH.number.into()]),
                        Instance::new(21, vec![HIGH.number.into()]),
                        Instance::new(22, vec![LOW.number.into()]),
                    ];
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
                    finish(&mut e, &r, step, stored, accept);
                    assert_eq!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 20),
                        !accept
                    );
                    assert!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 21 || i.iid == 22)
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 2)
                            .unwrap()
                            .stored_facedown()
                            .len(),
                        if stored && accept { 0 } else { 2 }
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1),
                        stored || !accept
                    );
                }
            }
        }
    }
    #[test]
    fn deletion_opponent_discards_first_and_then_the_updated_seven_card_cap_controls_face_up_bottom_placement()
     {
        let r = Registry::new(vec![&CARD, &FILL, &DELETER, &SEC]);
        for seat in 0..2 {
            for count in [0, 8, 9] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![DELETER.number.into()])];
                g.players[1 - seat].hand = vec![FILL.number.into(); count];
                let mut e = Engine::new(g, &r);
                let mut step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                let mut chooser_seen = false;
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    if d.prompt.label.as_ref() == Some(HAND.text()) {
                        assert_eq!(d.chooser, 1 - seat);
                        chooser_seen = true
                    }
                    let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                        Answer::Number(0)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a)
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(chooser_seen, count > 0);
                assert_eq!(
                    e.committed().players[1 - seat].hand.len(),
                    count.saturating_sub(1)
                );
                let placed = count <= 8;
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    5 + usize::from(placed)
                );
                if placed {
                    assert!(e.committed().players[seat].security[0].faceup);
                    assert_eq!(
                        e.committed().players[seat].security[0]
                            .card
                            .number()
                            .as_str(),
                        CARD.number
                    );
                }
            }
        }
    }
    #[test]
    fn an_actual_attack_ends_before_ravemon_pays_and_deletes_the_highest_enemy() {
        let r = Registry::new(vec![&CARD, &FILL, &STORE, &HIGH, &LOW, &SEC]);
        for seat in 0..2 {
            for stored in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into()]),
                        Instance::new(2, vec![STORE.number.into()]).with_stored_facedown(
                            vec![FILL.number.into(); 2 * usize::from(stored)],
                        ),
                    ];
                    g.players[1 - seat].battle = vec![
                        Instance::new(20, vec![HIGH.number.into()]),
                        Instance::new(21, vec![LOW.number.into()]),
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
                    assert_eq!(e.committed().players[1 - seat].security.len(), 5);
                    if !accept {
                        let decision = e.decision().unwrap();
                        assert!(matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::ChooseGrouped { .. }
                        ));
                        let decline = if matches!(decision.kind, DecisionKind::Optional { .. }) {
                            Answer::Optional(None)
                        } else {
                            Answer::Indices(vec![])
                        };
                        step = answer(&mut e, &r, decline);
                    }
                    finish(&mut e, &r, step, stored, true);
                    let game = e.committed();
                    assert_eq!(game.players[1 - seat].security.len(), 4);
                    assert_eq!(
                        game.players[1 - seat].battle.iter().any(|i| i.iid == 20),
                        !accept
                    );
                    assert!(game.players[1 - seat].battle.iter().any(|i| i.iid == 21));
                    assert_eq!(
                        game.players[seat].battle.iter().any(|i| i.iid == 1),
                        !accept || stored
                    );
                    assert_eq!(
                        game.players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 2)
                            .unwrap()
                            .stored_facedown()
                            .len(),
                        if stored && !accept { 2 } else { 0 }
                    );
                }
            }
        }
    }
}
