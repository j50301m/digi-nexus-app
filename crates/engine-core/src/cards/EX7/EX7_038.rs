//! EX7-038 Gotsumon（ゴツモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, Data, [Rock]/[NSp].
//! Digivolve: Black/Green Lv.2: Cost 0 (§4-24 dual-colour = TWO single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.2 w/[NSp] trait: Cost 0.
//! [Effect]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! [Security] (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX7-038",
    name: "ゴツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    // §4-24 dual-colour Black/Green Lv.2 cost 0 = two single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[NSp] trait: Cost 0 (colour-free trait line).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ROCK, crate::TypeTrait::NSP],
    properties: &[Property::Blocker],
    // Inherited ＜Reboot＞: a role-scoped grant of `Property::Reboot`, live only while buried.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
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

    // Printed ＜Blocker＞ is live while in play.
    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX7-038"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // Inherited ＜Reboot＞ is granted to the carrier while Gotsumon is a digivolution card under it.
    #[test]
    fn inherited_reboot_grants_to_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.next_iid = 10;
        // Stack bottom→top: Gotsumon (inherited carrier), Carriermon (top).
        g.players[0].battle.push(inst(1, &["EX7-038", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "the carrier gains ＜Reboot＞ from the buried Gotsumon"
        );
    }

    // REVERT-PROOF: a bare Gotsumon on top (not buried) does NOT grant ＜Reboot＞ to itself via the
    // inherited box (the grant is `ActiveAt::Inherited` — only live under a carrier).
    #[test]
    fn no_reboot_when_not_buried() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX7-038"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "the inherited ＜Reboot＞ is not active on the top card itself"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Reboot＞ (proven
    /// above), so the fold lands a `MOD\tEX7-038` record.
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
        let reg = Registry::new(vec![&CARD, &CARRIER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX7-038", "T-CAR"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
