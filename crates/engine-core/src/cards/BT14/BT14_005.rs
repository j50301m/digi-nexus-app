//! BT14-005 Missimon（ミサイモン） — Digimon (Digi-Egg) / Black / Lv.2 / In-Training / [Machine].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] By returning 3 cards with the [D-Brigade] or
//!            [DigiPolice] trait from your trash to the top of the deck, this Digimon gets +2000 DP
//!            for the turn.
//! Security: (none)
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_005::COST_GATE;
use crate::decision::prompt::catalog::bt14_005::COST_PICK;

/// "[D-Brigade] or [DigiPolice]" in its (effective) traits.
fn brigade_or_police(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt14_005::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt14_005::TRAIT_EXACT_2.matches(&d)
}

const INHERITED_WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            auto_all: false,
            opponent: false,
            accept: brigade_or_police,
            count: CostCardCount::Exact(3),
            prompt: &COST_PICK,
            position: CostPlacementPosition::Top,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: me,
                delta: 2000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT14-005",
    name: "ミサイモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに１回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] By returning 3 cards with the [D-Brigade] or [DigiPolice] trait from your trash to the top of the deck, this Digimon gets +2000 DP for the turn.",
            "【アタック時】［ターンに１回］自分のトラッシュから、特徴に「D-ブリガード」/「デジ対」を持つカード3枚をデッキの上に戻すことで、ターン終了まで、このデジモンをDP+2000。",
            "【攻擊時】［每回合1次］從我方廢卡區中，將3張擁有「D-旅團」/「數對」特徵的卡片放回卡組上面，在回合結束前，此數碼寶貝的DP值+2000。",
            "【攻击时】[每回合1次]可从我方废弃区中将3张拥有“D-旅团”/“数码部队”特征的卡牌放回到卡组最上方，直到回合结束为止，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &INHERITED_WHEN_ATTACKING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BRIG: CardDef = CardDef {
        number: "T-BRIG",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static POLICE: CardDef = CardDef {
        number: "T-POL",
        name: "Policemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking]: pay 3 trait cards from trash → carrier +2000 DP; cards go to deck top.
    #[test]
    fn returns_three_traits_for_plus_2000() {
        let reg = Registry::new(vec![&CARD, &HOST, &BRIG, &POLICE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // Missimon under HOST; carrier attacks the player.
        g.players[0]
            .battle
            .push(inst(1, &["BT14-005", "T-HOST"], false));
        g.players[0].trash = vec![
            "T-BRIG".into(),
            "T-POL".into(),
            "T-BRIG".into(),
            "T-FIL".into(),
        ];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 3,
            "3 returned to deck top"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FIL"),
            "the non-trait card stays in trash"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            3000 + 2000,
            "carrier +2000 for the turn"
        );
    }

    // Fewer than 3 eligible trash cards → can't pay → no buff.
    #[test]
    fn skips_when_cannot_pay() {
        let reg = Registry::new(vec![&CARD, &HOST, &BRIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT14-005", "T-HOST"], false));
        g.players[0].trash = vec!["T-BRIG".into(), "T-FIL".into()]; // only 1 trait card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            3000,
            "can't pay → no buff"
        );
    }
}
