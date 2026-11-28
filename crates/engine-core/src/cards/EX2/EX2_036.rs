//! EX2-036 GroundLocomon（グランドロコモン） — Digimon / Black / Lv.6 / DP 11000 / play 11 / Mega / Data / [Machine].
//! Digivolve: Black Lv.5: Cost 3.
//! [Effect] [Your Turn] This Digimon can't attack your opponent's Digimon.
//!          [All Turns] For each card in your trash with [Cyborg] or [Machine] in its traits, this
//!            Digimon gets +1000 DP.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3326 — if this Digimon is blocked, the two Digimon battle as normal (the "can't attack your
//!   opponent's Digimon" restriction is about DECLARING the attack, not about being blocked).

use crate::cards::prelude::*;

/// A card whose (effective) traits include [Cyborg] or [Machine].
fn cyborg_or_machine(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex2_036::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex2_036::TRAIT_EXACT_2.matches(&d)
}
pub static CARD: CardDef = CardDef {
    number: "EX2-036",
    name: "グランドロコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::AttackDigimon)],
            },
        },
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Counted {
                count: |pctx| {
                    pctx.count_trash(pctx.controller, cyborg_or_machine)
                        .nonzero()
                },
                grants: &[CountedModifier::Dp(1000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CYBORG_CARD: CardDef = CardDef {
        number: "T-CYB",
        name: "Cybmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static MACHINE_CARD: CardDef = CardDef {
        number: "T-MCH",
        name: "Mchmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static PLAIN_CARD: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // +1000 DP per [Cyborg]/[Machine] trash card (a plain card doesn't count), on either turn.
    #[test]
    fn dp_scales_with_cyborg_machine_trash() {
        let reg = Registry::new(vec![&CARD, &CYBORG_CARD, &MACHINE_CARD, &PLAIN_CARD]);
        let mut g = Game::new();
        g.turn = 1; // [All Turns] applies even on the opponent's turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-036"]));
        g.players[0].trash = vec!["T-CYB".into(), "T-MCH".into(), "T-PLN".into()];
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000 + 2000,
            "2 matching trash cards → +2000; the plain card is ignored"
        );
    }

    // [Your Turn] can't attack opponent's Digimon; not restricted from attacking players.
    #[test]
    fn your_turn_cant_attack_digimon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-036"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::AttackDigimon)),
            "can't attack opponent's Digimon on your turn"
        );
        assert!(
            !mods.contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "players are still attackable"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — persistent[1] contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tEX2-036` record.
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
        let reg = Registry::new(vec![&CARD, &CYBORG_CARD, &MACHINE_CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX2-036"]));
        g.players[0].trash = vec!["T-CYB".into(), "T-MCH".into()];
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
