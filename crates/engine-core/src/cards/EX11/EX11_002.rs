//! EX11-002 Hiyarimon（ヒヤリモン） — Digi-Egg / Blue / Lv.2 / In-Training / [Lesser]/[LIBERATOR].
//! Number: EX11-002 · Name: Hiyarimon · Card Type: Digi-Egg · Colour: Blue · Level: 2 · DP: — ·
//!   Cost: — · Attribute: — · Form: In-Training · Traits: [Lesser]/[LIBERATOR].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [Your Turn] While your opponent has no Digimon with digivolution cards, this [Ice-Snow] trait
//!     Digimon can also attack your opponent's unsuspended Digimon.
//! [Security] (none)
//! Q&A: Q6044 — "while your opponent has no Digimon with XX" is ALSO met when the opponent has no
//!   Digimon at all (the negative "none-with-digivolution-cards" is vacuously true).

use crate::cards::prelude::*;

/// True when the controller's OPPONENT has ≥1 battle-area Digimon WITH digivolution cards (§4-3-2,
/// face-down ones included). Static read (no effective DP/keyword) — the BT6-020 negative scan.
fn opponent_has_digimon_with_digivolution(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).any(|inst| {
        digivolution_card_count(pctx.game, inst.iid()) >= 1
            && top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    })
}

/// inherited `[Your Turn]` self-grant: while the carrier is [Ice-Snow] AND the opponent has no
/// Digimon with digivolution cards, may also attack the opponent's unsuspended Digimon.
fn attack_unsuspended_condition(pctx: &PersistentCtx) -> bool {
    let carrier_is_ice_snow = pctx
        .this_card()
        .is_some_and(|d| crate::card_query::catalog::ex11_002::TRAIT_EXACT_1.matches(&d));
    carrier_is_ice_snow && !opponent_has_digimon_with_digivolution(pctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX11-002",
    name: "ヒヤリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: attack_unsuspended_condition,
            grants: &[Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Ice-Snow] carrier (over Hiyarimon).
    static ICE_HOST: CardDef = CardDef {
        number: "T-ICE",
        name: "アイスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    // A non-[Ice-Snow] carrier.
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An UNSUSPENDED opponent Digimon (normally untargetable; the grant relaxes it).
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_UNDER: CardDef = CardDef {
        number: "T-FUND",
        name: "Foundmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_suspended(suspended)
            .with_entered_turn(1)
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX11-002");
        assert_eq!(CARD.card_type, CardType::DigiEgg);
        assert_eq!(CARD.level, 2);
        assert!(
            !CARD.dp.exists() && !CARD.play_cost.exists(),
            "Digi-Egg has no DP / cost"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "レッサー型"));
        assert_eq!(CARD.effects.len(), 0, "no triggered box");
        assert_eq!(CARD.persistent.len(), 1, "the inherited persistent grant");
        assert!(matches!(CARD.persistent[0].active_at, ActiveAt::Inherited));
        assert!(matches!(CARD.persistent[0].turn, TurnScope::YourTurn));
    }

    // [Ice-Snow] carrier + opponent has no Digimon with digivolution cards → may attack the
    // UNSUSPENDED opponent Digimon (legal only via the grant). Driven through the real engine.
    #[test]
    fn attacks_unsuspended_when_condition_met() {
        let reg = Registry::new(vec![&CARD, &ICE_HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-002", "T-ICE"], false)); // 5000
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // UNSUSPENDED 4000, no dv cards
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
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000 foe was deleted by the attack the grant allowed"
        );
    }

    // Opponent HAS a Digimon with digivolution cards → the grant is off → the unsuspended attack is
    // illegal (no-op). Revert-proof for the negative-scan gate.
    #[test]
    fn no_grant_when_opponent_has_digimon_with_digivolution() {
        let reg = Registry::new(vec![&CARD, &ICE_HOST, &FOE, &FOE_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-002", "T-ICE"], false));
        // opponent Digimon WITH a digivolution card (stack len 2).
        g.players[1]
            .battle
            .push(inst(10, &["T-FUND", "T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle,
            "the unsuspended attack is illegal while the opponent has a dv-stacked Digimon"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "attack rejected"
        );
    }

    // A NON-[Ice-Snow] carrier never gets the grant (the self-descriptor guard). Revert-proof.
    #[test]
    fn no_grant_for_non_ice_snow_carrier() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-002", "T-PLN"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // unsuspended, no dv cards
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle,
            "a non-[Ice-Snow] carrier cannot attack the unsuspended Digimon"
        );
    }

    // Q6044: the condition is also met when the opponent has NO Digimon at all — the grant is on
    // (pure-modifier read, no attack target needed).
    #[test]
    fn q6044_met_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &ICE_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-002", "T-ICE"], false));
        // opponent field empty
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
            "Q6044: no opponent Digimon → condition met → grant on"
        );
    }

    // [Your Turn] gate: on the opponent's turn the grant is off.
    #[test]
    fn no_grant_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &ICE_HOST]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = 0)
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-002", "T-ICE"], false));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods.contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
            "[Your Turn] — no grant on the opponent's turn"
        );
    }
}
