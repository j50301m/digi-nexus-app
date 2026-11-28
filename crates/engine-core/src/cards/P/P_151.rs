//! P-151 Digimon Liberator / デジモンリベレイター — option; colors: white.
//! Lv: None; DP: None; play/use: 3; form: None; attribute: None.
//! Traits: リベレイター.
//! [効果] 特徴に「リベレイター」を持つ自分のデジモン/テイマーがいる間、このカードは色条件を無視できる。
//! [効果] 【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、自分の手札から、特徴に「リベレイター」を持つ登場コスト3以下のカード1枚をコストを支払わずに登場できる。
//! [セキュリティ効果] 【セキュリティ】このカードの【メイン】効果を発揮する。
//! Q&A: Q4266.

use crate::card_query::catalog::p_151 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_151::*;

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        (d.is_digimon() || d.is_tamer()) && d.matches_trait(&query::LIBERATOR)
    })
}
fn main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |d| d.matches_trait(&query::LIBERATOR),
                &ADD_PROMPT,
            )?;
            Ok(Outcome::then_sequence(
                vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                    rest: RevealRemainder::DeckBottom,
                }],
                |ctx, _| {
                    Ok(ops_or_nothing(
                        pick_free_play_from_zones_offered(
                            ctx,
                            &[Zone::Hand],
                            |d| d.matches_trait(&query::LIBERATOR) && d.play_cost().at_most(3),
                            &PLAY_PROMPT,
                        )?
                        .into_iter()
                        .collect(),
                    ))
                },
            ))
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "P-151",
    name: "デジモンリベレイター",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::LIBERATOR],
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with the [LIBERATOR] trait among them to your hand. Return the rest to the bottom of the deck in any order. Then, you may play 1 card with the [LIBERATOR] trait and a play cost of 3 or less from your hand without paying the cost.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、自分の手札から、特徴に「リベレイター」を持つ登場コスト3以下のカード1枚をコストを支払わずに登場できる。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「界放者」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，從我方手牌中，1張擁有「界放者」特徵登場消耗值3以下的卡片不需耗費消耗值即可登場。",
                "【主要】翻开我方卡组最上方3张卡牌。将其中1张拥有“界放者”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，可以从我方手牌中，不支付费用登场1张拥有“界放者”特征且登场费用不高于3的卡牌。",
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
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
    ],
    color_waiver: Some(waiver),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input, instance};
    fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    fn board() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 20];
            player.security = vec![SecCard::down("ST1-03".into()); 6];
        }
        game
    }
    fn scripted<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        action: Action,
        answers: &[Answer],
    ) {
        let mut step = input(engine, registry, Ok(action));
        let mut cursor = 0;
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine
                .decision()
                .expect("real public pause")
                .kind
                .selection_kind()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                _ => {
                    let result = answers
                        .get(cursor)
                        .unwrap_or_else(|| {
                            panic!("missing scenario answer at {:?}", engine.decision())
                        })
                        .clone();
                    cursor += 1;
                    result
                }
            };
            step = answer(engine, registry, raw);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            cursor,
            answers.len(),
            "every declared answer reached a public pause"
        );
    }
    #[test]
    fn search_routes_reveals_before_playing_a_liberator_from_hand() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["ST18-04"], false));
        game.players[0].hand = vec!["P-151".into()];
        game.players[0]
            .deck
            .extend(["ST1-03".into(), "ST18-04".into(), "ST1-03".into()]);
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Indices(vec![0]), Answer::Indices(vec![0])],
        );
        assert_eq!(
            engine.committed().players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("ST18-04"))
                .count(),
            2
        );
        assert_eq!(engine.committed().memory, 7);
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "P-151")
        );
        assert_eq!(
            engine.events().iter().find_map(|event| {
                if let ClientEvent::Revealed { cards, .. } = event {
                    Some(cards.len())
                } else {
                    None
                }
            }),
            Some(3)
        );
    }
    #[test]
    fn play_remains_available_when_the_reveal_finds_no_liberator_and_decline_is_an_independent_step()
     {
        let registry = registry();
        for play in [false, true] {
            let mut game = board();
            game.players[0]
                .battle
                .push(instance(1, &["ST18-04"], false));
            game.players[0].hand = vec!["P-151".into(), "ST18-04".into()];
            let mut engine = Engine::new(game, &registry);
            let answer = if play {
                Answer::Indices(vec![0])
            } else {
                Answer::Optional(None)
            };
            scripted(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
                &[answer],
            );
            assert_eq!(
                engine.committed().players[0].battle.len(),
                1 + usize::from(play)
            );
            assert_eq!(engine.committed().players[0].hand.len(), usize::from(!play));
        }
    }
    #[test]
    fn security_invokes_main_for_the_defender_and_does_not_return_this_card() {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0].hand = vec!["ST18-04".into()];
        game.players[0].security.push(SecCard::down("P-151".into()));
        game.players[1]
            .battle
            .push(instance(10, &["ST1-03"], false));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0])],
        );
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("ST18-04")
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "P-151")
        );
        assert!(engine.committed().players[0].hand.is_empty());
    }
}
