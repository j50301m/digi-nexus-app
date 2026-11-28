//! BT26-018 Sangomon / サンゴモン — digimon; blue; Lv.3; DP 1000; play cost 3.
//! Form: 成長期; Attribute: データ種; Traits: 軟体型 / DS.
//! Digivolve: [{"colors": ["blue"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[DS] trait: Cost 0
//! [When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Aqua] or [Sea Animal] in any of its traits or 1 card with the [DS] trait among them to the hand. Return the rest to the bottom of the deck. Then, trash the bottom digivolution card of 1 of your opponent's Digimon.(Rule) Trait: Has [Aquatic] Type.
//! inherited_effect (en): ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「DS」を持つLv.2:コスト0
//! 【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「水棲」を含むか特徴「DS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、相手のデジモン1体の進化元を下から1枚破棄する。〈ルール〉特徴:タイプ「水棲型」を持つ。
//! inherited_effect (ja): ≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルで消滅しない）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「DS」特徵Lv.2:消耗值0【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張含有「水棲」特徵或擁有「DS」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，從最下面廢除對方1隻數碼寶貝的進化元卡1張。〈規則〉特徵:擁有「水棲型」類型。
//! inherited_effect (zh-Hant): 《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“DS”特征的Lv.2：费用0
//! 【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“水栖”或拥有“DS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，丢弃对方1只数码宝贝最下方的1张进化源。
//! <规则>特征：拥有类型“水栖型”。
//! inherited_effect (zh-Hans): 《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_018 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_018::*;
fn trash(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                iid,
                count: Declared::Fixed(1),
            }])
        }))
}
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, a| {
            let Some(batch) = a.reveal_batch(0) else {
                return trash(ctx);
            };
            let revealed = ctx.revealed(&batch);
            let picks = pick_cards_from_revealed_where(
                ctx,
                &revealed,
                |d| d.matches_trait(&query::AQUATIC) || d.matches_trait(&query::DS),
                1,
                1,
                &SEARCH,
            )?;
            Ok(Outcome::then_sequence(
                vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(picks)],
                    rest: RevealRemainder::DeckBottom,
                }],
                |ctx, _| trash(ctx),
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-018",
    name: "サンゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::MOLLUSK, TypeTrait::DS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["DS"],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Aqua] or [Sea Animal] in any of its traits or 1 card with the [DS] trait among them to the hand. Return the rest to the bottom of the deck. Then, trash the bottom digivolution card of 1 of your opponent's Digimon.",
                "【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「水棲」を含むか特徴「DS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、相手のデジモン1体の進化元を下から1枚破棄する。",
                "【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張含有「水棲」特徵或擁有「DS」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
                "【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“水栖”或拥有“DS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，丢弃对方1只数码宝贝最下方的1张进化源。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)",
                "≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルで消滅しない）",
                "《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）",
                "《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal(ctx),
            },
        ),
    ],
    rule_traits: &["水棲型"],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-018-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-018-HOST",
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
        number: "T538-018-DELETE",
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
                match d.kind.selection_kind() {
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(
                        constraints
                            .complete_order(selected, selected)
                            .expect("displayed complete return order"),
                    ),
                    _ => crate::card_test_choices::first_complete_selection(&d.kind),
                }
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty(), "{:?}", e.refusals());
    }

    static AQUATIC: CardDef = CardDef {
        number: "T538-018-AQ",
        name: "Aquatic",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        traits: &[TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    static MOVER: CardDef = CardDef {
        number: "T538-018-MOVE",
        name: "Mover",
        card_type: CardType::Digimon,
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
                    Ok(Outcome::Sequence(vec![Op::MoveBreedingToBattle {
                        player: ctx.controller,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BOSS: CardDef = CardDef {
        number: "T538-018-BOSS",
        name: "Boss",
        card_type: CardType::Digimon,
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        ..CardDef::EMPTY
    };
    #[test]
    fn play_and_moving_search_then_trash_bottom_even_without_search_matches() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &AQUATIC, &MOVER, &BOSS]);
        for seat in 0..2 {
            for moving in [false, true] {
                for found in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].deck = vec![FILL.number.into(); 9];
                    g.players[seat].deck.extend(vec![
                        FILL.number.into(),
                        FILL.number.into(),
                        if found { AQUATIC.number } else { FILL.number }.into(),
                    ]);
                    g.players[1 - seat].battle = vec![Instance::new(
                        20,
                        vec![FILL.number.into(), HOST.number.into()],
                    )];
                    if moving {
                        g.players[seat].breeding = vec![Instance::new(1, vec![CARD.number.into()])];
                        g.players[seat].battle = vec![Instance::new(2, vec![MOVER.number.into()])];
                    } else {
                        g.players[seat].hand = vec![CARD.number.into()];
                    }
                    let mut e = Engine::new(g, &r);
                    let a = if moving {
                        Action::ActivateMain { iid: 2 }
                    } else {
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    };
                    let step = input(&mut e, &r, Ok(a));
                    finish(&mut e, &r, step, true);
                    assert_eq!(e.committed().players[seat].hand.len(), usize::from(found));
                    if found {
                        assert_eq!(e.committed().players[seat].hand[0], AQUATIC.number);
                    }
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        12 - usize::from(found)
                    );
                    assert_eq!(
                        e.committed().players[1 - seat].battle[0].stack(),
                        vec![HOST.number.to_string()]
                    );
                    assert_eq!(
                        e.committed().players[1 - seat].trash[0].as_str(),
                        FILL.number
                    );
                }
            }
        }
    }
    #[test]
    fn inherited_jamming_survives_a_larger_security_digimon() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &AQUATIC, &MOVER, &BOSS]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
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
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
        }
    }
}
