//! P-248 ブイモン — digimon; blue/red; play 3; Lv 3; DP 2000.
//! Form: Rookie; Attribute: Free; Traits: 小竜型.
//! Digivolve: [{"colors": ["blue", "red"], "cost": 1, "level": 2}].
//! effect: [特殊進化] 〔進化〕「チビモン」:コスト0
//! effect: 【自分のメインフェイズ開始時】自分の手札から、「ブイドラモン」の記述があるか特徴「アーマー体」/「フリー」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。
//! inherited_effect: 【自分のターン】このデジモンをDP+2000。
//! Q&A: Q7480.
use crate::card_query::catalog::p_248 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_248::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| {
            query::VEEDRAMON.matches(&d) || query::FEE_0.matches(&d) || query::FEE_1.matches(&d)
        },
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &PICK,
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

pub static CARD: CardDef = CardDef {
    number: "P-248",
    name: "ブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Free,
    traits: &[TypeTrait::MINI_DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("チビモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        scope: Scope::This,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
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
                "[Start of Your Main Phase] By trashing 1 card with [Veedramon] in its text or the [Armor Form] or [Free] trait from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、「ブイドラモン」の記述があるか特徴「アーマー体」/「フリー」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張有記載「V龍獸」或擁有「裝甲體」/「自由種」特徴的卡片，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张记述有“V龙兽”或拥有“装甲体”/“自由”特征的卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon gets +2000 DP.",
                "【自分のターン】このデジモンをDP+2000。",
                "【我方回合】此數碼寶貝的DP值+2000。",
                "【我方的回合】此数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[Effect::staged(
        When::StartOf(Phase::Main),
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &PAY,
        },
    )],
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
                crate::card_test_choices::first_complete_selection(kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }

    static FEE: CardDef = CardDef {
        number: "T537-L-FEE",
        name: "Fee",
        card_type: CardType::Option,
        form: Form::Hybrid,
        attribute: Attribute::Free,
        traits: &[TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T537-L-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FILL, &FEE, &HOST])
    }
    #[test]
    fn main_start_fee_can_be_declined_or_paid() {
        for accept in [false, true] {
            let r = registry();
            let mut g = setup();
            g.phase = Phase::Breeding;
            g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[0].hand = vec![FEE.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::AdvancePhase));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == FEE.number),
                accept
            );
            assert_eq!(e.committed().memory, if accept { 10 } else { 9 });
            assert_eq!(
                e.committed().players[0].deck.len(),
                if accept { 9 } else { 10 }
            );
            assert_eq!(
                e.committed().players[0].hand,
                vec![if accept {
                    FILL.number.to_string()
                } else {
                    FEE.number.to_string()
                }]
            );
        }
    }
    #[test]
    fn unmatching_hand_card_cannot_pay_main_start_fee() {
        let r = registry();
        let mut g = setup();
        g.phase = Phase::Breeding;
        g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        g.players[0].hand = vec![FILL.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::AdvancePhase));
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().players[0].hand, vec![FILL.number.to_string()]);
        assert_eq!(e.committed().memory, 9);
    }

    #[test]
    fn inherited_dp_bonus_applies_only_during_own_actual_battle() {
        for own_turn in [false, true] {
            let r = registry();
            let mut g = setup();
            g.turn = if own_turn { 0 } else { 1 };
            g.memory = if own_turn { 9 } else { -9 };
            g.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into(), HOST.number.into()])
                    .with_suspended(!own_turn),
            ];
            g.players[1].battle =
                vec![Instance::new(20, vec![FILL.number.into()]).with_suspended(own_turn)];
            let mut e = Engine::new(g, &r);
            let action = if own_turn {
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(20),
                }
            } else {
                Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Digimon(1),
                }
            };
            let step = input(&mut e, &r, Ok(action));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[0].battle.len(), usize::from(own_turn));
            assert!(e.committed().players[1].battle.is_empty());
        }
    }

    static WRONG_EGG: CardDef = CardDef {
        number: "T537-L-WRONG-EGG",
        name: "チビモンX抗体",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    #[test]
    fn demi_veemon_special_evolution_pays_zero_and_refuses_other_sources_at_both_seats() {
        let matching = &crate::cards::card_st8_01::CARD;
        let r = Registry::new(vec![&CARD, &FILL, &WRONG_EGG, matching]);
        for player in [0, 1] {
            for (source, allowed) in [(matching, true), (&WRONG_EGG, false), (&FILL, false)] {
                let mut g = setup();
                g.turn = player;
                g.memory = if player == 0 { 9 } else { -9 };
                g.players[player].breeding = vec![Instance::new(1, vec![source.number.into()])];
                g.players[player].hand = vec![CARD.number.into()];
                let memory = g.memory;
                let mut e = Engine::new(g, &r);
                let action = Action::Digivolve {
                    player,
                    hand_idx: 0,
                    target: 1,
                };
                assert_eq!(
                    legal_actions(e.game(), &r)
                        .expect("public legal actions")
                        .contains(&action),
                    allowed
                );
                if allowed {
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, true);
                    assert_eq!(e.committed().memory, memory);
                    assert_eq!(
                        e.committed().players[player].breeding[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                    assert_eq!(e.committed().players[player].deck.len(), 9);
                    assert_eq!(
                        e.committed().players[player].hand,
                        vec![FILL.number.to_string()]
                    );
                }
            }
        }
    }
}
