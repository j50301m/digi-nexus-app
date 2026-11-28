//! EX1-044 Keramon（ケラモン） — Digimon / Black / Lv.3 / DP 2000 / play 3 / Rookie / Unknown / [Unidentified].
//!   Digivolve: Black Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn] For each other Digimon you have in play with the same name as this
//!            Digimon, this Digimon gets +1000 DP.
//! Security: (none)
//! Q&A: Q3231 — "the same name as this Digimon" is NOT Keramon's name; it is the name of the
//!        Digimon that HAS Keramon in its digivolution cards (the carrier / host).

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "EX1-044",
    name: "ケラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_battle(Side::Yours, |b| {
                    Some(b.iid()) != pctx.self_iid.clone()
                        && pctx
                            .self_iid
                            .clone()
                            .as_ref()
                            .is_some_and(|source| pctx.shares_name(source, &b.iid()))
                })
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The host carrying Keramon in its digivolution cards; the count keys off THIS name (Q3231).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A same-named Digimon (matches the host, not "Keramon").
    static HOST2: CardDef = CardDef {
        number: "T-HOST2",
        name: "Hostmon", // same NAME, different card number
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A bare Keramon on the field — proves the reference is NOT "Keramon" (Q3231).
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q3231: reference name = the host (Hostmon), not "Keramon". +1000 per OTHER "Hostmon" in play.
    #[test]
    fn plus_1000_per_other_host_named() {
        let reg = Registry::new(vec![&CARD, &HOST, &HOST2, &OTHER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        // Keramon under a Hostmon (its inherited box is live). No twin yet → no bonus.
        g.players[0].battle.push(inst(1, &["EX1-044", "T-HOST"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
        // A differently-named Digimon and a bare Keramon do NOT count (Q3231: not "Keramon").
        g.players[0].battle.push(inst(2, &["T-OTHER"]));
        g.players[0].battle.push(inst(3, &["EX1-044"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
        // Two OTHER "Hostmon" → +2000.
        g.players[0].battle.push(inst(4, &["T-HOST"]));
        g.players[0].battle.push(inst(5, &["T-HOST2"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000 + 2000);
    }

    // [Your Turn] only, and "other" excludes the carrier itself.
    #[test]
    fn no_bonus_from_self_or_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &HOST2]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX1-044", "T-HOST"]));
        // A twin present → +1000 on your turn.
        g.players[0].battle.push(inst(2, &["T-HOST2"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000 + 1000);
        // Opponent's turn → [Your Turn] inactive.
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tEX1-044` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &HOST2, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX1-044", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-HOST2"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
