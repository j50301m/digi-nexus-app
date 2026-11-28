//! BT9-018 Dinorexmon（ディノレクスモン） — Red/Green Digimon, Lv.6, DP 13000, play cost 13, Mega,
//! [Dinosaur]/[X Antibody], Data.
//! Digivolve: Red/Green Lv.5: Cost 5.
//! Effect: [When Digivolving] For each Tamer your opponent has in play, suspend 1 of your opponent's
//!           Digimon and gain 1 memory. [All Turns][Once Per Turn] When an opponent's Digimon with
//!           6000 DP or less becomes suspended, you may delete that Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]` (BT2-041 per-count loop): N = the number of Tamers the OPPONENT
//!   has in play. For each (Q1816/Q1817 — once PER opponent Tamer): suspend 1 opponent Digimon AND
//!   gain 1 memory. Q1817: even if the opponent has fewer Digimon than Tamers, you still gain 1
//!   memory PER Tamer — so the memory gain is N (independent of how many Digimon got suspended), and
//!   the suspends are a labeled pick each (stopping early when no unsuspended opponent Digimon remains
//!   to suspend, but the memory still counts all N).
//!
//! References: Q1818, Q2965.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_018::DELETE_GATE;
use crate::decision::prompt::catalog::bt9_018::SUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // N = the number of Tamers the OPPONENT has in play.
    let n = ctx
        .game
        .battle(opp)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count();
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let mut ops: Vec<Op> = Vec::new();
    // For each opponent Tamer: suspend 1 opponent Digimon (skip once none remain to suspend) AND
    // gain 1 memory (Q1817 — the memory always counts N, independent of how many got suspended). The
    // pure model applies ops only after `run`, so prior suspends aren't reflected in board reads;
    // build the candidate list from currently-UNSUSPENDED opponent Digimon and exclude already-chosen
    // iids explicitly each iteration.
    let mut already: Vec<Iid> = Vec::new();
    let mut batch_targets = Vec::new();
    for _ in 0..n {
        let candidates: Vec<Iid> = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| !already.contains(iid) && !is_suspended(ctx.game, iid.clone()))
            .collect();
        if candidates.is_empty() {
            break; // no unsuspended opponent Digimon left to suspend
        }
        if let Some(iid) = ctx
            .pick_from_iids_prompt(candidates, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
        {
            already.push(iid.clone());
            batch_targets.push(iid);
        }
    }
    ops.extend(
        Simultaneous::Suspend {
            targets: batch_targets,
        }
        .into_ops(),
    );
    ops.push(Op::GainMemory {
        player: ctx.controller,
        delta: n as i32,
    });
    Ok(Outcome::Sequence(ops))
}

fn on_opponent_suspended(ctx: &ActivationCtx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // Q1820, Q4287: all qualifying subjects; DP is checked at suspension.
    let targets: Vec<Iid> = members
        .iter()
        .filter(|m| {
            m.owner != ctx.controller && m.facts.is_digimon && m.facts.dp().matches(|dp| dp <= 6000)
        })
        .map(|m| m.iid.clone())
        .collect();
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&DELETE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Simultaneous(
        Simultaneous::Delete { targets },
    )]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-018",
    name: "ディノレクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] For each Tamer your opponent has in play, suspend 1 of your opponent’s Digimon and gain 1 memory.",
                "【進化時】相手のテイマー1体ごとに、相手のデジモン1体をレストさせ、メモリー+1。",
                "【進化時】對方每有1隻馴獸師，使對方1隻數碼寶貝休息，記憶體+1。",
                "【进化时】对方的场上每存在1张驯兽师，将对方的1只数码宝贝转换为休息状态，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an opponent’s Digimon with 6000 DP or less becomes suspended, you may delete that Digimon.",
                "【お互いのターン】[ターンに1回]DP6000以下の相手のデジモンがレストしたとき、そのデジモンを消滅できる。",
                "【雙方回合】［每回合1次］對方DP值6000以下的數碼寶貝休息時，可以消滅該數碼寶貝。",
                "【双方的回合】[每回合1次]当对方DP不高于6000的数码宝贝转换为休息状态时，可以消灭该数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_opponent_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC_RG: CardDef = CardDef {
        number: "T-RG5",
        name: "RedGreen5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE6K: CardDef = CardDef {
        number: "T-6K",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE7K: CardDef = CardDef {
        number: "T-7K",
        name: "Sevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: opponent has 1 Tamer → suspend 1 opponent Digimon + gain 1 memory; the
    // ≤6000 suspended foe is then optionally deletable via the [All Turns] box.
    #[test]
    fn digivolving_suspends_gains_memory_then_may_delete() {
        let reg = Registry::new(vec![&CARD, &SRC_RG, &TAMER, &FOE6K, &FOE7K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-RG5"])); // Red/Green Lv.5 source
        g.players[0].hand = vec!["BT9-018".into()];
        g.players[0].deck = vec!["T-RG5".into()]; // §8-1-3 draw
        g.players[1].battle.push(stack_of(10, &["T-TAM"])); // 1 opponent Tamer
        g.players[1].battle.push(stack_of(11, &["T-6K"])); // ≤6000 → deletable when suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11])) // suspend the ≤6000 foe
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // delete the suspended foe
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Memory: 5 (start) − 5 (digivolve cost, Red/Green Lv.5) + 1 (1 opponent Tamer) = 1.
        assert_eq!(
            c.memory, 1,
            "paid the digivolve cost, then gained 1 memory for the opponent's 1 Tamer"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the suspended ≤6000 foe was deleted"
        );
    }

    // [All Turns] box: a >6000 suspended opponent Digimon is NOT deletable (no gate offered).
    #[test]
    fn suspended_over_6000_not_deletable() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["BT9-018"]));
        let mut foe = stack_of(10, &["T-7K"]);
        foe.suspended = false;
        g.players[1].battle.push(foe);
        // Suspend the 7000 foe via a canary effect (an opponent-suspending op). Use a friendly Option.
        fn suspend_foe(ctx: &Ctx) -> RunResult {
            let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
                return Ok(crate::OutcomeData::Nothing);
            };
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                iid: ctx.game.test_reference(t),
            }]))
        }
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspender",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_foe(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE7K, &SUSPENDER]);
        g.players[0].hand = vec!["T-SUS".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gates += 1;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(gates, 0, ">6000 suspended foe ⇒ no delete gate");
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 7000 foe survives"
        );
    }
}
