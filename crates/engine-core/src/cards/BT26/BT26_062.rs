//! BT26-062 Ghostmon / ゴースモン — digimon; purple / red; Lv.3; DP 1000; play cost 3.
//! Form: 成長期; Attribute: データ種; Traits: ゴースト型 / NSo.
//! Digivolve: [{"colors": ["purple", "red"], "cost": 1, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [DemiMeramon]/Lv.2 w/[NSo] trait: Cost 0
//! [Start of Your Main Phase] By trashing 1 card with the [Ghost] or [NSo] trait from your hand, ＜Draw 1＞ and gain 1 memory.
//! inherited_effect (en): [Your Turn] This Digimon gets +2000 DP.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「プチメラモン」/特徴「NSo」を持つLv.2:コスト0
//! 【自分のメインフェイズ開始時】自分の手札から、特徴「ゴースト型」/「NSo」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。
//! inherited_effect (ja): 【自分のターン】このデジモンをDP+2000。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「小火焰獸」/擁有「NSo」特徵Lv.2:消耗值0【我方主要階段開始時】從我方手牌中，廢除1張擁有「幽靈型」/「NSo」特徵的卡片，《1抽》、記憶體+1。
//! inherited_effect (zh-Hant): 【我方回合】此數碼寶貝的DP值+2000。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“小燃烧兽”/拥有“NSo”特征的Lv.2：费用0
//! 【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“幽灵型”/“NSo”特征的卡牌，并《抽1张卡》，且内存值+1。
//! inherited_effect (zh-Hans): 【我方的回合】此数码宝贝的DP+2000。
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_062 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_062::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| query::GHOST.matches(&d) || query::NSO.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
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
    number: "BT26-062",
    name: "ゴースモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::GHOST, TypeTrait::NSO],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
            name_exact: Some("プチメラモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["NSo"],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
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
                "[Start of Your Main Phase] By trashing 1 card with the [Ghost] or [NSo] trait from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴「ゴースト型」/「NSo」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張擁有「幽靈型」/「NSo」特徵的卡片，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“幽灵型”/“NSo”特征的卡牌，并《抽1张卡》，且内存值+1。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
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
    static FILL: CardDef = CardDef {
        number: "T539-062-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T539-062-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T539-062-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(turn: Pid) -> Game {
        let mut g = Game::new();
        g.turn = turn;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if turn == 0 { 5 } else { -5 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(TAMER.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual decision");
            let a = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![1])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static GHOST: CardDef = CardDef {
        number: "T539-062-GHOST",
        name: "Ghost",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    static NIGHTMARE: CardDef = CardDef {
        number: "T539-062-NSO",
        name: "NSo",
        card_type: CardType::Option,
        traits: &[TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_main_start_requires_matching_hand_payment_before_draw_and_memory() {
        let r = Registry::new(vec![&CARD, &FILL, &TAMER, &GHOST, &NIGHTMARE]);
        for seat in 0..2 {
            for card in [FILL.number, GHOST.number, NIGHTMARE.number] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.phase = Phase::Breeding;
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    g.players[seat].hand = vec![card.into()];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                    finish(&mut e, &r, step, accept);
                    let paid = accept && card != FILL.number;
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        12 - usize::from(paid)
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .trash
                            .iter()
                            .filter(|c| c.as_str() == card)
                            .count(),
                        usize::from(paid)
                    );
                    assert_eq!(e.committed().players[seat].hand.len(), 1);
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 {
                            5 + i32::from(paid)
                        } else {
                            -5 - i32::from(paid)
                        }
                    );
                }
            }
        }
    }
    #[test]
    fn main_start_payment_does_not_activate_from_breeding_and_inherited_dp_has_own_turn_scope() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TAMER, &GHOST]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.phase = Phase::Breeding;
            g.players[seat].breeding = vec![Instance::new(3, vec![CARD.number.into()])];
            g.players[seat].hand = vec![GHOST.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::AdvancePhase));
            assert_eq!(step, StepResult::AwaitDecision);
            let step = answer(&mut e, &r, Answer::Number(0));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].hand.len(), 1);
            assert_eq!(e.committed().players[seat].deck.len(), 12);
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
                Instance::new(2, vec![CARD.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 9000);
            assert_eq!(crate::effective_dp(e.game(), &r, 2), 1000);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, false);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 7000);
        }
    }
}
