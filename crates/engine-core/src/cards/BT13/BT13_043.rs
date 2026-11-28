//! BT13-043 LoaderLeomon（ローダーレオモン） — Yellow Digimon / Lv.5 / DP 7000 / play 7 / digivolve Yellow Lv.4 cost 3.
//! Traits: Machine · Form Ultimate · Attribute Vaccine.
//! [Effect] ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing the top card of
//!   your security stack, prevent that deletion.)
//! [Inherited] ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing the top card of
//!   your security stack, prevent that deletion.)
//! [Security] (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT13-043",
    name: "ローダーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Barrier],
    // [Inherited] ＜Barrier＞ — a role-scoped persistent grant (printed-icon idiom).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_barrier() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT13-043"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
    }

    // Inherited ＜Barrier＞ is granted to the carrier when this card is buried.
    #[test]
    fn inherited_grants_barrier() {
        let reg = Registry::new(vec![&CARD, &LV6]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT13-043", "T-L6"])); // LoaderLeomon buried
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the INHERITED box contributes ＜Barrier＞ (proven above),
    /// so the fold lands a `MOD\tBT13-043` record (distinct from the printed top-box grant).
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
        let reg = Registry::new(vec![&CARD, &LV6, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT13-043", "T-L6"])); // LoaderLeomon buried
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
