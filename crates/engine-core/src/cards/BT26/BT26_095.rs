//! BT26-095 久遠寺マコト — Purple Tamer / play3 / グローイングドーン・ビートブレイク.
//! 【自分のメインフェイズ開始時】自分の手札から、特徴「ビートブレイク」を持つカード1枚をこのテイマーの下に裏向きで置くことで、≪1ドロー≫、メモリー+1。
//! 【お互いのターン】デジモンが消滅したとき、このテイマーをレストさせることで、≪1ドロー≫し、自分の手札1枚を破棄する。さらに、自分のトラッシュから、デジタマカード以外の特徴「ビートブレイク」を持つカード1枚をこのテイマーの下に裏向きで置く。
//! Security: 【セキュリティ】このカードをコストを支払わず登場させる。
//! Inherited: none. Q7164: all subsequent processing requires the suspension payment.

use crate::card_query::catalog::bt26_095;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_095::{HAND_PICK, STORE_GATE, SUSPEND_GATE, TRASH_PICK};

static STORE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&STORE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(|d| bt26_095::STORE.matches(&d)),
        card_prompt: &HAND_PICK,
        host: CostPlacementHost::This,
        cards: CostTamerCards::HandFaceDown,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![
            Op::Draw {
                player: ctx.controller,
                n: 1,
            },
            Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
        ]))
    }),
});

static DELETION: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SUSPEND_GATE),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Then {
        run: |ctx, _| {
            Ok(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }])
        },
        next: &EffectStage::Then {
            run: |ctx, _| crate::cards::common::trash_one_in_hand(ctx),
            next: &EffectStage::Process(|ctx, _| {
                let Some(host) = ctx.self_iid.clone() else {
                    return Ok(Outcome::Nothing);
                };
                let cards = ctx
                    .game
                    .trash(ctx.controller)
                    .iter()
                    .enumerate()
                    .filter(|(_, id)| {
                        ctx.registry.get(id).is_some_and(|d| {
                            d.printed_card_type() != CardType::DigiEgg
                                && bt26_095::RETRIEVE.matches(&d)
                        })
                    })
                    .map(|(i, id)| (i, id.clone()))
                    .collect::<Vec<_>>();
                let picked = ctx.pick_from_cards_zoned_prompt(
                    cards.iter().map(|(_, id)| id.clone()).collect(),
                    vec![CardZone::Trash; cards.len()],
                    1,
                    1,
                    &TRASH_PICK,
                )?;
                let indices = picked
                    .into_iter()
                    .filter_map(|i| cards.get(i).map(|(index, _)| *index))
                    .collect::<Vec<_>>();
                Ok(if indices.is_empty() {
                    Outcome::Nothing
                } else {
                    Outcome::Sequence(vec![Op::PlaceFacedownAsDigivolution {
                        player: ctx.controller,
                        host,
                        source: FacedownSource::Trash {
                            indices,
                            order: PlacementOrder::Selected,
                        },
                    }])
                })
            }),
        },
    },
});

pub static CARD: CardDef = CardDef {
    number: "BT26-095",
    name: "久遠寺マコト",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::GLOWING_DAWN, crate::TypeTrait::BEATBREAK],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By placing 1 [BEATBREAK] trait card from your hand face down under this Tamer, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴「ビートブレイク」を持つカード1枚をこのテイマーの下に裏向きで置くことで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，將1張擁有「覺醒節拍」特徵的卡片背面朝上放置在此馴獸師下面，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，将1张拥有“觉醒节拍”特征的卡牌正面朝下置于此驯兽师最下方，并《抽1张卡》，且内存值+1。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any Digimon are deleted, by suspending this Tamer, ＜Draw 1＞ and trash 1 card in your hand. After, place 1 [BEATBREAK] trait non-Digi-Egg card from your trash face down under this Tamer.",
                "【お互いのターン】デジモンが消滅したとき、このテイマーをレストさせることで、≪1ドロー≫し、自分の手札1枚を破棄する。さらに、自分のトラッシュから、デジタマカード以外の特徴「ビートブレイク」を持つカード1枚をこのテイマーの下に裏向きで置く。",
                "【雙方回合】數碼寶貝消滅時，使此馴獸師休息，《1抽》、廢除我方手牌1張。而且，從我方廢卡區中，將1張數碼蛋卡以外擁有「覺醒節拍」特徵的卡片背面朝上放置在此馴獸師下面。",
                "【双方的回合】当数码宝贝被消灭时，可将此驯兽师转换为休息状态，并《抽1张卡》，且丢弃我方的1张手牌。接着，从我方的废弃区中，将1张数码蛋卡牌以外的拥有“觉醒节拍”特征的卡牌正面朝下置于此驯兽师最下方。",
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
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &STORE,
            },
        ),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event
                        .deletions()
                        .iter()
                        .any(|m| m.facts.as_ref().is_some_and(|f| f.is_digimon))
                })),
                stages: &DELETION,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static FILL: CardDef = CardDef {
        number: "T554095-F",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    static DELETE: CardDef = CardDef {
        number: "T554095-D",
        card_type: CardType::Digimon,
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn board() -> (Game, Registry) {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 8];
            p.security = vec![SecCard::down(FILL.number.into()); 3];
        }
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![DELETE.number.into()]),
        ];
        g.players[1].battle = vec![Instance::new(10, vec![FILL.number.into()])];
        g.players[0].hand = vec![CARD.number.into()];
        (g, Registry::new(vec![&CARD, &FILL, &DELETE]))
    }

    fn finish(e: &mut Engine<'_>, mut step: StepResult, skip: bool) {
        for _ in 0..24 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().unwrap().kind;
            let answer = if skip && matches!(kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match kind.selection_kind() {
                    DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::YesNo if skip => Answer::Bool(false),
                    _ => crate::card_test_choices::first_complete_selection(kind),
                }
            };
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
    }

    #[test]
    fn main_phase_stores_hand_card_then_draws_and_gains_memory() {
        for skip in [false, true] {
            let (mut g, r) = board();
            g.phase = Phase::Breeding;
            let mut e = Engine::new(g, &r);
            let step = e.act(Action::AdvancePhase);
            finish(&mut e, step, skip);
            assert_eq!(e.committed().memory, if skip { 5 } else { 6 });
            assert_eq!(
                e.committed().players[0].battle[0].stack().len(),
                if skip { 1 } else { 2 }
            );
            assert_eq!(
                e.committed().players[0].deck.len(),
                if skip { 8 } else { 7 }
            );
        }
    }
    #[test]
    fn deletion_stores_the_just_trashed_card_only_after_suspending() {
        for suspended in [false, true] {
            for skip in [false, true] {
                let (mut g, r) = board();
                g.players[0].battle[0].suspended = suspended;
                let mut e = Engine::new(g, &r);
                let step = e.act(Action::ActivateMain { iid: 2 });
                finish(&mut e, step, skip);
                let p = &e.committed().players[0];
                let paid = !suspended && !skip;
                assert_eq!(p.deck.len(), if paid { 7 } else { 8 });
                assert_eq!(p.hand.len(), 1);
                assert_eq!(p.battle[0].stack().len(), if paid { 2 } else { 1 });
                if paid {
                    assert!(p.battle[0].suspended);
                    assert!(p.battle[0].slots()[0].face_down);
                    assert_eq!(p.battle[0].slots()[0].card, CARD.number);
                    assert!(p.trash.is_empty());
                }
            }
        }
    }
    #[test]
    fn security_plays_this_tamer_without_paying() {
        let (mut g, r) = board();
        g.players[0].battle.clear();
        g.players[1].security = vec![SecCard::down(CARD.number.into())];
        g.players[0]
            .battle
            .push(Instance::new(2, vec![DELETE.number.into()]));
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        finish(&mut e, step, true);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|n| n == CARD.number))
        );
        assert_eq!(e.committed().memory, 5);
    }
}
