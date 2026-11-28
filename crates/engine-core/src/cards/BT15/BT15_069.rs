//! BT15-069 Candlemon（キャンドモン） — Digimon / Purple / Lv.3 / DP 2000 / play 3 / digivolve Purple 0 from Lv.2
//!   / Rookie / Data / [Flame].
//! Effect: [On Deletion] If your opponent has 1 or less memory, ＜Draw 1＞. If your opponent has 1 or
//!           more memory, gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2556 — "your opponent has 1 or less memory" = the marker reads 1-10 on YOUR side, 0, or 1 on
//!   the OPPONENT's side at the moment this Digimon is deleted (`memory_for(opponent) <= 1`). Q2557 —
//!   when the opponent has EXACTLY 1 memory, BOTH clauses activate (≤1 AND ≥1 are both true at 1), so
//!   you ＜Draw 1＞ AND gain 1 memory.
//!
//! - effect[0] `[On Deletion]`: two INDEPENDENT clauses read the opponent's memory at each step.
//!   "1 or less" (`<= 1`) → ＜Draw 1＞; "1 or more" (`>= 1`) → gain 1 memory. At exactly
//!   1 both fire (Q2557); at 0 only the draw; at ≥2 only the memory gain. Pure stat read, no pick.

use crate::cards::prelude::*;

fn on_deletion(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(1 - ctx.controller) <= 1 {
        return Ok(Outcome::then_sequence(
            vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }],
            |ctx, _| gain_if_opponent_memory(ctx),
        ));
    }
    gain_if_opponent_memory(ctx)
}

fn gain_if_opponent_memory(ctx: &Ctx) -> RunResult {
    Ok(if ctx.memory_for(1 - ctx.controller) >= 1 {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT15-069",
    name: "キャンドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FLAME],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If your opponent has 1 or less memory, ＜Draw 1＞. If your opponent has 1 or more memory, gain 1 memory.",
            "【消滅時】メモリーが相手側の1以下なら、≪1ドロー≫。メモリーが相手側の1以上なら、メモリー+1。",
            "【消滅時】若記憶體在對方的1以下，《1抽》。若記憶體在對方的1以上，記憶體+1。",
            "【消灭时】若内存值不多于对方的1，则《抽1张卡》。若内存值为对方的1或更多，则内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A driver that deletes the Candlemon (iid 1) on a [Main] activation.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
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
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Drive: p1 (opponent) is the turn player and deletes p0's Candlemon. p0's opponent = p1.
    fn run_with_opponent_memory(opp_signed_for_p0: i32) -> (Game, Registry) {
        let reg = Registry::new(vec![&CARD, &DELETER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 (the opponent of p0) is acting
        g.phase = Phase::Main;
        g.turn_count = 4;
        // p0-signed memory: set so that p0's opponent (p1) reads `opp` memory.
        // memory_for(p1) = -memory; we want memory_for(p1) == opp_signed_for_p0's opponent value.
        // Set memory so memory_for(0) == we don't care; we want memory_for(1) = X → memory = -X.
        g.memory = -opp_signed_for_p0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-069"])); // p0's Candlemon (deletion target)
        g.players[0].deck = vec!["T-FILL".into(); 3]; // draw source
        g.players[1].battle.push(inst(2, &["T-DEL"])); // p1's deleter
        (g, reg)
    }

    fn drive_delete(g: Game, reg: &Registry) -> Game {
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        e.committed().clone()
    }

    // Opponent (p1) has 0 memory → only ＜Draw 1＞ (≤1 true, ≥1 false).
    #[test]
    fn opponent_zero_memory_draws_only() {
        let (g, reg) = run_with_opponent_memory(0); // memory_for(p1) = 0
        let hand_before = g.players[0].hand.len();
        // controller (p0) memory before deletion.
        let mem_before = crate::memory_from(&g, 0);
        let c = drive_delete(g, &reg);
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "drew 1 (opponent ≤1 memory)"
        );
        assert_eq!(
            crate::memory_from(&c, 0),
            mem_before,
            "no memory gain (opponent < 1)"
        );
    }

    // Opponent (p1) has exactly 1 memory → BOTH ＜Draw 1＞ AND gain 1 memory (Q2557).
    #[test]
    fn opponent_one_memory_draws_and_gains() {
        for empty in [false, true] {
            let (mut g, reg) = run_with_opponent_memory(1);
            if empty {
                g.players[0].deck.clear();
            } // memory_for(p1) = 1
            let hand_before = g.players[0].hand.len();
            let mem_before = crate::memory_from(&g, 0);
            let c = drive_delete(g, &reg);
            assert_eq!(
                c.players[0].hand.len(),
                hand_before + usize::from(!empty),
                "drew 1 at exactly 1 (Q2557)"
            );
            assert_eq!(
                crate::memory_from(&c, 0),
                mem_before + 1,
                "gained 1 at exactly 1 (Q2557)"
            );
        }
    }

    // Opponent (p1) has 4 memory → only gain 1 memory (≥1 true, ≤1 false).
    #[test]
    fn opponent_high_memory_gains_only() {
        let (g, reg) = run_with_opponent_memory(4); // memory_for(p1) = 4
        let hand_before = g.players[0].hand.len();
        let mem_before = crate::memory_from(&g, 0);
        let c = drive_delete(g, &reg);
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "no draw (opponent > 1)"
        );
        assert_eq!(
            crate::memory_from(&c, 0),
            mem_before + 1,
            "gained 1 memory (opponent ≥1)"
        );
    }
}
