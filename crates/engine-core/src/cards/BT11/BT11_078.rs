//! BT11-078 Soulmon（ソウルモン） — Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, [Ghost], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted in battle, delete the Digimon it battled.)
//!         [All Turns] All of your Digimon with ＜Retaliation＞ get +2000 DP.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT11-078",
    name: "ソウルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST],
    properties: &[Property::Retaliation],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::Always,
        apply: PersistentApply::RecipientConditional {
            condition: |ctx| {
                ctx.self_iid
                    .clone()
                    .as_ref()
                    .is_some_and(|iid| ctx.has_keyword(iid, Property::Retaliation))
            },
            grants: &[NonKeywordModifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A friendly Digimon WITH ＜Retaliation＞ (printed) and one WITHOUT.
    static RETAL_MON: CardDef = CardDef {
        number: "T-RET",
        name: "Retmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Retaliation],
        ..CardDef::EMPTY
    };
    static PLAIN_MON: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // +2000 lands on every friendly ＜Retaliation＞ Digimon (incl. Soulmon itself), NOT on a non-
    // ＜Retaliation＞ one, and NOT on the opponent's ＜Retaliation＞ Digimon.
    #[test]
    fn plus_2000_only_to_friendly_retaliation_digimon() {
        let reg = Registry::new(vec![&CARD, &RETAL_MON, &PLAIN_MON]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT11-078"])); // Soulmon (has ＜Retaliation＞)
        g.players[0].battle.push(inst(2, &["T-RET"])); // friendly ＜Retaliation＞ Digimon
        g.players[0].battle.push(inst(3, &["T-PLN"])); // friendly non-＜Retaliation＞ Digimon
        g.players[1].battle.push(inst(10, &["T-RET"])); // an OPPONENT ＜Retaliation＞ (not boosted)
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 2000,
            "Soulmon itself +2000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000 + 2000,
            "friendly ＜Retaliation＞ +2000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            5000,
            "non-＜Retaliation＞ unchanged"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 10),
            5000,
            "opponent ＜Retaliation＞ unchanged"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 2 (the beneficiary, NOT the source) to consult its modifiers — Soulmon's board-wide
    /// persistent contributes +2000 (proven via `effective_dp` above), so the fold lands a
    /// `MOD\tBT11-078` record.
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
        let reg = Registry::new(vec![&CARD, &RETAL_MON, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT11-078"])); // source, stays alive
        g.players[0].battle.push(inst(2, &["T-RET"])); // beneficiary
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 2), 5000 + 2000); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 2),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
