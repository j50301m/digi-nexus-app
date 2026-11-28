//! BT8-064 Greymon（グレイモン） — Black Digimon, Lv.4, DP 6000, play cost 5, Champion, [Dinosaur], Virus.
//! Digivolve: Black/Red Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Opponent's Turn] While you have a red Digimon in play, this Digimon gains ＜Blocker＞.
//!            (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent
//!            to attack it instead.)
//! Security: (none)
//!
//! Q&A references: Q1746.

use crate::cards::prelude::*;

/// "While you have a RED Digimon in play" — the controller has any field Digimon whose TOP card's
/// printed colours include Red (Q1746: includes the carrier itself). A static-colour read only, so
/// it is safe to call from a `DpAndKeyword` persistent (no recursion).
fn has_red_digimon(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid())
            .is_some_and(|d| d.is_digimon() && d.has_color(Color::Red))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT8-064",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    // Oracle digivolve line (qa-all): "BlackRed 2 from Lv.3" — a Lv.3 source must be black OR red
    // (§8-1-2-1 multi-colour requirement line), cost 2, so two single-colour lines (the ST10-04
    // convention; `digivolve_line_ok` ANDs a line's `colors`). (oracle.txt's "Lv.2" was a garbled
    // crawl; the qa-all card header is authoritative.)
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: has_red_digimon,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_TOP: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A plain black Lv.5 top — carries the Greymon inherited box, is NOT red itself.
    static BLACK_TOP: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn] + a red Digimon in play → the inherited carrier gains ＜Blocker＞.
    #[test]
    fn blocker_on_opponent_turn_with_red_in_play() {
        let reg = Registry::new(vec![&CARD, &BLACK_TOP, &RED_TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        // iid 1: a black top over Greymon (the inherited box rides here); NOT red itself.
        g.players[0].battle.push(stack_of(1, &["BT8-064", "T-BLK"]));
        // No red yet → no ＜Blocker＞.
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no red Digimon in play → no ＜Blocker＞"
        );
        // Add a red Digimon → grant goes live.
        g.players[0].battle.push(stack_of(2, &["T-RED"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "a red Digimon in play grants ＜Blocker＞ on the opponent's turn"
        );
    }

    // Regression: "a red Digimon in play" is the Digimon's CURRENT colour. A
    // printed-black Digimon an effect made red (§2-2 gained colour, Q1728) IS red → ＜Blocker＞.
    // (The printed read answered "black" and withheld it.)
    #[test]
    fn blocker_with_a_digimon_that_is_red_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &BLACK_TOP]);
        let mut g = Game::new();
        g.turn = 1;
        g.players[0].battle.push(stack_of(1, &["BT8-064", "T-BLK"]));
        let mut ally = stack_of(2, &["T-BLK"]); // printed BLACK
        ally.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(ally);
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // Q1746: a carrier whose OWN top is red satisfies the condition by itself.
    #[test]
    fn carrier_being_red_satisfies_condition() {
        let reg = Registry::new(vec![&CARD, &RED_TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.players[0].battle.push(stack_of(1, &["BT8-064", "T-RED"])); // red top over Greymon
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the carrier's own red top counts (Q1746)"
        );
    }

    // [Opponent's Turn] gate: on the controller's OWN turn the grant is inactive even with a red
    // Digimon in play.
    #[test]
    fn no_blocker_on_your_own_turn() {
        let reg = Registry::new(vec![&CARD, &BLACK_TOP, &RED_TOP]);
        let mut g = Game::new();
        g.turn = 0; // controller's own turn
        g.players[0].battle.push(stack_of(1, &["BT8-064", "T-BLK"]));
        g.players[0].battle.push(stack_of(2, &["T-RED"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Opponent's Turn] only — no ＜Blocker＞ on your own turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the inherited persistent contributes
    /// ＜Blocker＞ (proven above), so the fold lands a `MOD\tBT8-064` record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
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
        let reg = Registry::new(vec![&CARD, &RED_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT8-064", "T-RED"]));
        g.players[1].battle.push(stack_of(99, &["T-DEL"])); // owned by the turn player (p1)
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
