//! BT25-008 Coronamon（コロナモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Beast]/[Iliad]/[TS].
//! Digivolve: Red Lv.2: Cost 0 / Blue Lv.2: Cost 0 (§4-24 dual dump row `colors:["red","blue"]`
//!   = TWO single-colour OR lines, never an AND).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [When Moving] [On Play] By trashing up to 2 [Iliad] or [TS] trait cards from your hand,
//!     ＜Draw 1＞ for each card trashed.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! Q&A: (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_008::TRASH_PICK;

/// `[When Moving]`/`[On Play]`: trash up to 2 [Iliad]/[TS] hand cards, draw 1 per trashed card.
static TRASH_UP_TO_TWO_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| {
            crate::card_query::catalog::bt25_008::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::bt25_008::TRAIT_EXACT_2.matches(&d)
        },
        count: CostCardCount::UpTo(2),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let p = ctx.controller;
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let applied = paid.applied();
        {
            let n = applied.count(0).min(u8::MAX as usize) as u8;
            Ok(Outcome::Sequence(if n == 0 {
                Vec::new()
            } else {
                vec![Op::Draw { player: p, n }]
            }))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT25-008",
    name: "コロナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 dual printed line: two single-colour OR lines (never &[Red, Blue]).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Moving] [On Play]",
            "【移動時】【登場時】",
            "【移動時】【登場時】",
            "【移动时】【登场时】",
        )),
        text: PromptText::new(
            "[When Moving] [On Play] By trashing up to 2 [Iliad] or [TS] trait cards from your hand, ＜Draw 1＞ for each card trashed.",
            "【移動時】【登場時】自分の手札から、特徴「イリアス」/「TS」を持つカード2枚までを破棄することで、破棄した1枚ごとに、≪1ドロー≫。",
            "【移動時】【登場時】從我方手牌中，廢除至多2張擁有「伊利亞斯」/「TS」特徵的卡片，每廢除1張卡片，《1抽》。",
            "【移动时】【登场时】可从我方的手牌中，丢弃最多2张拥有“伊利亚斯”/“TS”特征的卡牌，且每丢弃1张卡牌，《抽1张卡》。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::WhenMoving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_UP_TO_TWO_DRAW_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_UP_TO_TWO_DRAW_STAGES,
            },
        ),
    ],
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

    static ILIAD_CARD: CardDef = CardDef {
        number: "T-ILIAD",
        name: "Iliadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    static TS_CARD: CardDef = CardDef {
        number: "T-TS",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // [On Play]: trash 2 matching hand cards → draw 2; the non-matching card is never offered.
    #[test]
    fn on_play_trashes_up_to_two_and_draws() {
        let reg = Registry::new(vec![&CARD, &ILIAD_CARD, &TS_CARD, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec![
            "BT25-008".into(),
            "T-ILIAD".into(),
            "T-TS".into(),
            "T-PLAIN".into(),
        ];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 2, "only the [Iliad]/[TS] cards are offered");
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|t| t == "T-ILIAD"));
        assert!(c.players[0].trash.iter().any(|t| t == "T-TS"));
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-PLAIN"),
            "non-matching card kept"
        );
        // Hand: started 4, played Coronamon, trashed 2, drew 2 → 1 + 2 = 3.
        assert_eq!(
            c.players[0].hand.len(),
            3,
            "＜Draw 1＞ per trashed card (2 drawn)"
        );
    }

    // [When Moving] (effect index 0): the §6-4 breeding→battle promotion (NOT a play) runs the same
    // body — trash up to 2 [Iliad]/[TS] hand cards, draw 1 per trashed card.
    #[test]
    fn when_moving_trashes_up_to_two_and_draws() {
        let reg = Registry::new(vec![&CARD, &ILIAD_CARD, &PLAIN]);
        let mut g = base();
        g.phase = Phase::Breeding;
        g.players[0].breeding.push(inst(7, &["BT25-008"]));
        g.players[0].hand = vec!["T-ILIAD".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            // The §6-4 choice with an empty egg deck is [nothing, move]; then the trash pick.
            &[Answer::Number(1), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7) && c.players[0].breeding.is_empty(),
            "the breeding Digimon moved to the battle area"
        );
        assert!(c.players[0].trash.iter().any(|t| t == "T-ILIAD"));
        assert_eq!(c.players[0].hand.len(), 1, "1 drawn for the 1 trashed card");
    }

    // "Up to 2": picking zero cards trashes nothing and draws nothing.
    #[test]
    fn picking_zero_is_a_no_op() {
        let reg = Registry::new(vec![&CARD, &ILIAD_CARD, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-008".into(), "T-ILIAD".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].trash.is_empty(), "nothing trashed");
        assert_eq!(c.players[0].hand.len(), 1, "no draw (T-ILIAD kept)");
    }

    // With no matching hand card the effect is silently skipped (no decision at all).
    #[test]
    fn no_candidates_skips_silently() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-008".into(), "T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no pick offered with zero candidates");
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "hand untouched (minus the played card)"
        );
    }

    // Static shape: OR-split digivolve lines + the [TS] special line + inherited [Your Turn] DP.
    #[test]
    fn static_shape_and_inherited_dp() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 0)
        );
        let whens: Vec<When> = CARD.effects.iter().map(|e| e.when).collect();
        assert!(whens.contains(&When::WhenMoving) && whens.contains(&When::OnPlay));

        // Inherited [Your Turn] +2000 DP while buried; off on the opponent's turn.
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-008", "T-PLAIN"]));
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 2000,
            "[Your Turn] +2000"
        );
        g.turn = 1;
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "no boost on the opponent's turn"
        );
    }

    // 「破棄した1枚ごとに」: one draw per card actually trashed.
    #[test]
    fn picking_one_draws_exactly_one() {
        let reg = Registry::new(vec![&CARD, &ILIAD_CARD, &TS_CARD, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-008".into(), "T-ILIAD".into(), "T-TS".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 1, "one card trashed");
        assert_eq!(c.players[0].deck.len(), 2, "exactly one draw");
        assert_eq!(c.players[0].hand.len(), 2, "one kept, one drawn");
    }
}
