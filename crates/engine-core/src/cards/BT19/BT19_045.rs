//! BT19-045 FunBeemon（ファンビーモン） — Digimon / Green·Black / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Insectoid]·[X Antibody]·[Royal Base]·[LIBERATOR].
//! Digivolve: Green·Black Lv.2: Cost 1 (the printed "Green/Black Lv.2 cost 1" → TWO single-colour OR
//!   lines, §4-24 — NEVER one `&[Green,Black]` AND line) PLUS [Special Digivolution Condition]
//!   [Digivolve] Lv.2 w/[Royal Base] trait: Cost 0.
//! Effect: {Security} [All Turns] All of your [Royal Base] trait Digimon get +1000 DP.
//!         [Your Turn] When this Digimon would digivolve into a Digimon card with the [Royal Base]
//!         trait, reduce the digivolution cost by 1.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q3097.

use crate::cards::prelude::*;

/// "All of your [Royal Base] trait Digimon" — a friendly field Digimon with the [Royal Base] trait.
fn field_royal_base(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt19_045::TRAIT_EXACT_1.matches(&d)
}

/// "a Digimon card with the [Royal Base] trait" — the digivolve-INTO target predicate.
fn into_royal_base_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt19_045::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT19-045",
    name: "ファンビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed Green·Black Lv.2 cost-1 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[Royal Base] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::INSECTOID,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::LIBERATOR,
    ],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_royal_base_digimon,
    }],
    persistent: &[
        // {Security} [All Turns]: while this card lies FACE UP in security, +1000 DP to the owner's
        // [Royal Base] field Digimon (the M8 zone persistent).
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(field_royal_base),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
        // Inherited [All Turns] +1000 DP (self), while a digivolution card under a carrier.
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Royal Base] Digimon card (a {Security} buff recipient AND a digivolve-INTO target).
    static RB_DIGIMON: CardDef = CardDef {
        number: "T-RB",
        name: "RoyalBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            // accepts a green Lv.3 source (FunBeemon).
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-PLN4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY // NO [Royal Base] trait → the window must NOT fire
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_split_and_special() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ローヤルベース"] && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "X-Antibody is hyphenated"
        );
    }

    // {Security}: while FunBeemon is a FACE-UP security card, the owner's [Royal Base] field Digimon
    // get +1000 DP; a non-[Royal Base] Digimon is unaffected; face-down → not live.
    #[test]
    fn security_buffs_royal_base_only_while_face_up() {
        use crate::SecCard;
        let reg = Registry::new(vec![&CARD, &RB_DIGIMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RB"])); // a [Royal Base] field Digimon
        g.players[0].battle.push(inst(2, &["T-PLN"])); // non-[Royal Base]
        g.players[0].security = vec![SecCard {
            card: "BT19-045".into(),
            faceup: true,
        }];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 1000,
            "[Royal Base] Digimon +1000 while FunBeemon is a face-up security card"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            2000,
            "non-[Royal Base] unaffected"
        );
        g.players[0].security[0].faceup = false;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "face-down FunBeemon does not grant the {{Security}} buff"
        );
    }

    // [Your Turn] window: digivolving FunBeemon INTO a [Royal Base] card reduces the cost by 1
    // (3 − 1 = 2), with NO decision (the reduction is unconditional).
    #[test]
    fn window_reduces_royal_base_digivolve_by_one() {
        let reg = Registry::new(vec![&CARD, &RB_DIGIMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-045"])); // FunBeemon on the field
        g.players[0].hand = vec!["T-RB".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // No answers: the reduction is unconditional, so the effect raises no decision.
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "digivolve cost 3 reduced by 1 = 2");
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["BT19-045", "T-RB"],
            "FunBeemon digivolved into the [Royal Base] card"
        );
    }

    // "When THIS Digimon would digivolve": a bystander FunBeemon must NOT hand its −1 to a
    // DIFFERENT Digimon digivolving into a [Royal Base] card (the cross-instance responder pool
    // polls its box; the self-iid gate rejects it — pass-2 sweep, revert-proven).
    #[test]
    fn bystander_funbeemon_gives_no_discount() {
        static G3: CardDef = CardDef {
            number: "T-G3",
            name: "Green3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RB_DIGIMON, &G3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G3"])); // the digivolving Digimon (no FunBeemon)
        g.players[0].battle.push(inst(2, &["BT19-045"])); // bystander FunBeemon
        g.players[0].hand = vec!["T-RB".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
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

    // Digivolving INTO a NON-[Royal Base] card does NOT open the window (full cost paid).
    #[test]
    fn window_does_not_fire_for_non_royal_base() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-045"]));
        g.players[0].hand = vec!["T-PLN4".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            10 - 3,
            "non-[Royal Base] target → full cost 3, no reduction"
        );
    }

    // Inherited [All Turns] +1000 DP surfaces while FunBeemon is a digivolution card under a carrier.
    #[test]
    fn inherited_plus_1000() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-045", "T-CAR"]));
        let e = Engine::new(g, &reg);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            4000 + 1000,
            "inherited +1000 DP"
        );
    }
}
