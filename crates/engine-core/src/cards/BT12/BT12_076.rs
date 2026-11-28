//! BT12-076 Dobermon（ドーベルモン） — Digimon / Purple / Lv.4 / DP 5000 / play 4
//! digivolve: Purple Lv.3: cost 2 · [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/＜Save＞ in text
//! Form: Champion · Attribute: Vaccine · Traits: [Dark Animal]
//! [Effect] (none)
//! [Inherited] ＜Retaliation＞ (When this Digimon is deleted in battle, delete the Digimon it battled.)
//! [Security] (none)

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT12-076",
    name: "ドーベルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/＜Save＞ in text — SOURCE prints
        // ＜Save＞ (any colour); cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Top5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dobermon_prints_save_on_its_requirement_line() {
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD),
            "its own printed requirement line shows the ≪セーブ≫ icon (§4-23-1)"
        );
    }

    #[test]
    fn save_text_special_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.prints_save && r.level == Some(3) && r.cost == 2)
        );
    }

    // As a digivolution card, Dobermon grants the carrier ＜Retaliation＞.
    #[test]
    fn inherited_retaliation_granted_to_carrier() {
        let reg = Registry::new(vec![&CARD, &TOP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.players[0].battle.push(inst(1, &["BT12-076", "T-TOP5"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes ＜Retaliation＞ (proven via
    /// `has_keyword` above), so the fold lands a `MOD\tBT12-076` record.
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
        let reg = Registry::new(vec![&CARD, &TOP5, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.players[0].battle.push(inst(1, &["BT12-076", "T-TOP5"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
