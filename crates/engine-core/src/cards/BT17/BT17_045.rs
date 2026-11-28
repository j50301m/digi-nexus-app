//! BT17-045 Argomon（アルゴモン） — Digimon / Green·Purple / Lv.4 / DP 5000 / play 5 / digivolve Green·Purple 3
//!   from Lv.3 / Champion / Virus / [Mutant].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 [Argomon]: Cost 2
//!         [When Digivolving] If you don't have [Rhythm], you may play 1 [Rhythm] from your hand
//!           without paying the cost.
//! Inherited: [On Deletion] Gain 1 memory.
//! Security: (none)
//!
//! - digivolve: the printed Green·Purple Lv.3 cost-2 line — a colour list in ONE requirement slot is
//!   an OR (Q2965,), so a green OR a purple Lv.3 source qualifies (two single-colour lines),
//!   PLUS the `[Special Digivolution Condition]` "Lv.3 [Argomon]: Cost 2" (`name_exact: "アルゴモン"`,
//!   `level: Some(3)`, colour-agnostic).
//! - effect[0] `[When Digivolving]`: "If you don't have [Rhythm]" (no field [Rhythm] Tamer), you may
//!   play 1 [Rhythm] from your hand free (`common::play_one_card_from_zones_gated` over Hand). The
//!   "if you don't have [Rhythm]" precondition is checked in the run before offering the gate.
//! - inherited `[On Deletion]`: gain 1 memory (shared shape with BT17-042).

use crate::card_query::catalog::bt17_045 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_045::PLAY_RHYTHM_GATE;

/// "[Rhythm]" — a card named [Rhythm] (alias-aware, §A7).
fn rhythm(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    // "If you don't have [Rhythm]" — no field [Rhythm] (a Tamer named [Rhythm] in the controller's
    // battle area). The AND-only `Filter` is Digimon-only, so scan the battle area by name directly.
    let has_rhythm = ctx
        .game
        .battle(ctx.controller)
        .any(|inst| top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| rhythm(&d)));
    if has_rhythm {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |card| (rhythm)(&card),
        &PLAY_RHYTHM_GATE,
    )
}

/// inherited `[On Deletion]`: gain 1 memory.
fn on_deletion_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-045",
    name: "アルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 [Argomon]: Cost 2
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name_exact: Some("アルゴモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 1 memory.",
                "【消滅時】メモリー+1。",
                "【消滅時】記憶體+1。",
                "【消灭时】内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you don't have [Rhythm], you may play 1 [Rhythm] from your hand without paying the cost.",
                "【進化時】自分の「リズム」がいないなら、自分の手札から、「リズム」1枚をコストを支払わずに登場できる。",
                "【進化時】若場上不存在我方「莉茲姆」，從我方手牌中，1張「莉茲姆」不需耗費消耗值即可登場。",
                "【进化时】若我方的场上不存在“莉兹姆”，则可以从我方的手牌中，不支付费用登场1张“莉兹姆”。",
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ARGO_LV3: CardDef = CardDef {
        number: "T-ARG3",
        name: "アルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RHYTHM_T: CardDef = CardDef {
        number: "T-RHY",
        name: "リズム",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: no field [Rhythm] → may play [Rhythm] from hand free.
    #[test]
    fn digivolving_plays_rhythm_from_hand() {
        let reg = Registry::new(vec![&CARD, &ARGO_LV3, &RHYTHM_T]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ARG3"])); // the Lv.3 Argomon source (cost-2 line)
        g.players[0].hand = vec!["BT17-045".into(), "T-RHY".into()];
        g.players[0].deck = vec!["T-ARG3".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Two digivolve lines apply to a Lv.3 [Argomon] source (the dual-colour cost-3
                // line + the special cost-2 line) → a ChooseMode is raised; pick the first.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RHY")),
            "[Rhythm] was played from hand for free"
        );
    }

    // "If you don't have [Rhythm]" — a field [Rhythm] suppresses the offer entirely.
    #[test]
    fn no_offer_when_field_rhythm_present() {
        let reg = Registry::new(vec![&CARD, &ARGO_LV3, &RHYTHM_T]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ARG3"]));
        g.players[0].battle.push(inst(2, &["T-RHY"])); // already have a field [Rhythm]
        g.players[0].hand = vec!["BT17-045".into(), "T-RHY".into()];
        g.players[0].deck = vec!["T-ARG3".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !saw_gate,
            "no offer to play [Rhythm] while one is already in play"
        );
        assert_eq!(
            e.committed().players[0]
                .hand
                .iter()
                .filter(|x| *x == "T-RHY")
                .count(),
            1,
            "the hand [Rhythm] stayed in hand"
        );
    }

    // box1 inherited [On Deletion]: buried, deleted by an opponent's effect → gain 1 memory.
    #[test]
    fn inherited_on_deletion_gains_memory() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static RED_SRC: CardDef = CardDef {
            number: "T-RSRC",
            name: "Redsrcmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deleter",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(t),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &DELETER, &RED_SRC]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's Deleter deletes p0's Argomon
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-045", "T-TOP"]));
        g.players[1].hand = vec!["T-DEL".into()];
        g.players[1].battle.push(inst(20, &["T-RSRC"])); // §4-22 a red source for the Option
        let memory_before_p0 = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Argomon was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            memory_before_p0 + 1,
            "[On Deletion] gained 1 memory for p0"
        );
    }
}
