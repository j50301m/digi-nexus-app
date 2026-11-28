//! P-236 Glowing Dawn — option; green; play 3; Lv None; DP None.
//! Form: None; Attribute: None; Traits: グローイングドーン/ビートブレイク.
//! Digivolve: [].
//! effect: ≪使用条件《特徴「グローイングドーン」》≫（指定のカードで色条件を無視できる）【メイン】自分のデッキの上から3枚オープンする。その中の特徴「グローイングドーン」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。【メイン】≪ディレイ≫・メモリー+2。
//! security_effect: 【セキュリティ】このカードをバトルエリアに置く。
use crate::card_query::catalog::p_236 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_236::*;

fn main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let selected =
                pick_one_revealed_where(ctx, &cards, |d| query::GLOWING.matches(d), &PICK)?;
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(selected.into_iter().collect())],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}
static DELAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-236",
    name: "Glowing Dawn",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::GLOWING_DAWN, TypeTrait::BEATBREAK],
    use_requirement: Some(|d| query::WAIVER.matches(d)),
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with the [Glowing Dawn] trait among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴「グローイングドーン」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「灼熱黎明」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“光辉黎明”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。\n",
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
            id: "security-1",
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
                stages: &DELAY_STAGE,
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
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T537-L-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn setup() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 10];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().expect("actual decision").kind;
            let choice = if !accept && matches!(kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match kind.selection_kind() {
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(
                        constraints
                            .complete_order(selected, selected)
                            .expect("explicit complete displayed order"),
                    ),
                    _ => crate::card_test_choices::first_complete_selection(kind),
                }
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }

    static QUALIFIED: CardDef = CardDef {
        number: "T537-L-QUAL",
        name: "Qualified",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    #[test]
    fn use_requirement_accepts_own_breeding_tamer_and_reveal_places_option() {
        let r = Registry::new(vec![&CARD, &FILL, &QUALIFIED]);
        let mut g = setup();
        g.players[0].breeding =
            vec![Instance::new(1, vec![QUALIFIED.number.into()]).with_effect_placement()];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![
            FILL.number.into(),
            QUALIFIED.number.into(),
            FILL.number.into(),
            QUALIFIED.number.into(),
        ];
        let mut e = Engine::new(g, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
        );
        finish(&mut e, &r, step, true);
        assert_eq!(
            e.committed().players[0].hand,
            vec![QUALIFIED.number.to_string()]
        );
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert_eq!(e.committed().memory, 6);
    }
    #[test]
    fn wrong_trait_and_other_players_requirement_card_cannot_waive_color() {
        let r = Registry::new(vec![&CARD, &FILL, &QUALIFIED]);
        for player in [0, 1] {
            for (owner, source, breeding) in [
                (player, &FILL, true),
                (player, &FILL, false),
                (1 - player, &QUALIFIED, true),
                (1 - player, &QUALIFIED, false),
            ] {
                let mut g = setup();
                g.turn = player;
                g.memory = if player == 0 { 9 } else { -9 };
                let field = vec![Instance::new(1, vec![source.number.into()])];
                if breeding {
                    g.players[owner].breeding = field;
                } else {
                    g.players[owner].battle = field;
                }
                g.players[player].hand = vec![CARD.number.into()];
                let e = Engine::new(g, &r);
                assert!(
                    !legal_actions(e.game(), &r)
                        .expect("public legal actions")
                        .contains(&Action::UseOption {
                            player,
                            hand_idx: 0,
                        })
                );
            }
        }
    }
    #[test]
    fn older_placed_option_delay_is_optional_and_gains_exactly_two() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &QUALIFIED]);
            let mut g = setup();
            g.memory = 5;
            g.players[0].battle =
                vec![Instance::new(1, vec![CARD.number.into()]).with_effect_placement()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(e.committed().memory, if accept { 7 } else { 5 });
            assert_eq!(e.committed().players[0].battle.is_empty(), accept);
        }
    }
    #[test]
    fn security_places_without_revealing() {
        let r = Registry::new(vec![&CARD, &FILL, &QUALIFIED]);
        let mut g = setup();
        g.turn = 1;
        g.memory = -9;
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        g.players[1].battle = vec![Instance::new(20, vec![FILL.number.into()])];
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
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert!(e.committed().players[0].hand.is_empty());
    }
}
