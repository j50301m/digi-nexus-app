//! BT13-009 Huckmon（ハックモン） — Digimon / Red / Lv.3 / DP 2000 / play 3 / digivolve Red 0 from Lv.2
//! Traits: Mini Dragon · Form Rookie · Attribute Data
//! [Effect] [Your Turn] When you play a Digimon with [Sistermon] in its name, this Digimon may
//!   digivolve into [BaoHuckmon] in the hand without paying the cost.
//! [Inherited] [Your Turn][Once Per Turn] When you play a Digimon with [Sistermon] in its name,
//!   gain 1 memory.
//! [Security] (none)
//!
//! References: Q1740, Q2268, §2-3-1.

use crate::card_query::catalog::bt13_009 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_009::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt13_009::TARGET_PICK;

/// The op this effect issues once a slot is chosen. Q1740: the face waives the payment and says
/// nothing about the requirements, so the printed line still has to accept this Huckmon.
fn digivolve_op(controller: Pid, target: Iid, hand_index: usize) -> Op {
    Op::EffectDigivolveFromHand {
        controller,
        target,
        hand_index,
        payment: Payment::WithoutPaying,
        requirements: crate::effect_evolution::catalog::bt13_009::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }
}

/// Did THIS controller just play (by any means) a Digimon with [Sistermon] in its name?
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

// [Your Turn] when you play a [Sistermon]: this Digimon may digivolve into [BaoHuckmon] in hand free.
fn on_sistermon_played_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The hand slots this Digimon may reach — the engine's own enumeration, narrowed to the
    // [BaoHuckmon] name this effect prints.
    let bao: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt13_009::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_1.matches(&d),
    );
    if bao.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = bao
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = bao.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![digivolve_op(
            ctx.controller,
            me,
            hand_index,
        )]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

// Inherited [Your Turn][OPT]: when you play a [Sistermon], gain 1 memory.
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
    number: "BT13-009",
    name: "ハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINI_DRAGON],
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
                "[Your Turn] When you play a Digimon with [Sistermon] in its name, this Digimon may digivolve into [BaoHuckmon] in the hand without paying the cost.",
                "【自分のターン】名称に「シスタモン」を含む自分のデジモンが登場したとき、このデジモンを手札の「バオハックモン」にコストを支払わずに進化できる。",
                "【我方回合】我方名稱包含「修女獸」的數碼寶貝登場時，此數碼寶貝不需耗費消耗值即可進化成手牌中的「刃王哈克獸」。",
                "【我方的回合】当我方名称中包含“修女兽”的数码宝贝登场时，可以不支付费用将此数码宝贝进化成手牌中的“刃王哈克兽”。",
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
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static BAO: CardDef = CardDef {
        number: "T-BAO",
        name: "バオハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: playing a [Sistermon] lets Huckmon digivolve into [BaoHuckmon] in hand for free.
    #[test]
    fn playing_sistermon_digivolves_into_bao_free() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &BAO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-009"])); // Huckmon on the field
        g.players[0].hand = vec!["T-SIS".into(), "T-BAO".into()];
        g.players[0].deck = vec!["T-BAO".into()]; // §8-1-3 draw
        let mem_after_sistermon = 5; // Sistermon plays for cost 0
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play Sistermon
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
        let huck = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Huckmon instance");
        assert_eq!(
            huck.stack_top().map(String::as_str),
            Some("T-BAO"),
            "digivolved into BaoHuckmon"
        );
        // Free digivolve (cost 0) — only the §8-1-3 deck draw; memory unchanged beyond Sistermon's cost 0.
        assert_eq!(
            crate::memory_from(c, 0),
            mem_after_sistermon,
            "the digivolve was free"
        );
    }

    /// A [BaoHuckmon] printing whose only line wants a BLUE Lv.3 — this red Huckmon never meets it.
    static BAO_BLUE: CardDef = CardDef {
        number: "T-BAOB",
        name: "バオハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements". With only
    // the blue printing in hand there is nothing to ask about — no gate.
    #[test]
    fn no_bao_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &BAO_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-009"]));
        g.players[0].hand = vec!["T-SIS".into(), "T-BAOB".into()];
        g.players[0].deck = vec!["T-BAOB".into()];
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
        assert!(!saw_gate, "no [BaoHuckmon] it can reach → no gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "the blue line refuses the red Huckmon"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-BAOB"));
        assert_eq!(crate::memory_from(c, 0), 5);
    }

    // With BOTH printings in hand the gate IS asked, and only the one whose line accepts this
    // Huckmon is offered.
    #[test]
    fn the_target_pick_offers_only_the_bao_the_line_accepts() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &BAO, &BAO_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-009"]));
        g.players[0].hand = vec!["T-SIS".into(), "T-BAOB".into(), "T-BAO".into()];
        g.players[0].deck = vec!["T-BAO".into()];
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
            Some(vec!["T-BAO".to_string()]),
            "the blue printing is not a legal destination"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-BAO"),
        );
    }

    // Q1740 at the OP, not only in the list: the candidate query already drops a [BaoHuckmon]
    // this Huckmon cannot reach, so the op's own mode is never exercised through this card's
    // pick. Drive the SAME op from a source that asks nothing first — with the requirements
    // respected the blue printing refuses the red Huckmon; an all-ignoring op would take it.
    #[test]
    fn the_op_refuses_a_bao_whose_printed_line_this_huckmon_misses() {
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![super::digivolve_op(
                            ctx.controller,
                            ctx.game.test_reference(1),
                            0,
                        )]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BAO_BLUE, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-009"]));
        g.players[0].battle.push(inst(3, &["T-DRV"]));
        g.players[0].hand = vec!["T-BAOB".into()];
        g.players[0].deck = vec!["T-BAOB".into()]; // §8-1-3 draw, if it ever happened
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["BT13-009".to_string()]),
            "the blue printing's line does not accept a red Lv.3"
        );
        assert_eq!(c.players[0].hand, vec!["T-BAOB".to_string()]);
        assert_eq!(crate::memory_from(c, 0), 5);
    }

    // Inherited [Your Turn][OPT]: while buried, playing a [Sistermon] gains 1 memory.
    #[test]
    fn inherited_gains_memory_on_sistermon_play() {
        let reg = Registry::new(vec![&CARD, &SISTERMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        // Huckmon buried under a host → its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT13-009", "T-BAO"]));
        g.players[0].hand = vec!["T-SIS".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before + 1,
            "inherited +1 memory"
        );
    }
}
