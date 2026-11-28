//! EX13-046 Kokuwamon / コクワモン — digimon; black; Lv.3; DP 2000; play cost 3.
//! Form: Rookie; Attribute: Data; Traits: マシーン型.
//! Digivolve: [{"colors": ["black"], "cost": 0, "level": 2}].
//! effect (en): [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Mamemon] in its text and 1 card with the [Mutant] trait among them to the hand. Return the rest to the bottom of the deck.
//! inherited_effect (en): [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! security_effect (en): none
//! effect (ja): 【登場時】自分のデッキの上から3枚オープンする。その中の「マメモン」の記述があるカード1枚と特徴「突然変異型」を持つカード1枚を手札に加える。残りはデッキの下に戻す。
//! inherited_effect (ja): 【消滅時】相手のデジモン1体を≪退化1≫。
//! security_effect (ja): none
//! effect (zh-Hant): 【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「豆豆獸」的卡片和1張擁有「突然變異型」特徵的卡片加入手牌。其餘卡片放回卡組下面。
//! inherited_effect (zh-Hant): 【消滅時】將對方1隻數碼寶貝《退化1》。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“豆豆兽”的卡牌和1张拥有“突然变异型”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。
//! inherited_effect (zh-Hans): 【消灭时】将对方的1只数码宝贝《退化1》。
//! security_effect (zh-Hans): none
//! Q&A: Q7367.
use crate::card_query::catalog::ex13_046 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_046::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let first = revealed_offsets_where(&cards, |c| query::MAME.matches(c));
            let second = revealed_offsets_where(&cards, |c| query::MUTANT.matches(c));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &cards,
                vec![
                    RevealRoleSpec {
                        label: FIRST.clone(),
                        groups: vec![RevealGroup::selection(
                            &FIRST,
                            joint_first_role_cands(&first, &second),
                            (1, 1),
                        )],
                    },
                    RevealRoleSpec {
                        label: SECOND.clone(),
                        groups: vec![RevealGroup::selection(&SECOND, second, (1, 1))],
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
fn de_digi(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DE_DIGI)?
            .into_iter()
            .map(|iid| Op::DeDigivolve { iid, max: 1 })
            .collect(),
    ))
}
pub static CARD: CardDef = CardDef {
    number: "EX13-046",
    name: "コクワモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::MACHINE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Mamemon] in its text and 1 card with the [Mutant] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「マメモン」の記述があるカード1枚と特徴「突然変異型」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「豆豆獸」的卡片和1張擁有「突然變異型」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“豆豆兽”的卡牌和1张拥有“突然变异型”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【消滅時】相手のデジモン1体を≪退化1≫。",
                "【消滅時】將對方1隻數碼寶貝《退化1》。",
                "【消灭时】将对方的1只数码宝贝《退化1》。",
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| de_digi(ctx),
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
        ..body("T541-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-EGG-SEC",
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
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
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

    static FIRST_ONLY: CardDef = CardDef {
        number: "T541-REVEAL-FIRST",
        name: "マメモン",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static SECOND_ONLY: CardDef = CardDef {
        traits: &[TypeTrait::MUTANT],
        ..body("T541-REVEAL-SECOND", "Other", 3)
    };
    static BOTH: CardDef = CardDef {
        traits: &[TypeTrait::MUTANT],
        ..body("T541-REVEAL-BOTH", "マメモン", 3)
    };
    #[test]
    fn a_real_reveal_fills_both_printed_roles_without_reusing_a_physical_card() {
        let registry = Registry::new(vec![&CARD, &FIRST_ONLY, &SECOND_ONLY, &BOTH, &FILL, &SEC]);
        let cases = [
            ([&FIRST_ONLY, &SECOND_ONLY, &FILL], 2),
            ([&BOTH, &FIRST_ONLY, &FILL], 2),
            ([&BOTH, &FILL, &FILL], 1),
            ([&FILL, &FILL, &FILL], 0),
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
                assert_eq!(engine.committed().players[seat].deck.len(), 3 - count);
            }
        }
    }

    static HOST: CardDef = CardDef {
        ..body("T541-046-HOST", "Host", 5)
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(8000),
        ..body("T541-046-ENEMY", "Enemy", 5)
    };
    static UNDER: CardDef = CardDef {
        ..body("T541-046-UNDER", "Under", 3)
    };
    #[test]
    fn the_inherited_deletion_really_dedigivolves_after_the_host_loses_a_battle() {
        let registry = Registry::new(vec![&CARD, &HOST, &ENEMY, &UNDER, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                let mut game = setup(1 - seat);
                game.players[seat].battle = vec![
                    Instance::new(
                        1,
                        if inherited {
                            vec![CARD.number.into(), HOST.number.into()]
                        } else {
                            vec![HOST.number.into()]
                        },
                    )
                    .with_suspended(true),
                ];
                game.players[1 - seat].battle = vec![Instance::new(
                    20,
                    vec![UNDER.number.into(), ENEMY.number.into()],
                )];
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Digimon(1),
                    }),
                );
                finish(&mut engine, &registry, step, true);
                assert_eq!(
                    engine.committed().players[1 - seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(if inherited {
                        UNDER.number
                    } else {
                        ENEMY.number
                    })
                );
            }
        }
    }
}
