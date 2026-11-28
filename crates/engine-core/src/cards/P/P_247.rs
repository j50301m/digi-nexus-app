//! P-247 ニャロモン — digi-egg; purple; play None; Lv 2; DP None.
//! Form: In-Training; Attribute: None; Traits: レッサー型/タイタン族/TS.
//! Digivolve: [].
//! inherited_effect: 【アタック時】[ターン1回]自分の手札から、特徴「魔獣型」/「神人型」/「アンデッド型」/「TS」を持つカード1枚を破棄することで、Lv.4以下のアクティブ状態の相手のデジモン1体を消滅させる。
use crate::card_query::catalog::p_247 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_247::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| {
            query::FEE_0.matches(&d)
                || query::FEE_1.matches(&d)
                || query::FEE_2.matches(&d)
                || query::FEE_3.matches(&d)
        },
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(iid) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(4).suspended(false),
            false,
            &DELETE,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-247",
    name: "ニャロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::LESSER, TypeTrait::TITAN, TypeTrait::TS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターン1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] By trashing 1 [Dark Animal], [Shaman], [Undead] or [TS] trait card from your hand, delete 1 of your opponent's unsuspended level 4 or lower Digimon.",
            "【アタック時】[ターン1回]自分の手札から、特徴「魔獣型」/「神人型」/「アンデッド型」/「TS」を持つカード1枚を破棄することで、Lv.4以下のアクティブ状態の相手のデジモン1体を消滅させる。",
            "【攻擊時】［每回合1次］從我方手牌中，廢除1張擁有「魔獸型」/「神人型」/「不死型」/「TS」特徵的卡片，並消滅對方1隻Lv.4以下活動狀態的數碼寶貝。",
            "【攻击时】[每回合1次]可从我方的手牌中，丢弃1张拥有“魔兽型”/“神人型”/“不死型”/“TS”特征的卡牌，并消灭对方1只等级不高于Lv.4的活跃状态数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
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

    static HOST: CardDef = CardDef {
        number: "T537-L-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static FEE: CardDef = CardDef {
        number: "T537-L-FEE",
        name: "Fee",
        card_type: CardType::Option,
        traits: &[TypeTrait::TS],
        ..CardDef::EMPTY
    };
    #[test]
    fn inherited_attack_fee_deletes_only_active_level_four_or_lower() {
        for active in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &HOST, &FEE]);
            let mut g = setup();
            g.players[0].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[0].hand = vec![FEE.number.into()];
            g.players[1].battle =
                vec![Instance::new(20, vec![FILL.number.into()]).with_suspended(!active)];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, true);
            assert!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == FEE.number)
            );
            assert_eq!(e.committed().players[1].battle.is_empty(), active);
        }
    }
    #[test]
    fn inherited_unmatched_card_offers_no_fee() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &FEE]);
        let mut g = setup();
        g.players[0].battle = vec![Instance::new(
            1,
            vec![CARD.number.into(), HOST.number.into()],
        )];
        g.players[0].hand = vec![FILL.number.into()];
        g.players[1].battle = vec![Instance::new(20, vec![FILL.number.into()])];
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
        assert_eq!(e.committed().players[0].hand, vec![FILL.number.to_string()]);
        assert_eq!(e.committed().players[1].battle.len(), 1);
    }

    static HIGH: CardDef = CardDef {
        number: "T537-L-HIGH",
        name: "High",
        card_type: CardType::Digimon,
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    #[test]
    fn paid_inherited_attack_cannot_delete_active_level_five_at_both_seats() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &FEE, &HIGH]);
        for player in [0, 1] {
            let mut g = setup();
            g.turn = player;
            g.memory = if player == 0 { 9 } else { -9 };
            g.players[player].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[player].hand = vec![FEE.number.into()];
            g.players[1 - player].battle = vec![Instance::new(20, vec![HIGH.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[player].hand.is_empty());
            assert_eq!(
                e.committed().players[player].trash,
                vec![FEE.number.to_string()]
            );
            assert_eq!(e.committed().players[1 - player].battle.len(), 1);
            assert_eq!(e.committed().players[1 - player].battle[0].iid, 20);
            assert!(!e.committed().players[1 - player].battle[0].suspended);
            assert_eq!(
                e.committed().players[1 - player].trash,
                vec![FILL.number.to_string()]
            );
            assert_eq!(e.committed().players[1 - player].security.len(), 4);
        }
    }
}
