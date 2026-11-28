//! EX2-034 Andromon（アンドロモン） — Digimon / Black / Lv.5 / DP 6000 / play 8 / Ultimate / Vaccine / [Cyborg].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!            the opponent to attack it instead.)
//!          [Opponent's Turn] All of your Digimon with ＜Blocker＞ get +2000 DP.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX2-034",
    name: "アンドロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::RecipientConditional {
            condition: |ctx| {
                ctx.self_iid
                    .clone()
                    .as_ref()
                    .is_some_and(|iid| ctx.has_keyword(iid, Property::Blocker))
            },
            grants: &[NonKeywordModifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLOCKER_MON: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static PLAIN_MON: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // On the opponent's turn: Andromon itself + a friendly ＜Blocker＞ get +2000; a non-＜Blocker＞
    // friendly does not. On your own turn nothing applies.
    #[test]
    fn opponent_turn_blockers_get_2000() {
        let reg = Registry::new(vec![&CARD, &BLOCKER_MON, &PLAIN_MON]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-034"])); // Andromon (prints ＜Blocker＞)
        g.players[0].battle.push(inst(2, &["T-BLK"])); // friendly ＜Blocker＞
        g.players[0].battle.push(inst(3, &["T-PLN"])); // friendly non-＜Blocker＞

        g.turn = 1; // opponent's turn → the aura is live
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000 + 2000,
            "Andromon itself +2000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000 + 2000,
            "friendly ＜Blocker＞ +2000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            5000,
            "non-＜Blocker＞ unaffected"
        );

        g.turn = 0; // your turn → aura off
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000,
            "no bonus on your own turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window, deleting the
    /// beneficiary (iid 2, distinct from the source at iid 1) — forces the immunity fold to
    /// consult its modifiers — the persistent contributes +2000 (proven above), so the fold lands
    /// a `MOD\tEX2-034` record.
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLOCKER_MON, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["EX2-034"])); // source, stays alive
        g.players[0].battle.push(inst(2, &["T-BLK"])); // beneficiary
        g.players[1].battle.push(inst(99, &["T-DEL"])); // owned by the turn player (p1)
        assert_eq!(crate::effective_dp(&g, &reg, 2), 7000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 2),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
