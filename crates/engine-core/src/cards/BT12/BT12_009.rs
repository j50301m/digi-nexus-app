//! BT12-009 Flamemon（フレイモン） — Red Digimon, Lv.3, DP 1000, play cost 3, Hybrid, [Wizard], Variable.
//! Digivolve: Red Lv.2: Cost 0.
//! [Effect] [On Play] By trashing 1 Digimon card with the [Hybrid] trait in your hand, ＜Draw 2＞.
//! [Inherited] [Your Turn] While this Digimon has the [Hybrid] or [Ten Warriors] trait, it gets
//!             +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_009::TRASH_GATE;
use crate::decision::prompt::catalog::bt12_009::TRASH_PICK;

fn hybrid_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt12_009::TRAIT_EXACT_1.matches(&d)
}

const ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| hybrid_digimon(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

/// inherited `[Your Turn]` +2000 DP while the carrier has the [Hybrid] or [Ten Warriors] trait.
fn dp_while_hybrid_or_ten_warriors_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::bt12_009::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt12_009::TRAIT_EXACT_2.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT12-009",
    name: "フレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    // §2 "Variable" (Frontier Hybrid) has no engine Attribute enum → Unknown, like every spirit card.
    form: Form::Hybrid,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    effect_texts: &[EffectText {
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
            "[On Play] By trashing 1 Digimon card with the [Hybrid] trait in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【登場時】自分の手札から、特徴に「ハイブリッド体」を持つデジモンカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【登場時】從我方手牌中，廢除1張擁有「混合體」特徵的數碼寶貝卡，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【登场时】可从我方的手牌中，丢弃1张拥有“混合体”特征的数码宝贝卡牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: dp_while_hybrid_or_ten_warriors_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID_DIGI: CardDef = CardDef {
        number: "T-HY",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash a [Hybrid] Digimon from hand → ＜Draw 2＞.
    #[test]
    fn on_play_trash_hybrid_draws_two() {
        let reg = Registry::new(vec![&CARD, &HYBRID_DIGI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT12-009".into(), "T-HY".into()];
        g.players[0].deck = vec!["T-PL".into(), "T-PL".into(), "T-PL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-HY"),
            "trashed the Hybrid card"
        );
        // hand: started 2, played Flamemon (-1), trashed Hybrid (-1), drew 2 (+2) = 2.
        assert_eq!(c.players[0].hand.len(), 2, "drew 2 after the trash");
    }

    // No [Hybrid] Digimon in hand → the [On Play] is skipped (no gate).
    #[test]
    fn on_play_no_hybrid_skips() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT12-009".into(), "T-PL".into()];
        g.players[0].deck = vec!["T-PL".into(), "T-PL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no [Hybrid] → no decision, no draw"
        );
        assert_eq!(
            e.committed().players[0].hand.len(),
            1,
            "only the filler left"
        );
    }

    // inherited [Your Turn]: a [Hybrid]-trait top over Flamemon → +2000 on your turn.
    #[test]
    fn inherited_dp_while_hybrid() {
        let reg = Registry::new(vec![&CARD, &HYBRID_DIGI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT12-009", "T-HY"]));
        g.players[0].battle.push(inst(2, &["BT12-009", "T-PL"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "5000 + 2000 [Hybrid]"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 3000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 3000, "non-Hybrid top");
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000, "[Your Turn] only");
    }
}
