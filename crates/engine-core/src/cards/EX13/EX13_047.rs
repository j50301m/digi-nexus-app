//! EX13-047 Gotsumon / ゴツモン — digimon; black; Lv.3; DP 3000; play cost 3.
//! Form: Rookie; Attribute: Data; Traits: 鉱石型.
//! Digivolve: [{"colors": ["black"], "cost": 0, "level": 2}].
//! effect (en): ＜Blocker＞[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Royal Knight] trait and 1 card with ＜Blocker＞ among them to the hand. Return the rest to the bottom of the deck.[When Attacking] Lose 2 memory.
//! inherited_effect (en): [Opponent's Turn] This Digimon gets +2000 DP.
//! security_effect (en): none
//! effect (ja): ≪ブロッカー≫【登場時】自分のデッキの上から3枚オープンする。その中の特徴「ロイヤルナイツ」を持つカード1枚と≪ブロッカー≫を持つカード1枚を手札に加える。残りはデッキの下に戻す。【アタック時】メモリー-2。
//! inherited_effect (ja): 【相手のターン】このデジモンをDP+2000。
//! security_effect (ja): none
//! effect (zh-Hant): 《格擋》【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「皇家騎士」特徵的卡片和1張持有《格擋》的卡片加入手牌。其餘卡片放回卡組下面。【攻擊時】記憶體-2。
//! inherited_effect (zh-Hant): 【對方回合】此數碼寶貝的DP值+2000。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《阻挡者》
//! 【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“皇家骑士”特征的卡牌和1张拥有《阻挡者》效果的卡牌加入手牌。剩余的卡牌放回到卡组最下方。
//! 【攻击时】内存值-2。
//! inherited_effect (zh-Hans): 【对方的回合】此数码宝贝的DP+2000。
//! security_effect (zh-Hans): none
//! Q&A: Q7368.
use crate::card_query::catalog::ex13_047 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_047::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let first = revealed_offsets_where(&cards, |c| query::KNIGHT.matches(c));
            let second = revealed_offsets_where(&cards, |c| c.has_keyword(Property::Blocker));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &cards,
                vec![
                    RevealRoleSpec {
                        label: KNIGHT.clone(),
                        groups: vec![RevealGroup::selection(
                            &TAKE_KNIGHT,
                            joint_first_role_cands(&first, &second),
                            (1, 1),
                        )],
                    },
                    RevealRoleSpec {
                        label: BLOCKER.clone(),
                        groups: vec![RevealGroup::selection(&TAKE_BLOCKER, second, (1, 1))],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut chosen = sets.into_iter().flatten().collect::<Vec<_>>();
            chosen.sort_unstable();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "EX13-047",
    name: "ゴツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::ROCK],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Royal Knight] trait and 1 card with ＜Blocker＞ among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「ロイヤルナイツ」を持つカード1枚と≪ブロッカー≫を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「皇家騎士」特徵的卡片和1張持有《格擋》的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“皇家骑士”特征的卡牌和1张拥有《阻挡者》效果的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Lose 2 memory.",
                "【アタック時】メモリー-2。",
                "【攻擊時】記憶體-2。",
                "【攻击时】内存值-2。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] This Digimon gets +2000 DP.",
                "【相手のターン】このデジモンをDP+2000。",
                "【對方回合】此數碼寶貝的DP值+2000。",
                "【对方的回合】此数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: -2,
                    }]))
                },
            },
        ),
    ],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T541-047-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-047-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    static KNIGHT: CardDef = CardDef {
        traits: &[TypeTrait::ROYAL_KNIGHT],
        ..body("T541-047-KNIGHT", "Knight", 6)
    };
    static BLOCKER: CardDef = CardDef {
        properties: &[Property::Blocker],
        ..body("T541-047-BLOCKER", "Blocker", 3)
    };
    static BOTH: CardDef = CardDef {
        traits: &[TypeTrait::ROYAL_KNIGHT],
        properties: &[Property::Blocker],
        ..body("T541-047-BOTH", "Both", 6)
    };
    static INHERITED_ONLY: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Unmarked,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        }],
        ..body("T541-047-INHERITED", "Inherited blocker", 3)
    };
    static CONDITIONAL: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        }],
        ..body("T541-047-CONDITIONAL", "Gained blocker", 3)
    };
    #[test]
    fn real_reveal_separates_the_royal_knight_and_unconditional_printed_blocker() {
        let registry = Registry::new(vec![
            &CARD,
            &KNIGHT,
            &BLOCKER,
            &BOTH,
            &INHERITED_ONLY,
            &CONDITIONAL,
            &FILL,
            &SEC,
        ]);
        let cases = [
            ([&KNIGHT, &BLOCKER, &FILL], 2),
            ([&BOTH, &KNIGHT, &FILL], 2),
            ([&INHERITED_ONLY, &CONDITIONAL, &FILL], 0),
            ([&BOTH, &FILL, &FILL], 1),
        ];
        for seat in 0..2 {
            for (cards, count) in cases {
                let mut game = setup(seat);
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[seat].deck =
                    cards.into_iter().rev().map(|c| c.number.into()).collect();
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut engine, &registry, step, true);
                assert_eq!(engine.committed().players[seat].hand.len(), count);
            }
        }
    }
    #[test]
    fn attacking_really_loses_two_memory_and_printed_blocker_stops_the_attack() {
        crate::state_selection_test_support::printed_keyword_battles(&CARD, &[Property::Blocker]);
        let registry = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step, false);
            assert_eq!(
                engine.committed().memory,
                8 * if seat == 0 { 1 } else { -1 }
            );
        }
    }
    #[test]
    fn the_inherited_opponents_turn_bonus_changes_a_real_defending_battle() {
        let registry = Registry::new(vec![&CARD, &FILL, &BLOCKER, &SEC]);
        for inherited in [false, true] {
            let mut game = setup(1);
            game.players[0].battle = vec![
                Instance::new(
                    1,
                    if inherited {
                        vec![CARD.number.into(), FILL.number.into()]
                    } else {
                        vec![FILL.number.into()]
                    },
                )
                .with_suspended(true),
            ];
            game.players[1].battle = vec![Instance::new(20, vec![BLOCKER.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Digimon(1),
                }),
            );
            finish(&mut engine, &registry, step, false);
            assert_eq!(!engine.committed().players[0].battle.is_empty(), inherited);
        }
    }
}
