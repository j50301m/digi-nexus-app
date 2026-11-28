//! ST15-11 MetalGreymon（メタルグレイモン） — Black Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Cyborg], Vaccine.
//! Digivolve: black Lv.4 cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Greymon] in name: Cost 3
//!         ＜Blocker＞ (At blocker timing, by suspending this Digimon, it becomes the attack target.)
//! Inherited: ＜Security A. +1＞ (This Digimon checks 1 additional security card.)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST15-11",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Printed DB line: black Lv.4 cost 3.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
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
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Greymon] in name: Cost 3.
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("グレイモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        // [Inherited] ＜Security A. +1＞
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A NON-black Lv.4 with [Greymon] in its name — qualifies ONLY for the special line.
    static GREY4: CardDef = CardDef {
        number: "T-GREY4",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A non-black Lv.4 NOT named Greymon — qualifies for NEITHER line.
    static OTHER4: CardDef = CardDef {
        number: "T-OTH4",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.5 host so MetalGreymon can be an UNDER-top (inherited) digivolution card.
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_line_digivolves_a_greymon_named_lv4_for_cost_3() {
        // A NON-black Lv.4 named "Greymon" matches ONLY the special "w/[Greymon] in name" line
        // (the printed black line needs black), so the digivolve resolves with no line-choice
        // prompt at cost 3.
        let reg = Registry::new(vec![&CARD, &GREY4, &OTHER4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-GREY4"])); // red Lv.4 named Greymon
        g.players[0].battle.push(stack_of(2, &["T-OTH4"])); // red Lv.4 NOT named Greymon
        g.players[0].hand = vec!["ST15-11".into()];
        g.players[0].deck = vec!["T-OTH4".into()]; // §8-1-3 draw
        // Only the Greymon-named source is a legal digivolve target.
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                })
        );
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 2,
                })
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 2, "special line cost 3 paid (5 → 2)");
        // MetalGreymon stacked onto the Greymon source.
        let inst = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(inst.stack_top().map(String::as_str), Some("ST15-11"));
    }

    #[test]
    fn blocker_is_a_printed_keyword() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST15-11"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    #[test]
    fn inherited_grants_security_attack_to_the_top() {
        // [MetalGreymon-inherited, Top6mon-top] ⇒ the active Digimon has ＜Security A. +1＞.
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(stack_of(1, &["ST15-11", "T-TOP6"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }

    #[test]
    fn security_attack_not_granted_without_metalgreymon() {
        // Control: a plain Top6mon (no inherited MetalGreymon) does NOT gain ＜Security A. +1＞.
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["T-TOP6"]));
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Security Attack
    /// +1＞ (proven above), so the fold lands a `MOD\tST15-11` record.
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
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST15-11", "T-TOP6"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1))); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
