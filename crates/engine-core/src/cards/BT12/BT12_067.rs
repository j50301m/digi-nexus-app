//! BT12-067 Betsumon（ベツモン） — Digimon / Black / Lv.5 / DP 6000 / play 6
//! digivolve: Black Lv.4: cost 3 · [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/＜Save＞ in text
//! Form: Ultimate · Attribute: Data · Traits: [Puppet]
//! [Effect] (none)
//! [Inherited] [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT12-067",
    name: "ベツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/＜Save＞ in text — the SOURCE
        // must print ＜Save＞ (any colour); cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn betsumon_prints_save_on_its_requirement_line() {
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD),
            "its own printed requirement line shows the ≪セーブ≫ icon (§4-23-1)"
        );
    }

    // The special line accepts a ＜Save＞-text Lv.4 source even off-colour, cost 3.
    #[test]
    fn save_text_special_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.prints_save && r.level == Some(4) && r.cost == 3)
        );
    }

    // As a digivolution card, Betsumon grants the carrier +1000 DP.
    #[test]
    fn inherited_dp_granted_to_carrier() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.players[0].battle.push(inst(1, &["BT12-067", "T-TOP6"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000 + 1000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT12-067` record.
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
        let reg = Registry::new(vec![&CARD, &TOP6, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.players[0].battle.push(inst(1, &["BT12-067", "T-TOP6"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000 + 1000); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
