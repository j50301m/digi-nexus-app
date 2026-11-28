//! BT8-077 BlackGatomon（ブラックテイルモン） — Purple/Yellow Digimon, Lv.4, DP 6000, play cost 5, Champion,
//! [Dark Animal], Virus.
//! Digivolve: Cost 3 from a Lv.3 [Purple] OR [Yellow].
//! Effect: ＜Rush＞ (This Digimon can attack the turn it comes into play.)
//! Inherited: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the
//!            Digimon it was battling.)
//! Security: (none)

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT8-077",
    name: "ブラックテイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Oracle line "PurpleYellow 3 from Lv.3" — a 2-colour card's digivolve requirement is
        // satisfied by a Lv.3 source of EITHER colour (§8-1-2-1 OR), encoded as TWO single-colour
        // lines (the ST10-04/06 convention; `digivolve_line_ok` ANDs a line's `colors`).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    properties: &[Property::Rush],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed ＜Rush＞ is live while BlackGatomon is the active top.
    #[test]
    fn top_card_has_rush_not_retaliation() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT8-077"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "printed ＜Rush＞ on top"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "＜Retaliation＞ is inherited-only, not on the top card"
        );
    }

    // Inherited ＜Retaliation＞ grants to the carrier; the printed ＜Rush＞ does NOT (icon = top-only).
    #[test]
    fn inherited_grants_retaliation_only() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT8-077", "T-TOP"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "carrier gains ＜Retaliation＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Rush),
            "the printed ＜Rush＞ icon doesn't pass to the carrier"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Retaliation＞
    /// (proven above), so the fold lands a `MOD\tBT8-077` record.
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
        let reg = Registry::new(vec![&CARD, &TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT8-077", "T-TOP"]));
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
