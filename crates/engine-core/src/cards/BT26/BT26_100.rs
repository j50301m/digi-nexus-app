//! BT26-100 Dark Field / ダーク・フィールド — option; purple / black; play cost 3.
//! Form: None; Attribute: None; Traits: タイタン族 / TS.
//! Digivolve: [].
//! effect (en): While you have no face-up security cards, you can ignore this card's color requirements.{Security} [All Turns] All of your [Titan] trait Digimon gain ＜Blocker＞. While you have a Digimon with [Plutomon] or [Titamon] in its name, they also get +3000 DP.[Main] Add your bottom security card to the hand and place this card face up as the bottom security card. Then, you may play 1 level 4 or lower [Titan] trait card from your hand or trash without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): [Security] You may play 1 level 4 or lower [Titan] trait Digimon card from your hand or trash without paying the cost.
//! effect (ja): 自分の表向きのセキュリティがない間、このカードは色条件を無視できる。{セキュリティ}【お互いのターン】特徴「タイタン族」を持つ自分のデジモン全ては≪ブロッカー≫を得る。名称に「プルートモン」/「タイタモン」を含む自分のデジモンがいる間、加えてDP+3000。【メイン】自分のセキュリティを下から1枚手札に加え、このカードをセキュリティの下に表向きで置く。その後、自分の手札/トラッシュから、特徴「タイタン族」を持つLv.4以下のカード1枚をコストを支払わず登場できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】自分の手札/トラッシュから、特徴「タイタン族」を持つLv.4以下のデジモンカード1枚をコストを支払わず登場できる。
//! effect (zh-Hant): 在我方安全區沒有正面朝上的卡片時，這張卡片可無視顏色條件。｛安全區｝【雙方回合】我方全數擁有「泰坦族」特徵的數碼寶貝獲得《格擋》。場上存在我方名稱包含「普路托獸」/「泰坦獸」的數碼寶貝時，再加DP值+3000。【主要】從我方安全區最下面將1張卡片加入手牌、將這張卡片正面朝上放置在安全區下面。之後，從我方手牌/廢卡區中，1張擁有「泰坦族」特徵Lv.4以下的卡片不需耗費消耗值即可登場。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】從我方手牌/廢卡區中，1張擁有「泰坦族」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。
//! effect (zh-Hans): 我方场上不存在正面朝上的安防卡牌期间，此卡牌可以无视颜色条件。
//! {安防}【双方的回合】我方所有拥有“泰坦族”特征的数码宝贝获得《阻挡者》效果。我方场上存在名称中包含“普路托兽”/“泰坦兽”的数码宝贝期间，追加DP+3000。
//! 【主要】将我方安防区最下方的1张卡牌加入手牌，并将此卡牌正面朝上置于安防区的最下方。此后，可以从我方的手牌/废弃区中，不支付费用登场1张拥有“泰坦族”特征且等级不高于Lv.4的卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“泰坦族”特征且等级不高于Lv.4的数码宝贝卡牌。
//! Q&A: Q7174, Q7175, Q7176, Q7177, Q7178, Q7179, Q7180, Q7181.
use crate::card_query::catalog::bt26_100 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_100::*;
fn family(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && query::AURA_TITAN.matches(d)
}
fn named(ctx: &PersistentCtx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
            d.is_digimon() && (query::PLUTO.matches(&d) || query::TITA.matches(&d))
        })
    })
}
static MAIN: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops = vec![];
        if ctx.game.security_len(ctx.controller) > 0 {
            ops.push(Op::MoveToHand {
                player: ctx.controller,
                zone: CardZone::Security,
                indices: vec![0],
            })
        }
        ops.push(Op::PlaceThisCardFaceUpOnSecurityBottom);
        Ok(ops)
    },
    next: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(
            pick_free_play_from_zones_offered(
                ctx,
                &[Zone::Hand, Zone::Trash],
                |d| d.printed_level().at_most(4) && query::PLAY_TITAN.matches(&d),
                &PLAY,
            )?
            .into_iter()
            .collect(),
        ))
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT26-100",
    name: "ダーク・フィールド",
    card_type: CardType::Option,
    colors: &[Color::Purple, Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::TITAN, TypeTrait::TS],
    effect_texts: &[
        EffectText {
            passive: &[
                PassiveEffectRef::Persistent(0),
                PassiveEffectRef::Persistent(1),
            ],
            id: "security-aura",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Security} [All Turns]",
                "{セキュリティ}【お互いのターン】",
                "｛安全區｝【雙方回合】",
                "{安防}【双方的回合】",
            )),
            text: PromptText::new(
                "{Security} [All Turns] All of your [Titan] trait Digimon gain ＜Blocker＞. While you have a Digimon with [Plutomon] or [Titamon] in its name, they also get +3000 DP.",
                "{セキュリティ}【お互いのターン】特徴「タイタン族」を持つ自分のデジモン全ては≪ブロッカー≫を得る。名称に「プルートモン」/「タイタモン」を含む自分のデジモンがいる間、加えてDP+3000。",
                "｛安全區｝【雙方回合】我方全數擁有「泰坦族」特徵的數碼寶貝獲得《格擋》。場上存在我方名稱包含「普路托獸」/「泰坦獸」的數碼寶貝時，再加DP值+3000。",
                "{安防}【双方的回合】我方所有拥有“泰坦族”特征的数码宝贝获得《阻挡者》效果。我方场上存在名称中包含“普路托兽”/“泰坦兽”的数码宝贝期间，追加DP+3000。",
            ),
        },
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
                "[Main] Add your bottom security card to the hand and place this card face up as the bottom security card. Then, you may play 1 level 4 or lower [Titan] trait card from your hand or trash without paying the cost.",
                "【メイン】自分のセキュリティを下から1枚手札に加え、このカードをセキュリティの下に表向きで置く。その後、自分の手札/トラッシュから、特徴「タイタン族」を持つLv.4以下のカード1枚をコストを支払わず登場できる。",
                "【主要】從我方安全區最下面將1張卡片加入手牌、將這張卡片正面朝上放置在安全區下面。之後，從我方手牌/廢卡區中，1張擁有「泰坦族」特徵Lv.4以下的卡片不需耗費消耗值即可登場。",
                "【主要】将我方安防区最下方的1张卡牌加入手牌，并将此卡牌正面朝上置于安防区的最下方。此后，可以从我方的手牌/废弃区中，不支付费用登场1张拥有“泰坦族”特征且等级不高于Lv.4的卡牌。",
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
                "[Security] You may play 1 level 4 or lower [Titan] trait Digimon card from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴「タイタン族」を持つLv.4以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「泰坦族」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“泰坦族”特征且等级不高于Lv.4的数码宝贝卡牌。",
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
                        |d| {
                            d.is_digimon_card()
                                && d.printed_level().at_most(4)
                                && query::SEC_TITAN.matches(&d)
                        },
                        &PLAY,
                    )
                },
            },
        ),
    ],
    color_waiver: Some(|ctx| ctx.game.security_face_up(ctx.controller).next().is_none()),
    persistent: &[
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(family),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        },
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(family),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: named,
                grants: &[Modifier::Dp(3000)],
            },
        },
    ],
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
        ..body("T539-100-FILL", 3, 1000)
    };
    static TITAN: CardDef = CardDef {
        traits: &[TypeTrait::TITAN],
        colors: &[Color::Green],
        play_cost: CardNumber::new(4),
        ..body("T539-100-TITAN", 4, 4000)
    };
    static NAMED: CardDef = CardDef {
        name: "ゾンビプルートモン",
        ..body("T539-100-NAMED", 6, 12000)
    };
    static HIGH: CardDef = CardDef {
        traits: &[TypeTrait::TITAN],
        play_cost: CardNumber::new(5),
        ..body("T539-100-HIGH", 5, 7000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-100-SEC",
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
    fn real_use_places_face_up_security_then_can_play_the_just_added_bottom_card_free() {
        let r = Registry::new(vec![&CARD, &FILL, &TITAN, &HIGH, &SEC]);
        for seat in 0..2 {
            for empty in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[seat].security = if empty {
                        vec![]
                    } else {
                        vec![
                            SecCard::down(TITAN.number.into()),
                            SecCard::down(SEC.number.into()),
                        ]
                    };
                    let mut e = Engine::new(g, &r);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::UseOption {
                            player: seat,
                            hand_idx: 0,
                        }),
                    );
                    finish(&mut e, &r, step, accept);
                    assert_eq!(
                        e.committed().players[seat].security.len(),
                        if empty { 1 } else { 2 }
                    );
                    assert!(e.committed().players[seat].security[0].faceup);
                    assert_eq!(
                        e.committed().players[seat].security[0]
                            .card
                            .number()
                            .as_str(),
                        CARD.number
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.stack_top().is_some_and(|c| c == TITAN.number)),
                        !empty && accept
                    );
                    assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
                }
            }
        }
    }
    #[test]
    fn face_up_security_aura_is_live_on_both_turns_and_named_digimon_controls_only_the_dp_bonus() {
        let r = Registry::new(vec![&CARD, &FILL, &TITAN, &NAMED, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for named in [false, true] {
                    for face_up in [false, true] {
                        let mut g = setup(if own_turn { seat } else { 1 - seat });
                        g.players[seat].security = vec![if face_up {
                            SecCard::up(CARD.number.into())
                        } else {
                            SecCard::down(CARD.number.into())
                        }];
                        g.players[seat].battle = vec![
                            Instance::new(1, vec![TITAN.number.into()]),
                            Instance::new(
                                2,
                                vec![if named { NAMED.number } else { FILL.number }.into()],
                            ),
                        ];
                        let e = Engine::new(g, &r);
                        assert_eq!(
                            crate::has_keyword(e.game(), &r, 1, Property::Blocker),
                            face_up
                        );
                        assert_eq!(
                            crate::effective_dp(e.game(), &r, 1),
                            4000 + 3000 * i32::from(face_up && named)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn security_effect_plays_only_a_titan_digimon_with_a_level_at_most_four() {
        let r = Registry::new(vec![&CARD, &FILL, &TITAN, &HIGH, &SEC]);
        for seat in 0..2 {
            for valid in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].security = vec![SecCard::down(CARD.number.into())];
                g.players[seat].trash = vec![if valid { TITAN.number } else { HIGH.number }.into()];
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
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == TITAN.number)),
                    valid
                );
            }
        }
    }
    #[test]
    fn a_titan_uses_the_face_up_security_granted_blocker_in_an_actual_opponent_attack() {
        let r = Registry::new(vec![&CARD, &FILL, &TITAN, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].security = vec![
                SecCard::up(CARD.number.into()),
                SecCard::down(SEC.number.into()),
            ];
            g.players[seat].battle = vec![Instance::new(1, vec![TITAN.number.into()])];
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
            assert_eq!(e.committed().players[seat].security.len(), 2);
            assert!(e.committed().players[seat].battle[0].suspended);
            assert!(e.committed().players[1 - seat].battle.is_empty());
        }
    }
    #[test]
    fn the_named_face_up_security_dp_bonus_changes_a_real_battle_result() {
        static FOE: CardDef = CardDef {
            ..body("T539-100-FOE", 5, 6000)
        };
        let r = Registry::new(vec![&CARD, &FILL, &TITAN, &NAMED, &FOE, &SEC]);
        for seat in 0..2 {
            for face_up in [false, true] {
                for named in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].security = vec![if face_up {
                        SecCard::up(CARD.number.into())
                    } else {
                        SecCard::down(CARD.number.into())
                    }];
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![TITAN.number.into()]),
                        Instance::new(
                            2,
                            vec![if named { NAMED.number } else { FILL.number }.into()],
                        ),
                    ];
                    g.players[1 - seat].battle =
                        vec![Instance::new(20, vec![FOE.number.into()]).with_suspended(true)];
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
                    let boosted = face_up && named;
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1),
                        boosted
                    );
                    assert_eq!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 20),
                        !boosted
                    );
                    assert_eq!(e.committed().players[seat].security.len(), 1);
                    assert_eq!(e.committed().players[1 - seat].security.len(), 5);
                }
            }
        }
    }
}
