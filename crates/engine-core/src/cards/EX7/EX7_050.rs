//! EX7-050 Impmon（インプモン） — Purple/Red Digimon, Lv.3, DP 1000, play cost 3, Rookie, Virus, [Evil]/[LIBERATOR].
//! Digivolve: Purple/Red Lv.2: Cost 1 (§4-24 dual-colour = TWO single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] [Yaamon]: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [Dark Dragon] or
//!     [Evil Dragon] trait, reduce the digivolution cost by 1.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//!
//! Q&A references: Q3857.

use crate::cards::prelude::*;

/// The digivolution target ([`Event::WouldDigivolve::into`]) has the [Dark Dragon] or [Evil Dragon]
/// trait — the two-trait predicate that unlocks the −1 reduction.
fn into_dark_or_evil_dragon(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex7_050::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex7_050::TRAIT_EXACT_2.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-050",
    name: "インプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    // §4-24 dual-colour Purple/Red Lv.2 cost 1 = two single-colour OR lines, PLUS the [Yaamon]
    // special-dv line (exact-name, Cost 0).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 0,
            name_exact: Some("ヤーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EVIL, crate::TypeTrait::LIBERATOR],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_dark_or_evil_dragon,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dark Dragon] Lv.4 that Impmon can digivolve into (its printed line accepts a purple Lv.3).
    static DD4: CardDef = CardDef {
        number: "T-DD4",
        name: "DarkDragon4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A non-dragon Lv.4 (control: the reducer must NOT fire). Same printed digivolve line as
    // DD4, so the only difference between the two tests is the trait.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A p0 security OPTION (never a §13-1-8-3 battle) whose `[Security]` box force-digivolves the
    // instance at iid 1 into hand slot 0 for a FIXED cost of 4. This is how the §15-8-5
    // `WouldDigivolve` window gets opened while the OPPONENT is the turn player: a hand digivolve is
    // a main-phase action of the turn player, but an effect-driven one rides whatever timing its
    // source has, and a security check happens on the ATTACKER's turn.
    static SEC_DIGIVOLVER: CardDef = CardDef {
        number: "T-SECDV",
        name: "Secdigivolvermon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::EffectDigivolveFromHand {
                            target: ctx.game.test_reference(1),
                            hand_index: 0,
                            payment: Payment::Specified(4),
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
    // The opponent's attacker — it only has to start the security check.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // REVERT-PROOF: on your turn, digivolving into a [Dark Dragon]/[Evil Dragon] card reduces the
    // cost by 1 (4 → 3 paid). Reverting the trait predicate or the −1 flips the memory below.
    #[test]
    fn your_turn_reduces_into_dark_dragon() {
        let reg = Registry::new(vec![&CARD, &DD4, &PLAIN4]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["EX7-050"]));
        g.players[0].hand = vec!["T-DD4".into()];
        g.players[0].deck = vec!["T-PL4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - 3, "printed cost 4 − 1 = 3");
    }

    // Into a non-dragon card → no reduction (the full cost 4 is paid).
    #[test]
    fn no_reduction_into_non_dragon() {
        let reg = Registry::new(vec![&CARD, &DD4, &PLAIN4]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["EX7-050"]));
        g.players[0].hand = vec!["T-PL4".into()];
        g.players[0].deck = vec!["T-PL4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - 4, "full cost 4");
    }

    // The `[Your Turn]` gate itself. Everything that makes the reducer fire is deliberately left
    // TRUE here — it is Impmon's own digivolution (self-keyed) into a [Dark Dragon] card, for a cost
    // that is being paid — and only the turn moves. So the full 4 being charged can only mean the
    // turn check refused it.
    #[test]
    fn no_reduction_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &DD4, &PLAIN4, &SEC_DIGIVOLVER, &ATTACKER]);
        let mut g = base_game();
        g.turn = 1; // the opponent is the turn player
        g.memory = -3; // on their side of the slider
        g.players[0].battle.push(inst(1, &["EX7-050"]));
        g.players[0].hand = vec!["T-DD4".into()]; // the [Dark Dragon] the reducer would discount
        g.players[0].deck = vec!["T-PL4".into(); 3];
        g.players[0].security = vec![SecCard::down("T-SECDV".into())];
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Impmon is still on the field");
        assert_eq!(
            host.stack(),
            vec!["EX7-050".to_string(), "T-DD4".to_string()],
            "the security box did force the digivolve, so the window really was opened"
        );
        assert_eq!(
            c.memory,
            -3 - 4,
            "the fixed cost 4 was paid in full — [Your Turn] keeps the −1 off on the opponent's turn"
        );
    }

    // Inherited [Your Turn] +2000 DP (and OFF on the opponent's turn).
    #[test]
    fn inherited_your_turn_dp() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-050", "T-HOST"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 2000,
            "[Your Turn] +2000"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "no boost on the opponent's turn"
        );
    }
}
