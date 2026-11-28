//! EX1-051 Infermon（インフェルモン） — Digimon / Black / Lv.5 / DP 7000 / play 8 / Ultimate / Unknown /
//!   [Unidentified].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect] [Opponent's Turn][Once Per Turn] When an opponent's Digimon digivolves into a level 5 or
//!   higher Digimon, gain 1 memory.
//! [Inherited] [All Turns] All of your other Digimon with the same name as this Digimon get +2000 DP.
//! [Security] (none)
//! Q&A: Q3236 — the [Opponent's Turn] effect does NOT count a digivolution in the opponent's BREEDING
//!   area (only battle-area digivolves). Q3237 — "the same name as this Digimon" is NOT this card's
//!   printed name [Infermon]; it is the name of the Digimon that HAS this card in its digivolution
//!   cards (the carrier/host). Q3238 — if the opponent digivolves and their new Digimon's
//!   [When Digivolving] deletes THIS Infermon, no memory is gained (the reactor is gone before its
//!   trigger resolves).
//!
//! Q&A references: Q2080.

use crate::cards::prelude::*;

/// `[Opponent's Turn][Once Per Turn]`: an opponent's Digimon digivolved into a Lv≥5 → gain 1 memory.
fn on_opponent_digivolved_gain_memory(ctx: &Ctx) -> RunResult {
    let Event::OpponentDigivolvedOrStackAddedTo { digimon, owner } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[Opponent's Turn]" — only on the opponent's turn (controller is the non-turn player).
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "an opponent's Digimon" — the digivolved Digimon must be the opponent's.
    if owner == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // Q3238: no memory if THIS Infermon has already left (deleted by that digivolve's
    // [When Digivolving]). The engine drops such a pending trigger; the guard documents it.
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    // "into a level 5 or higher Digimon" — read the digivolved Digimon's current top level.
    let lvl = top_card_def(ctx.game, ctx.registry, digimon)
        .map_or(CardNumber::ABSENT, |d| d.effective_level());
    if lvl.absent_or(|l| l < 5) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "EX1-051",
    name: "インフェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Opponent's Turn][Once Per Turn]",
            "【相手のターン】［ターンに1回］",
            "【對方回合】［每回合1次］",
            "【对方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Opponent's Turn][Once Per Turn] When an opponent's Digimon digivolves into a level 5 or higher Digimon, gain 1 memory.",
            "【相手のターン】［ターンに1回］相手のデジモンがLv.5以上のデジモンに進化したとき、メモリーを+1する。",
            "【對方回合】［每回合1次］對方的數碼寶貝進化成Lv.5以上的數碼寶貝時，記憶體+1。",
            "【对方的回合】[每回合1次]当对方数码宝贝进化成Lv.5或更高等级的数码宝贝时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenOpponentDigivolvesOrStackAdded,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_opponent_digivolved_gain_memory(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourOtherSameName,
        turn: TurnScope::Always,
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

    // p1's Lv.4 base and the Lv.5 it digivolves into (cost 0, so memory only moves via the reactor).
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ULT5: CardDef = CardDef {
        number: "T-U5",
        name: "Ult5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Champion Lv.4 the opponent could digivolve into (below the Lv.5 threshold — no memory).
    static CHAMP4: CardDef = CardDef {
        number: "T-C4",
        name: "Champ4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static ROOK: CardDef = CardDef {
        number: "T-ROOK",
        name: "Rookmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A second Digimon named like the HOST — the Q3237 same-name grant recipient.
    static HOST2: CardDef = CardDef {
        number: "T-HOST2",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A field Digimon whose NAME is "Infermon" — this CARD's printed name, deliberately NOT a
    // recipient (Q3237).
    static INF2: CardDef = CardDef {
        number: "T-INF2",
        name: "インフェルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn]: the opponent digivolves a Lv.4 base into a Lv.5 → controller gains 1 memory.
    #[test]
    fn opponent_digivolve_into_lv5_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BASE4, &ULT5, &CHAMP4]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // on p1's side so p1 can act
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX1-051"])); // the reactor (Top → live)
        g.players[1].battle.push(inst(10, &["T-B4"])); // the base that will digivolve
        g.players[1].hand = vec!["T-U5".into()];
        g.players[1].deck = vec!["T-B4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 10,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-U5")),
            "p1 digivolved into the Lv.5"
        );
        // Digivolve cost 0 → memory only shifted by the reactor's +1 (−3 → −2, toward p0).
        assert_eq!(
            c.memory, -2,
            "controller gained 1 memory from the Lv.5 digivolve"
        );
    }

    // A digivolve into a Lv.4 (below the threshold) grants no memory.
    #[test]
    fn opponent_digivolve_below_lv5_no_memory() {
        let reg = Registry::new(vec![&CARD, &CHAMP4, &ROOK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX1-051"]));
        // p1 digivolves a Rookie base into the Champion (Lv.4) — below the Lv.5 threshold.
        g.players[1].battle.push(inst(10, &["T-ROOK"]));
        g.players[1].hand = vec!["T-C4".into()];
        g.players[1].deck = vec!["T-C4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 10,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            -3,
            "no memory below the Lv.5 threshold"
        );
    }

    // [Inherited][All Turns], Q3237: a buried Infermon grants +2000 to your OTHER Digimon with the
    // same name as ITS HOST — not to your other [Infermon]s.
    //
    // Q3237: the DP grant compares the current carrier name.
    #[test]
    fn inherited_buffs_others_named_like_the_host() {
        let reg = Registry::new(vec![&CARD, &HOST, &HOST2, &INF2]);
        let mut g = Game::new();
        g.turn = 0; // [All Turns] — active either turn
        g.next_iid = 40;
        // Infermon buried under a host (its inherited box is live).
        g.players[0].battle.push(inst(1, &["EX1-051", "T-HOST"]));
        // Another of your Digimon named like the HOST — receives +2000.
        g.players[0].battle.push(inst(2, &["T-HOST2"]));
        // One named [Infermon] — this card's printed name, which Q3237 says is NOT the reference.
        g.players[0].battle.push(inst(3, &["T-INF2"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000 + 2000,
            "Q3237: the same name as the HOST"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 3, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            5000,
            "Q3237: [Infermon] is the CARD's name, not this Digimon's"
        );
        // The source excludes itself (§1 "other").
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 9000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            9000,
            "the host is unchanged"
        );
    }
}
