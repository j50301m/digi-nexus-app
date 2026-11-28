//! BT8-059 Kokuwamon（コクワモン） — Black Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Machine], Data.
//! Digivolve: Lv.2: Cost 0.
//! Effect: [All Turns] Players can't ignore digivolution requirements.
//! Inherited: (none)
//! Security: (none)
//!
//! - M3 `RuleLock::IgnoreDigivolveRequirements`, fully declarative via the `rules` family
//!   (no `effects`, no decisions). While Kokuwamon is an active battle-area TOP card, the lock is
//!   SYMMETRIC — it binds BOTH players (Q1738), so `RuleEffect::UNCONDITIONAL` + `TurnScope::Always`.
//!   Every "ignoring its digivolution requirements" path is suppressed (the source-side grant line,
//!   the target-side conditional line, and the fixed-cost `Op::EffectDigivolveFromHand` /
//!   `Op::EffectDigivolveFromTrash` ops), incl. ignoring only PART of the reqs such as level (Q1741). NOT
//!   suppressed (Q1739/Q1740 boundary, all enforced in the single `rule_lock_active` scan): DNA
//!   digivolution / Burst Digivolve (their own requirement systems) and every "without paying the
//!   cost" digivolve (§1-3-9 — a cost waiver is not a requirement-ignore). The standard printed-line
//!   digivolve already enforces requirements, so it is unaffected.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-059",
    name: "コクワモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MACHINE],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::IgnoreDigivolveRequirements,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A `[Main]` that does an ignore-reqs `Op::EffectDigivolveFromHand` of hand[0] onto its own top — the
    // path the lock must block.
    static IGNORE_REQS: CardDef = CardDef {
        number: "T-IGN",
        name: "Ignmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::EffectDigivolveFromHand {
                            target: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                            hand_index: 0,
                            payment: Payment::WithoutPaying,
                            controller: 0,
                            requirements: RequirementMode::test_ignore_all(),
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A Lv.6 whose printed reqs would NOT accept a Lv.4 source — proving the ignore-reqs path bypasses
    // them when unlocked, and is blocked when Kokuwamon is in play.
    static TARGET: CardDef = CardDef {
        number: "T-TGT",
        name: "Tgtmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // With Kokuwamon in play (Q1738 symmetric), an ignore-reqs `Op::EffectDigivolveFromHand` is blocked:
    // the hand card stays and the actor keeps its single-card stack.
    #[test]
    fn kokuwamon_blocks_ignore_reqs_digivolve() {
        let reg = Registry::new(vec![&CARD, &IGNORE_REQS, &TARGET]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-IGN"])); // the actor
        g.players[0].hand = vec!["T-TGT".into()];
        g.players[0].deck = vec!["T-IGN".into(); 2];
        // Kokuwamon on the OPPONENT side — the lock is symmetric, so it still binds p0.
        g.players[1].battle.push(inst(2, &["BT8-059"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-TGT".to_string()],
            "not digivolved"
        );
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-IGN".to_string()],
            "no card stacked (the ignore-reqs path is locked)"
        );
    }

    // Control: the SAME setup without Kokuwamon → the ignore-reqs digivolve goes through (stacks the
    // Lv.6 target onto the Lv.4 actor, + the §8-1-3 draw), proving Kokuwamon (not something else)
    // caused the block above.
    #[test]
    fn without_kokuwamon_ignore_reqs_digivolve_works() {
        let reg = Registry::new(vec![&CARD, &IGNORE_REQS, &TARGET]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-IGN"]));
        g.players[0].hand = vec!["T-TGT".into()];
        g.players[0].deck = vec!["T-IGN".into(); 2]; // §8-1-3 draw (distinct from the target)
        // no Kokuwamon anywhere.
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TGT".to_string()),
            "the target was used"
        );
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-IGN".to_string(), "T-TGT".to_string()],
            "the ignore-reqs digivolve stacked the Lv.6 onto the Lv.4 actor"
        );
    }
}
