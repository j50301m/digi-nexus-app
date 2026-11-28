//! BT13-013 BaoHuckmon（バオハックモン） — Digimon / Red / Lv.4 / DP 5000 / play 5 / digivolve Red 2 from Lv.3
//! Traits: Dinosaur · Form Champion · Attribute Data
//! [Effect] [Your Turn] When you play a Digimon with [Sistermon] in its name, this Digimon may
//!   digivolve into [SaviorHuckmon] in the hand for the digivolution cost. When this Digimon would
//!   digivolve by this effect, reduce the digivolution cost by 2.
//! [Inherited] [Your Turn][Once Per Turn] When you play a Digimon with [Sistermon] in its name,
//!   gain 1 memory.
//! [Security] (none)
//! Q&A: Q2272 — digivolving THIS Digimon via the printed box does NOT trigger the INHERITED memory
//!   box (the Sistermon was played BEFORE this digivolve buried the inherited box). Q2273 — the
//!   Sistermon's [On Play] and this [Your Turn] trigger simultaneously; the player orders them.

use crate::card_query::catalog::bt13_013 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_013::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt13_013::TARGET_PICK;

fn you_played_a_sistermon(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        ctx.game.turn() == ctx.controller
            && player == ctx.controller
            && common::top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| d.is_digimon() && d.matches_name(&query::PRINTED_1))
    })
}

// [Your Turn] when you play a [Sistermon]: this Digimon may digivolve into [SaviorHuckmon] for its
// digivolution cost reduced by 2.
fn on_sistermon_played_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The hand slots this Digimon may reach — the engine's own enumeration, narrowed to the
    // [SaviorHuckmon] name this effect prints.
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt13_013::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_SAVIORHUCKMON.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        // "for the digivolution cost … reduce the digivolution cost by 2" (§7-1-3: floored at 0).
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::bt13_013::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_sistermon_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-013",
    name: "バオハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play a Digimon with [Sistermon] in its name, this Digimon may digivolve into [SaviorHuckmon] in the hand for the digivolution cost. When this Digimon would digivolve by this effect, reduce the digivolution cost by 2.",
                "【自分のターン】名称に「シスタモン」を含む自分のデジモンが登場したとき、このデジモンを手札の「セイバーハックモン」に進化コストを支払って進化できる。この効果で進化するとき、支払う進化コスト-2。",
                "【我方回合】我方名稱包含「修女獸」的數碼寶貝登場時，此數碼寶貝可以耗費進化消耗值進化成手牌中的「救星哈克獸」。以此效果進化時，耗費進化消耗值-2。",
                "【我方的回合】当我方名称中包含“修女兽”的数码宝贝登场时，可以支付进化费用将此数码宝贝进化成手牌中的“救星哈克兽”。当通过此效果将要进化时，需支付的进化费用-2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a Digimon with [Sistermon] in its name, gain 1 memory.",
                "【自分のターン】[ターンに1回]名称に「シスタモン」を含む自分のデジモンが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方名稱包含「修女獸」的數碼寶貝登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方名称中包含“修女兽”的数码宝贝登场时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(you_played_a_sistermon)),
                run: |ctx| on_sistermon_played_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(you_played_a_sistermon)),
                run: |ctx| inherited_sistermon_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SISTERMON: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ノワール",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static SAVIOR: CardDef = CardDef {
        number: "T-SAV",
        name: "セイバーハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: playing a [Sistermon] digivolves BaoHuckmon into [SaviorHuckmon] for cost 3-2=1.
    #[test]
    fn playing_sistermon_digivolves_into_savior_minus_two() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &SAVIOR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-013"])); // BaoHuckmon (Lv.4 Red)
        g.players[0].hand = vec!["T-SIS".into(), "T-SAV".into()];
        g.players[0].deck = vec!["T-SAV".into()]; // §8-1-3 draw
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play Sistermon (cost 0)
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let bao = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("BaoHuckmon instance");
        assert_eq!(
            bao.stack_top().map(String::as_str),
            Some("T-SAV"),
            "digivolved into SaviorHuckmon"
        );
        // Cost = 3 (printed line) − 2 = 1. Sistermon was cost 0, so memory dropped by exactly 1.
        assert_eq!(
            mem_before - crate::memory_from(c, 0),
            1,
            "digivolve cost reduced by 2 (3→1)"
        );
    }

    /// A [SaviorHuckmon] printing whose only line wants a BLUE Lv.4 — this red BaoHuckmon never
    /// meets it.
    static SAVIOR_BLUE: CardDef = CardDef {
        number: "T-SAVB",
        name: "セイバーハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // Q1740: a printed-cost-minus-2 digivolution still needs a line that accepts the source. With
    // only the blue printing in hand there is nothing to ask about — no gate.
    #[test]
    fn no_savior_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &SAVIOR_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-013"]));
        g.players[0].hand = vec!["T-SIS".into(), "T-SAVB".into()];
        g.players[0].deck = vec!["T-SAVB".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DIGIVOLVE_GATE) {
                saw_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(!saw_gate, "no [SaviorHuckmon] it can reach → no gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "the blue line refuses the red BaoHuckmon"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-SAVB"));
        assert_eq!(crate::memory_from(c, 0), 5);
    }

    // With BOTH printings in hand only the one whose line accepts this BaoHuckmon is offered.
    #[test]
    fn the_target_pick_offers_only_the_savior_the_line_accepts() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &SAVIOR, &SAVIOR_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-013"]));
        g.players[0].hand = vec!["T-SIS".into(), "T-SAVB".into(), "T-SAV".into()];
        g.players[0].deck = vec!["T-SAV".into()];
        let mut e = Engine::new(g, &reg);
        let mut offered: Option<Vec<CardId>> = None;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered = Some(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            offered,
            Some(vec!["T-SAV".to_string()]),
            "the blue printing is not a legal destination"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-SAV"),
        );
    }

    // Inherited [Your Turn][Once Per Turn] (box #1): BaoHuckmon BURIED under a top card —
    // playing a [Sistermon] gains 1 memory (Q2272: distinct from the printed box's own digivolve
    // reaction, which needs BaoHuckmon on TOP instead).
    #[test]
    fn inherited_gains_memory_when_sistermon_played() {
        static TOP: CardDef = CardDef {
            number: "T-TOP13",
            name: "T-TOP13",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &SISTERMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-013", "T-TOP13"]));
        g.players[0].hand = vec!["T-SIS".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            1,
            "Sistermon's own play cost 0, so the +1 is entirely the inherited box"
        );
    }
}
