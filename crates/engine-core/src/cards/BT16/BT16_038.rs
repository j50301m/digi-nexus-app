//! BT16-038 Terriermon (X Antibody)（テリアモンX抗体） — Digimon / Green / Lv.3 / DP 1000 / play 3 /
//!   digivolve Green 0 from Lv.2 / Rookie / Vaccine / [Beast]·[X Antibody].
//! [Special Digivolution Condition] [Digivolve] [Gummymon]/[Terriermon]: Cost 0
//! [Effect] [Your Turn] When this Digimon would digivolve into a card with [Gargomon] or [Rapidmon] in
//!   its name, reduce the digivolution cost by 1.
//! [Inherited] [Your Turn] While this Digimon has [Gargomon] or [Rapidmon] in its name, it gains
//!   ＜Piercing＞.
//! [Security] (none)

use crate::card_query::catalog::bt16_038 as query;
use crate::cards::prelude::*;

/// "[Gargomon] or [Rapidmon] in its name" (alias-aware).
fn gargomon_or_rapidmon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2)
}

/// inherited `[Your Turn]` ＜Piercing＞ while the carrier's top-card name contains [Gargomon]/[Rapidmon].
fn inherited_piercing_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| gargomon_or_rapidmon(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-038",
    name: "テリアモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Gummymon]/[Terriermon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("グミモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 0,
            name_exact: Some("テリアモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: |card| gargomon_or_rapidmon(&card),
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_piercing_condition,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 card whose name contains "Gargomon", digivolves from a Green Lv.3 for cost 3.
    static GARGOMON: CardDef = CardDef {
        number: "T-GAR",
        name: "ガルゴモン",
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
    // A non-Gargomon/Rapidmon Lv.4 with the same line (no reduction).
    static OTHER4: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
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
    // A Lv.3 green source (Terriermon carries the [Your Turn] reducer on top).
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: digivolving Terriermon (top) into a Gargomon (cost-3 line) → cost reduced by 1 (→2).
    #[test]
    fn would_digivolve_into_gargomon_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &GARGOMON, &GREEN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        // A Green Lv.3 base with Terriermon (X Antibody) on top → it is the digivolving instance.
        g.players[0].battle.push(inst(1, &["T-G3", "BT16-038"]));
        g.players[0].hand = vec!["T-GAR".into()];
        g.players[0].deck = vec!["T-G3".into()]; // §8-1-3 draw
        let before = g.memory;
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
        assert_eq!(
            e.committed().memory,
            before - 2,
            "Gargomon line cost 3 − 1 = 2 (6 → 4)"
        );
    }

    // [Your Turn]: digivolving into a NON-Gargomon/Rapidmon card → no reduction (full cost 3).
    #[test]
    fn would_digivolve_into_other_no_reduction() {
        let reg = Registry::new(vec![&CARD, &OTHER4, &GREEN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G3", "BT16-038"]));
        g.players[0].hand = vec!["T-OTH".into()];
        g.players[0].deck = vec!["T-G3".into()];
        let before = g.memory;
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
        assert_eq!(
            e.committed().memory,
            before - 3,
            "no reduction → full cost 3 (6 → 3)"
        );
    }

    // inherited [Your Turn] ＜Piercing＞: while the carrier's name contains Gargomon, it gains ＜Piercing＞.
    #[test]
    fn inherited_grants_piercing_while_gargomon_name() {
        let reg = Registry::new(vec![&CARD, &GARGOMON, &GREEN3]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.next_iid = 30;
        // Carrier top = Gargomon, Terriermon (X Antibody) buried → ＜Piercing＞.
        g.players[0].battle.push(inst(1, &["BT16-038", "T-GAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "Gargomon name → ＜Piercing＞"
        );
        // A carrier whose top is NOT Gargomon/Rapidmon → no ＜Piercing＞.
        g.players[0].battle.push(inst(2, &["BT16-038", "T-G3"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Piercing),
            "non-matching name → no ＜Piercing＞"
        );
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        for (name, cost) in [("グミモン", 0), ("テリアモン", 0)] {
            let route = CARD
                .digivolve
                .iter()
                .find(|route| route.name_exact == Some(name))
                .expect("printed exact-name route");
            assert_eq!(route.level, None, "{name} has no printed level requirement");
            assert!(
                route.colors.is_empty(),
                "{name} has no printed color requirement"
            );
            assert_eq!(route.cost, cost);
        }
    }

    #[test]
    fn terriermon_level_three_evolves_but_terriermon_x_does_not() {
        let named = &crate::cards::card_bt3_046::CARD;
        let other = &crate::cards::card_bt16_038::CARD;
        let reg = Registry::new(vec![&CARD, named]);
        for (source, eligible) in [(named, true), (other, false)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[source.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![source.number.into(); 2];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action),
                eligible,
                "{} must follow the printed exact-name requirement",
                source.number,
            );
            if eligible {
                let mut engine = Engine::new(g, &reg);
                act_scripted(&mut engine, action, &[]);
                let committed = engine.committed();
                assert_eq!(
                    committed.players[0].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(CARD.number),
                );
                assert_eq!(committed.memory, 10);
                assert_eq!(committed.players[0].hand, vec![source.number.to_string()]);
            }
        }
    }
}
