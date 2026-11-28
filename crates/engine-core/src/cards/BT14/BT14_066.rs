//! BT14-066 PlatinumNumemon（プラチナヌメモン） — Digimon / Black,Yellow / Lv.6 / DP 9000 / play 10 / digivolve Black,Yellow 3 from Lv.5
//! Traits: Mutant · Form Mega · Attribute Virus
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Numemon]/[Monzaemon] in name: Cost 3
//! [Effect]
//!   [On Play][When Digivolving] By trashing 1 card with [Numemon] in its name in your hand, gain 2 memory.
//!   [On Deletion] You may play 1 level 5 or lower Digimon card with [Numemon] or [Monzaemon] in its
//!     name from your hand without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - digivolve: the printed Black/Yellow Lv.5 cost-3 row = §8-1-2-1 colour OR → two single-colour
//!   lines, PLUS the special `[Digivolve] Lv.5 w/[Numemon]/[Monzaemon] in name: Cost 3` = two
//!   name-CONTAINS lines (no colour), cost 3 each.
//! - effect[0]/[1] `[On Play]` + `[When Digivolving]` (same `run`, §15-7-2 cost-then-benefit): cost =
//!   trash 1 [Numemon]-name hand card; benefit = gain 2 memory. No matching hand card ⇒ no gain.
//! - effect[2] `[On Deletion]`: optionally play 1 Lv≤5 [Numemon]/[Monzaemon]-name Digimon from hand
//!   free (`play_one_card_from_zones_gated`, hand only).

use crate::card_query::catalog::bt14_066 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_066::PLAY_GATE;
use crate::decision::prompt::catalog::bt14_066::TRASH_GATE;
use crate::decision::prompt::catalog::bt14_066::TRASH_PICK;

/// `[On Play]`/`[When Digivolving]`: by trashing 1 [Numemon]-name hand card, gain 2 memory.
const TRASH_NUMEMON_GAIN_TWO_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| query::PRINTED_1.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: p,
            delta: 2,
        }]))
    }),
});

/// "a level 5 or lower Digimon card with [Numemon] or [Monzaemon] in its name".
fn nume_or_monza_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(5)
        && (query::PRINTED_1.matches(&d) || query::NAME_CONTAINS_MONZAEMON.matches(&d))
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], nume_or_monza_le5, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT14-066",
    name: "プラチナヌメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(10),
    traits: &[crate::TypeTrait::MUTANT],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[Numemon]/[Monzaemon] in name: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("ヌメモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("もんざえモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] By trashing 1 card with [Numemon] in its name in your hand, gain 2 memory.",
                "【登場時】【進化時】自分の手札から、名称に「ヌメモン」を含むカード1枚を破棄することで、メモリー+2。",
                "【登場時】【進化時】從我方手牌中，廢除1張名稱包含「鼻涕獸」的卡片，記憶體+2。",
                "【登场时】【进化时】可从我方的手牌中，丢弃1张名称中包含“鼻涕兽”的卡牌，并使内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 5 or lower Digimon card with [Numemon] or [Monzaemon] in its name from your hand without paying the cost.",
                "【消滅時】自分の手札から、名称に「ヌメモン」/「もんざえモン」を含むLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張名稱包含「鼻涕獸」/「熊仔獸」Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张名称中包含“鼻涕兽”/“熊仔兽”且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_NUMEMON_GAIN_TWO_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_NUMEMON_GAIN_TWO_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NUME: CardDef = CardDef {
        number: "T-NUM",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MONZA5: CardDef = CardDef {
        number: "T-MON5",
        name: "もんざえモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_digivolve_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ヌメモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("もんざえモン") && r.cost == 3)
        );
    }

    // [On Play]: trash a [Numemon] hand card → gain 2 memory.
    #[test]
    fn on_play_trashes_numemon_gains_two() {
        let reg = Registry::new(vec![&CARD, &NUME]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-066".into(), "T-NUM".into()];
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-NUM"),
            "Numemon trashed"
        );
        // memory 10 − 10 (PlatinumNumemon play cost) + 2 (the [On Play] gain) = 2.
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "the [On Play] trash-Numemon gained 2 memory"
        );
    }

    // [On Deletion]: play a Lv.5 [Monzaemon] Digimon from hand free.
    #[test]
    fn on_deletion_plays_monzaemon_from_hand() {
        let reg = Registry::new(vec![&CARD, &MONZA5, &DELETER, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-066"])); // gets deleted
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the deleter
        g.players[0].hand = vec!["T-MON5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MON5")),
            "Monzaemon was played free from hand on deletion"
        );
    }

    // [When Digivolving]: trash a [Numemon] hand card → gain 2 memory, fired via digivolving.
    #[test]
    fn when_digivolving_trashes_numemon_gains_two() {
        let reg = Registry::new(vec![&CARD, &NUME, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT14-066".into(), "T-NUM".into()];
        g.players[0].deck = vec!["T-NUM".into(); 2]; // §8-1-3 draw filler
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Black") && labels[1].en.contains("Numemon"))
        );
        r = e.answer_choice(Answer::Number(0)); // Choose the printed colour condition.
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-NUM"),
            "Numemon trashed"
        );
        // memory 10 − 3 (Black Lv.5 digivolve cost) + 2 (the effect gain) = 9.
        assert_eq!(
            crate::memory_from(c, 0),
            9,
            "the [When Digivolving] trash-Numemon gained 2 memory"
        );
    }
}
