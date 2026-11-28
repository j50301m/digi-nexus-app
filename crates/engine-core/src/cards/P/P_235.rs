//! P-235 Digital Accident Tactics Squad — yellow Option, use cost 3, DATA SQUAD.
//! ≪使用条件《特徴「セイバーズ」》≫（指定のカードで色条件を無視できる）
//! 【メイン】自分のデッキの上から3枚オープンする。その中の特徴「セイバーズ」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。
//! 【メイン】≪ディレイ≫・メモリー+2。
//! Security: 【セキュリティ】このカードをバトルエリアに置く。
//! Inherited: none.

use crate::card_query::catalog::p_235::DATA_SQUAD;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_235::{DELAY_GATE, REVEAL_ADD};

fn main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch.clone());
            let picked = pick_one_revealed_where(
                ctx,
                &revealed,
                |card| DATA_SQUAD.matches(card),
                &REVEAL_ADD,
            )?;
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(picked.into_iter().collect())],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}

const DELAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY_GATE),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-235",
    name: "Digital Accident Tactics Squad",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::DATA_SQUAD],
    use_requirement: Some(|card| DATA_SQUAD.matches(card)),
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with the [DATA SQUAD] trait among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴「セイバーズ」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「拯救隊」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“拯救队”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・Gain 2 memory.",
                "【メイン】≪ディレイ≫・メモリー+2。",
                "【主要】《延遲》・記憶體+2。",
                "【主要】≪延迟≫\n・内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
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
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static FILL: CardDef = CardDef {
        number: "T235-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T235-OTHER",
        name: "Other",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static SQUAD: CardDef = CardDef {
        number: "T235-SQUAD",
        name: "Squad",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        traits: &[TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 5];
            p.security = vec![SecCard::down(FILL.number.into())];
        }
        (g, Registry::new(vec![&CARD, &FILL, &OTHER, &SQUAD]))
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult) {
        for _ in 0..20 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().unwrap().kind;
            let answer = match kind.selection_kind() {
                DecisionKind::OrderCards { selected, .. } => {
                    Answer::Indices(selected.iter().rev().copied().collect())
                }
                _ => crate::card_test_choices::first_complete_selection(kind),
            };
            let answer = kind.selected_answer(answer);
            let saved =
                serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap();
            *e = Engine::restore(saved, r);
            step = e.resume(answer);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn breeding_requirement_reveal_includes_options_and_orders_remainder() {
        let (mut g, r) = setup();
        g.players[0]
            .breeding
            .push(Instance::new(1, vec![SQUAD.number.into()]));
        g.players[0].hand.push(CARD.number.into());
        g.players[0].deck = vec![
            SQUAD.number.into(),
            OTHER.number.into(),
            FILL.number.into(),
            CARD.number.into(),
        ];
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(step, StepResult::AwaitDecision);
        finish(&mut e, &r, step);
        assert_eq!(e.committed().memory, 2);
        assert_eq!(e.committed().players[0].hand, vec![CARD.number.to_string()]);
        assert_eq!(
            e.committed().players[0].deck,
            vec![
                FILL.number.to_string(),
                OTHER.number.to_string(),
                SQUAD.number.to_string()
            ]
        );
        let iid = e.committed().players[0].battle[0].iid;
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
        assert!(
            !legal_actions(e.committed(), &r)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid })
        );
    }
    #[test]
    fn empty_reveal_still_places_and_delay_can_be_declined_or_paid() {
        let (mut g, r) = setup();
        g.players[0]
            .breeding
            .push(Instance::new(1, vec![SQUAD.number.into()]));
        g.players[0].hand.push(CARD.number.into());
        g.players[0].deck.clear();
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[0].battle.len(), 1);
        let mut later = e.committed().clone();
        later.turn_count += 1;
        let iid = later.players[0].battle[0].iid;
        for (answer, expected) in [(false, 2), (true, 4)] {
            let mut e = Engine::new(later.clone(), &r);
            assert_eq!(
                e.act(Action::ActivateMain { iid }),
                StepResult::AwaitDecision
            );
            let step = e.answer_choice(Answer::Bool(answer));
            finish(&mut e, &r, step);
            assert_eq!(e.committed().memory, expected);
            assert_eq!(e.committed().players[0].battle.is_empty(), answer);
            assert_eq!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|n| n == CARD.number),
                answer
            );
        }
    }
    #[test]
    fn security_places_without_using_or_revealing() {
        let (mut g, r) = setup();
        let mut attacker = Instance::new(1, vec![FILL.number.into()]);
        attacker.entered_turn = 1;
        g.players[0].battle.push(attacker);
        g.players[1].security = vec![SecCard::down(CARD.number.into())];
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        finish(&mut e, &r, step);
        assert_eq!(e.committed().memory, 5);
        assert_eq!(e.committed().players[1].deck.len(), 5);
        assert!(e.committed().players[1].hand.is_empty());
        assert_eq!(
            e.committed().players[1].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
    }

    #[test]
    fn requirement_accepts_own_battle_tamer_and_refuses_opposite_tamer() {
        static T: CardDef = CardDef {
            number: "T537-P235-T",
            name: "Tamer",
            card_type: CardType::Tamer,
            traits: &[TypeTrait::DATA_SQUAD],
            ..CardDef::EMPTY
        };
        for own in [false, true] {
            let (mut g, _) = setup();
            let r = Registry::new(vec![&CARD, &FILL, &OTHER, &SQUAD, &T]);
            g.players[usize::from(!own)].battle.push(Instance::new(
                if own { 1 } else { 20 },
                vec![T.number.into()],
            ));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck.clear();
            let mut e = Engine::new(g, &r);
            let action = Action::UseOption {
                player: 0,
                hand_idx: 0,
            };
            assert_eq!(legal_actions(e.game(), &r).unwrap().contains(&action), own);
            if own {
                let mut step = crate::state_selection_test_support::input(&mut e, &r, Ok(action));
                for _ in 0..16 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let ans = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    step = crate::state_selection_test_support::answer(&mut e, &r, ans);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(e.committed().players[0].battle.len(), 2);
            }
        }
    }
}
