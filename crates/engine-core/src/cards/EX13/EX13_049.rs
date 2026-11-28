//! EX13-049 Dorumon / ドルモン — digimon; black / yellow; Lv.3; DP 1000; play cost 3.
//! Form: Rookie; Attribute: Data; Traits: 獣型 / X抗体 / クロニクル.
//! Digivolve: [{"colors": ["black", "yellow"], "cost": 1, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Dorimon]/Black Lv.2 w/[X Antibody] trait: Cost 0
//! [When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [X Antibody] or [Chronicle] trait among them to the hand. Return the rest to the top or bottom of the deck.
//! inherited_effect (en): [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ドリモン」/特徴「X抗体」を持つ黒のLv.2:コスト0
//! 【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴「X抗体」/「クロニクル」を持つカード1枚を手札に加える。残りはデッキの上か下だけに戻す。
//! inherited_effect (ja): 【アタック時】[ターン1回]ターン終了まで、相手のデジモン1体をDP-2000。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「多利獸」/擁有「X抗體」特徵黑色Lv.2:消耗值0【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「X抗體」/「編年史」特徵的卡片加入手牌。其餘卡片只放回卡組上面或下面。
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“多利兽”/拥有“X抗体”特征的黑色Lv.2：费用0
//! 【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“X抗体”/“Chronicle”特征的卡牌加入手牌。剩余的卡牌仅放回到卡组最上方或最下方。
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。
//! security_effect (zh-Hans): none
use crate::card_query::catalog::ex13_049 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_049::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let picks = pick_cards_from_revealed_where(
                ctx,
                &cards,
                |c| query::X.matches(c) || query::CHRONICLE.matches(c),
                1,
                1,
                &TAKE,
            )?;
            let rest = if ctx.pick_mode_prompt(&[&TOP, &BOTTOM], &RETURN)? == 0 {
                RevealRemainder::DeckTop
            } else {
                RevealRemainder::DeckBottom
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(picks)],
                rest,
            }]))
        },
    ))
}
static SEARCH: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| reveal(ctx),
};
pub static CARD: CardDef = CardDef {
    number: "EX13-049",
    name: "ドルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[
        TypeTrait::BEAST,
        TypeTrait::X_ANTIBODY,
        TypeTrait::CHRONICLE,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ドリモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            traits: &["X抗体"],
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
                "[When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [X Antibody] or [Chronicle] trait among them to the hand. Return the rest to the top or bottom of the deck.",
                "【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴「X抗体」/「クロニクル」を持つカード1枚を手札に加える。残りはデッキの上か下だけに戻す。",
                "【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「X抗體」/「編年史」特徵的卡片加入手牌。其餘卡片只放回卡組上面或下面。",
                "【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“X抗体”/“Chronicle”特征的卡牌加入手牌。剩余的卡牌仅放回到卡组最上方或最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターン1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
    ],
    effects: &[
        SEARCH.at(When::WhenMoving),
        SEARCH.at(When::OnPlay),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)?
                            .into_iter()
                            .map(|iid| Op::ModifyDp {
                                iid,
                                delta: -2000,
                                duration: Duration::ThisTurn,
                            })
                            .collect(),
                    ))
                },
            },
        ),
    ],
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
        ..body("T541-049-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-049-SEC",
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

    static X: CardDef = CardDef {
        traits: &[TypeTrait::X_ANTIBODY],
        ..body("T541-049-X", "X", 3)
    };
    static CHRONICLE: CardDef = CardDef {
        traits: &[TypeTrait::CHRONICLE],
        ..body("T541-049-CHRONICLE", "Chronicle", 3)
    };
    static WRONG_EGG: CardDef = CardDef {
        number: "T541-049-WRONG-EGG",
        name: "Other",
        card_type: CardType::DigiEgg,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_play_or_move_takes_one_trait_match_and_returns_the_rest_only_to_the_chosen_end() {
        let registry = Registry::new(vec![&CARD, &X, &CHRONICLE, &FILL, &SEC]);
        for seat in 0..2 {
            for moving in [false, true] {
                for top in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].deck = vec![
                        FILL.number.into(),
                        FILL.number.into(),
                        X.number.into(),
                        CHRONICLE.number.into(),
                    ];
                    let action = if moving {
                        game.phase = Phase::Breeding;
                        game.players[seat].breeding =
                            vec![Instance::new(1, vec![CARD.number.into()])];
                        Action::AdvancePhase
                    } else {
                        game.players[seat].hand = vec![CARD.number.into()];
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    };
                    let mut engine = Engine::new(game, &registry);
                    let mut step = input(&mut engine, &registry, Ok(action));
                    if moving {
                        step = answer(&mut engine, &registry, Answer::Number(1));
                    }
                    for _ in 0..32 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let d = engine.decision().unwrap();
                        let a = if d.prompt.label.as_ref() == Some(RETURN.text()) {
                            Answer::Number(if top { 0 } else { 1 })
                        } else if let DecisionKind::OrderCards {
                            selected,
                            constraints,
                            ..
                        } = &d.kind
                        {
                            Answer::Indices(constraints.complete_order(selected, selected).unwrap())
                        } else {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        };
                        step = answer(&mut engine, &registry, a);
                    }
                    assert_eq!(step, StepResult::Idle);
                    assert_eq!(engine.committed().players[seat].hand.len(), 1);
                    assert_eq!(engine.committed().players[seat].deck.len(), 3);
                    let deck = &engine.committed().players[seat].deck;
                    assert_eq!(deck.last().unwrap().as_str() == X.number, top);
                }
            }
        }
    }
    #[test]
    fn real_special_evolution_accepts_black_x_antibody_eggs_but_not_unqualified_eggs() {
        let real = &crate::cards::card_ex13_006::CARD;
        let registry = Registry::new(vec![&CARD, real, &WRONG_EGG, &FILL, &SEC]);
        for egg in [real, &WRONG_EGG] {
            let mut game = setup(0);
            game.players[0].breeding = vec![Instance::new(1, vec![egg.number.into()])];
            game.players[0].hand = vec![CARD.number.into()];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                crate::legal_actions(&game, &registry)
                    .unwrap()
                    .contains(&action),
                egg.number == real.number
            );
            if egg.number == real.number {
                let mut engine = Engine::new(game, &registry);
                let step = input(&mut engine, &registry, Ok(action));
                finish(&mut engine, &registry, step, true);
                assert_eq!(engine.committed().memory, 10);
            }
        }
    }
    static SMALL_ENEMY: CardDef = CardDef {
        dp: CardNumber::new(2000),
        ..body("T541-049-SMALL-ENEMY", "Small enemy", 3)
    };
    #[test]
    fn the_inherited_attack_reduction_really_deletes_an_opponents_two_thousand_digi() {
        let registry = Registry::new(vec![&CARD, &FILL, &SEC, &SMALL_ENEMY]);
        let mut game = setup(0);
        game.players[0].battle = vec![Instance::new(
            1,
            vec![CARD.number.into(), FILL.number.into()],
        )];
        game.players[1].battle = vec![Instance::new(20, vec![SMALL_ENEMY.number.into()])];
        let mut engine = Engine::new(game, &registry);
        let step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
        );
        finish(&mut engine, &registry, step, true);
        assert!(engine.committed().players[1].battle.is_empty());
    }
}
