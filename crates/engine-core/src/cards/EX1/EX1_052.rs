//! EX1-052 Etemon（エテモン） — Digimon / Black / Lv.5 / DP 7000 / play 8 / Ultimate / Virus / [Puppet].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect] [Your Turn] When this Digimon digivolves into a Digimon card with [Etemon] in its name in
//!   your hand, reduce the memory cost of the digivolution by 1.
//! [Inherited] [Your Turn] While this Digimon has [Etemon] in its name, it gains ＜Jamming＞. (This
//!   Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//! Q&A: Q3239 — the digivolve-cost reduction does NOT apply when this Digimon is in the BREEDING area
//!   (only a battle-area source).

use crate::card_query::catalog::ex1_052 as query;
use crate::cards::prelude::*;

/// The TARGET hand card has [Etemon] in its name — the cost-cut predicate.
fn into_etemon_name(def: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&def)
}

/// Inherited `[Your Turn]`: while the carrier (host) has [Etemon] in its name, grant ＜Jamming＞.
fn jamming_while_etemon_condition(pctx: &PersistentCtx) -> bool {
    pctx.game
        .battle(pctx.controller)
        .find(|b| Some(b.iid()) == pctx.self_iid.clone())
        .and_then(|b| top_card_def(pctx.game, pctx.registry, b.iid()))
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-052",
    name: "エテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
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
    traits: &[crate::TypeTrait::PUPPET],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: Some(DigivolveOrigin::Hand),
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_etemon_name,
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: jamming_while_etemon_condition,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 hand card named "MetalEtemon" (contains "エテモン") to digivolve Etemon into.
    static METAL: CardDef = CardDef {
        number: "T-METAL",
        name: "メタルエテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A host whose name does NOT contain "エテモン" (the ＜Jamming＞ negative case).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: digivolving Etemon into a hand [Etemon]-name card costs 1 less (3 → 2 memory).
    #[test]
    fn digivolve_into_etemon_name_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &METAL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX1-052"])); // Etemon as a battle-area top (Top → live)
        g.players[0].hand = vec!["T-METAL".into()];
        g.players[0].deck = vec!["T-METAL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-METAL")),
            "Etemon digivolved into MetalEtemon"
        );
        // Reduced cost 2 (3 − 1): memory 5 → 3. Without the reduction it would be 2.
        assert_eq!(
            c.memory, 3,
            "digivolution cost reduced by 1 (paid 2, not 3)"
        );
    }

    // [Inherited][Your Turn]: while the carrier's name contains "エテモン", it gains ＜Jamming＞.
    #[test]
    fn inherited_grants_jamming_only_while_etemon_named() {
        let reg = Registry::new(vec![&CARD, &METAL, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.next_iid = 40;
        // Etemon buried under a "MetalEtemon" host (name contains "エテモン") → ＜Jamming＞.
        g.players[0].battle.push(inst(1, &["EX1-052", "T-METAL"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Keyword(Property::Jamming)),
            "＜Jamming＞ granted while the carrier is [Etemon]-named"
        );
        // Buried under a host with no "エテモン" in its name → no ＜Jamming＞.
        g.players[0].battle.clear();
        g.players[0].battle.push(inst(2, &["EX1-052", "T-PLAIN"]));
        assert!(
            !crate::collect_modifiers(&g, &reg, 2).contains(&Modifier::Keyword(Property::Jamming)),
            "no ＜Jamming＞ when the carrier is not [Etemon]-named"
        );
    }
}
