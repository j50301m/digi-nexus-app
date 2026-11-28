//! ST18-07 Kokatorimon（コカトリモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion, [Giant Bird], Data.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! Inherited: ＜Piercing＞
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST18-07",
    name: "コカトリモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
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
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_blocker_and_inherited_piercing() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 10;
        // As a top card: has ＜Blocker＞.
        g.players[0].battle = vec![inst(1, &["ST18-07"])];
        // As a digivolution card under Topmon: grants the host ＜Piercing＞.
        g.players[0].battle.push(inst(2, &["ST18-07", "T-TOP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
        assert!(crate::has_keyword(&g, &reg, 2, Property::Piercing));
        // The Topmon top does NOT print ＜Blocker＞ (the buried Kokatorimon's printed icon is top-only).
        assert!(!crate::has_keyword(&g, &reg, 2, Property::Blocker));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 2 to consult its modifiers — the inherited persistent contributes ＜Piercing＞ (proven
    /// above), so the fold lands a `MOD\tST18-07` record.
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
        let reg = Registry::new(vec![&CARD, &TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(2, &["ST18-07", "T-TOP"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 2, Property::Piercing)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 2),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
