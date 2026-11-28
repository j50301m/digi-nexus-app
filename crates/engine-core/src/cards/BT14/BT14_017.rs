//! BT14-017 Dinorexmon（ディノレクスモン） — Digimon / Red / Lv.6 / DP 11000 / play 11 / digivolve Red 3 from Lv.5 /
//!   Mega / Data / [Dinosaur]·[X Antibody].
//! Effect: [When Digivolving] ＜Blitz＞
//!         [All Turns] While your opponent has 1 or more memory, they can't play Digimon with 6000 DP
//!           or less, and this Digimon gets +4000 DP.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2379 — "while your opponent has 1 or more memory" from the opponent's perspective = while
//!      YOU (the Dinorexmon controller) have ≥1 memory. Q2380 — blocks effect-plays too. Q2381 —
//!      blocks tokens. Q2382 — a card whose entry-boost would exceed 6000 is STILL blocked (judged on
//!      printed/base DP). Q2383/Q2384 — the play-DECLARATION is illegal while the memory condition
//!      holds (even if paying would flip memory).

use crate::cards::prelude::*;

fn when_digivolving_blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

/// "While your opponent has 1 or more memory" — the opponent of the carrier's controller has ≥1
/// memory (Q2379: equivalently, the Dinorexmon controller has ≥1 memory).
fn opponent_has_memory(pctx: &PersistentCtx) -> bool {
    crate::memory_from(pctx.game, 1 - pctx.controller) >= 1
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT14-017",
    name: "ディノレクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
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
            "[When Digivolving] ＜Blitz＞",
            "【進化時】≪進撃≫",
            "【進化時】《進擊》",
            "【进化时】《进击》",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_blitz(ctx),
        },
    )],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::OpponentCantPlayDigimonUnderDp { dp: 6000 },
        condition: Some(opponent_has_memory),
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: opponent_has_memory,
            grants: &[Modifier::Dp(4000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A 6000-DP opponent Digimon to play from hand (blocked by the lock when memory ≥1 on its side).
    static SMALL_6K: CardDef = CardDef {
        number: "T-S6K",
        name: "Small6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A 7000-DP opponent Digimon (above the threshold — playable).
    static BIG_7K: CardDef = CardDef {
        number: "T-B7K",
        name: "Big7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: grant self ＜Blitz＞.
    #[test]
    fn when_digivolving_grants_blitz() {
        let reg = Registry::new(vec![&CARD, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT14-017".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blitz),
            "self gained ＜Blitz＞"
        );
    }

    // [All Turns] +4000 DP while the opponent has ≥1 memory; gone when they don't.
    #[test]
    fn plus_4000_while_opponent_has_memory() {
        let reg = Registry::new(vec![&CARD, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // p0 owns Dinorexmon. Its opponent (p1) has ≥1 memory when memory is on p0's side (positive).
        g.players[0].battle.push(inst(1, &["BT14-017"]));
        g.memory = 3; // memory_from(p1) = -3 → p1 has NO positive memory → no buff
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000,
            "opp has no memory → no +4000"
        );
        g.memory = -3; // memory_from(p1) = 3 ≥1 → opponent has memory → +4000
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000 + 4000,
            "opp ≥1 memory → +4000"
        );
    }

    // [All Turns] play-lock: while it's the opponent's (p1's) turn and p1 has ≥1 memory, p1 can't
    // hard-play a ≤6000-DP Digimon; a 7000-DP one is fine.
    #[test]
    fn opponent_cant_hard_play_le_6000_with_memory() {
        let reg = Registry::new(vec![&CARD, &SMALL_6K, &BIG_7K]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // memory_from(p1) = 3 ≥1 → the lock condition holds (opp of p0 has memory)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-017"])); // p0's Dinorexmon
        g.players[1].hand = vec!["T-S6K".into(), "T-B7K".into()];
        let mut e = Engine::new(g, &reg);
        // Try to hard-play the 6000-DP Digimon (hand idx 0) — must be illegal (no-op).
        let r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        assert_eq!(
            r,
            StepResult::Idle,
            "the ≤6000 hard-play is illegal → no-op"
        );
        assert!(
            e.committed().players[1].hand.iter().any(|x| x == "T-S6K"),
            "the 6000-DP Digimon stayed in hand (play blocked)"
        );
        // The 7000-DP Digimon (above threshold) plays normally.
        let mut e2 = {
            let mut g2 = Game::new();
            g2.turn = 1;
            g2.phase = Phase::Main;
            g2.turn_count = 6;
            g2.memory = -3;
            g2.next_iid = 30;
            g2.players[0].battle.push(inst(1, &["BT14-017"]));
            g2.players[1].hand = vec!["T-B7K".into()];
            Engine::new(g2, &reg)
        };
        let r2 = e2.act(Action::PlayFromHand { player: 1, idx: 0 });
        assert_eq!(r2, StepResult::Idle);
        assert!(
            e2.committed().players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B7K")),
            "the 7000-DP Digimon (above threshold) played"
        );
    }

    // Negative: the opponent has no memory → the lock is inert (the ≤6000 plays).
    #[test]
    fn no_lock_when_opponent_has_no_memory() {
        let reg = Registry::new(vec![&CARD, &SMALL_6K]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3; // memory_from(p1) = -3 → p1 (opp of p0) has NO memory → lock inert
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-017"]));
        g.players[1].hand = vec!["T-S6K".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-S6K")),
            "no opp memory → the ≤6000 Digimon plays"
        );
    }
}
