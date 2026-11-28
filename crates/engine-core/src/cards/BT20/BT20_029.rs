//! BT20-029 Pulsemon（パルスモン） — Digimon / Yellow·Green (DUAL) / Lv.3 / DP 1000 / play cost 3 / Rookie /
//!   Vaccine / [Beastkin]/[Abadin Electronics]/[SEEKERS].
//! Digivolve: Purple·Green Lv.2: Cost 1 (the digivolve-requirement colours are PURPLE/GREEN — a
//!   cross-colour DUAL, distinct from the card's yellow·green identity).
//! [Special Digivolution Condition] [Digivolve] [Bibimon] or Lv.2 w/[SEEKERS] trait: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with [Pulsemon] in its text or
//!     the [SEEKERS] trait, reduce the digivolution cost by 1.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1
//!     memory.
//! [Security] (none)
//! Q&A:
//!   Q4322 — "[Pulsemon] in its text" = name/traits/effects/inherited/(Rule)/reqs/DNA/etc.
//!   Q4323 — the [Your Turn] cost-reduce does NOT trigger when this card is in the breeding area and
//!     would digivolve (the engine only opens the `WouldDigivolve` window for the standard hand
//!     digivolve, not the breeding-area promotion).
//!   Q4324 — the inherited can't activate when the opponent's Digimon and the Digimon carrying this are
//!     deleted at the SAME timing (the carrier didn't survive → `WhenWinningBattle` doesn't fire).
//!
//! - DUAL: the card's colours are yellow·green, but its single digivolve line is PURPLE·GREEN (two
//!   single-colour OR lines — purple Lv.2 cost 1 AND green Lv.2 cost 1, NEVER `colors:&[Purple,Green]`).
//! - special digivolve line `[Bibimon] or Lv.2 w/[SEEKERS] trait: Cost 0` — a `name_exact: "ビビモン"`
//!   Lv.2 line PLUS a colourless Lv.2 `traits: ["シーカーズ"]` line, both cost 0.
//! - [TEXT-P]: `has_pulsemon_in_text` is the "[Pulsemon] in its text" predicate (Q4322).
//! - inherited `[All Turns][OPT]` `When::WhenWinningBattle` (BT16-047 idiom): on a battle deletion of
//!   an opponent's Digimon by THIS Digimon, gain 1 memory. The `WhenWinningBattle` trigger only fires
//!   when the carrier survived the battle (Q4324 satisfied for free).
//! - the `[Your Turn]` cost reducer is the DECLARATIVE `digivolve_cost_mods` (ST10-04) rather than
//!   an imperative `When::WouldDigivolve` responder: widened that Σ from the standard §8-1
//!   line pricing to all eleven paid digivolve paths, which was the only thing the responder form
//!   still bought. Migrating gains the drag preview (the quote now shows the discounted line) and
//!   drops the hand-written gates: "this Digimon" is implicit because the Σ is scanned per
//!   digivolve SOURCE, `[Your Turn]` is `TurnScope::YourTurn`, and the §3-4-7-3 breeding exclusion
//!   plus the §1-3-9 floor live inside the shared pricing answer.

use crate::cards::prelude::*;

/// "a Digimon card with [Pulsemon] in its text or the [SEEKERS] trait" — the §16-10 reduce target.
fn pulsemon_text_or_seekers(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt20_029::TEXT_PULSEMON.matches(&d)
            || crate::card_query::catalog::bt20_029::TRAIT_EXACT_1.matches(&d))
}

/// inherited `[All Turns][OPT]` `When::WhenWinningBattle`: this Digimon deleted an opponent's Digimon
/// in battle → gain 1 memory.
fn inherited_battle_delete_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-029",
    name: "パルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // DUAL digivolve requirement = two single-colour OR lines: PURPLE/GREEN Lv.2 cost 1.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Bibimon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ビビモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[SEEKERS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["シーカーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::ABADIN_ELECTRONICS,
        crate::TypeTrait::SEEKERS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1 memory.",
            "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、メモリー+1。",
            "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，記憶體+1。",
            "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_battle_delete_memory(ctx),
        },
    )],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: pulsemon_text_or_seekers,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [SEEKERS] Digimon that digivolves from a Lv.3 for a printed cost of 3 — the reduce target.
    static SEEKERS4: CardDef = CardDef {
        number: "T-SK4",
        name: "Seeker4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SEEKERS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.4 NON-[Pulsemon]/[SEEKERS] Digimon (control: no reduction).
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // The digivolve requirement is PURPLE/GREEN, NOT yellow (the card's colour). Two single-colour OR
    // lines (never a combined `colors:&[Purple,Green]` AND line).
    #[test]
    fn digivolve_req_is_purple_green_two_or_lines() {
        let lines: Vec<&[Color]> = CARD
            .digivolve
            .iter()
            .filter(|r| r.name_exact.is_none() && r.traits.is_empty())
            .map(|r| r.colors)
            .collect();
        assert!(
            lines.contains(&[Color::Purple].as_slice()),
            "a purple-only Lv.2 line"
        );
        assert!(
            lines.contains(&[Color::Green].as_slice()),
            "a green-only Lv.2 line"
        );
        // Each cross-colour line is single-colour (§4-24: never a 2-colour AND requirement).
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "every digivolve line is single-colour (no AND requirement)"
        );
        // Special lines: [Bibimon] name + Lv.2 [SEEKERS] trait, both cost 0.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ビビモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["シーカーズ"] && r.cost == 0)
        );
    }

    // [Your Turn]: digivolving a Lv.3 base into a [SEEKERS] Lv.4 reduces the cost by 1 (3 → 2).
    #[test]
    fn reduces_cost_into_seekers() {
        let reg = Registry::new(vec![&CARD, &SEEKERS4, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        // A Lv.3 source carrying Pulsemon as a digivolution card (the reducer is INHERITED-active? No —
        // the [Your Turn] reducer is the card's printed Top box, so Pulsemon must be the TOP being
        // digivolved). Put Pulsemon on TOP of a green Lv.3 stack? Pulsemon is Lv.3, so it IS the source.
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST", "BT20-029"], false)); // Pulsemon top over a Lv.3
        g.players[0].hand = vec!["T-SK4".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // Pulsemon (top, Lv.3) digivolves into the Seeker4 (printed line cost 3, reduced to 2).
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
        // memory 0 − (3 − 1) = −2 (the reduction applied).
        assert_eq!(e.committed().memory, -2, "cost 3 reduced by 1 → paid 2");
    }

    // "When THIS Digimon would digivolve": a bystander BT20-029 Pulsemon must NOT hand its −1 to a
    // DIFFERENT Digimon digivolving into a [SEEKERS] card (cross-instance responder pool;
    // the self-iid gate rejects it — pass-2 sweep, revert-proven).
    #[test]
    fn bystander_gives_no_discount_to_another_digimon() {
        let reg = Registry::new(vec![&CARD, &SEEKERS4, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST"], false)); // the digivolving Digimon
        g.players[0].battle.push(inst(2, &["BT20-029"], false)); // bystander BT20-029 Pulsemon
        g.players[0].hand = vec!["T-SK4".into()];
        g.players[0].deck = vec!["T-SK4".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            10 - 3,
            "full cost 3 paid — no bystander discount"
        );
    }

    // Digivolving into a NON-[Pulsemon]/[SEEKERS] card gets NO reduction (full cost 3 → −3).
    #[test]
    fn no_reduction_into_plain_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST", "BT20-029"], false));
        g.players[0].hand = vec!["T-PL4".into()];
        g.players[0].deck = vec!["T-FOE".into()];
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
        assert_eq!(
            e.committed().memory,
            -3,
            "no reduction into a plain card (full cost 3)"
        );
    }

    // Inherited [All Turns][OPT]: Pulsemon buried under a winner → on a battle deletion of an opponent,
    // gain 1 memory.
    #[test]
    fn inherited_gains_memory_on_battle_delete() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        // p0's winner: a 9000 Hostmon over Pulsemon (inherited live).
        g.players[0]
            .battle
            .push(inst(1, &["BT20-029", "T-HOST"], false));
        // p1's weak Digimon to be deleted in battle.
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp deleted in battle"
        );
        assert!(
            crate::memory_from(c, 0) >= 1,
            "gained 1 memory from the inherited box"
        );
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("ビビモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 0);
    }
}
