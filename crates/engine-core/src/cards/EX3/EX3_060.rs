//! EX3-060 ExTyrannomon（エクスティラノモン） — Purple/Green Digimon, Lv.5, DP 9000, play cost 7, Ultimate, [Puppet],
//! Vaccine, rarity U.
//! Digivolve: Purple/Green Lv.4, cost 3 (§4-24 dual-colour = two single-colour OR lines).
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!         opponent to attack it instead.)
//!         [All Turns] While this Digimon has no digivolution cards, it can't attack or block.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// `[All Turns]`: while this instance has NO digivolution cards, it can't attack or block.
fn cant_act_without_digivolution_cards_condition(pctx: &PersistentCtx) -> bool {
    // §4-3-2: a face-down digivolution card is a digivolution card.
    let has_under = pctx
        .this_instance()
        .map_or(0, |instance| instance.digivolution_len())
        >= 1;
    !has_under
}

pub static CARD: CardDef = CardDef {
    number: "EX3-060",
    name: "エクスティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: cant_act_without_digivolution_cards_condition,
            grants: &[
                Modifier::Restrict(Restriction::Attack),
                Modifier::Restrict(Restriction::Block),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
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

    // No digivolution cards → can't attack or block; still prints ＜Blocker＞ (but the block is barred).
    #[test]
    fn no_digivolution_cards_cant_attack_or_block() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-060"])); // no under-card
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "can't block"
        );
    }

    // §4-3-2: a face-down digivolution card (＜Training＞ etc.) is a digivolution card → no restriction.
    #[test]
    fn a_face_down_digivolution_card_lifts_the_restriction() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX3-060"]).with_facedown_digivolution(vec!["T-UND".into()]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can attack"
        );
        assert!(
            !mods.contains(&Modifier::Restrict(Restriction::Block)),
            "can block"
        );
    }

    // With a digivolution card → no restriction; ＜Blocker＞ is usable.
    #[test]
    fn with_digivolution_card_no_restriction() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-UND", "EX3-060"])); // ExTyrannomon over 1 under-card
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can attack"
        );
        assert!(
            !mods.contains(&Modifier::Restrict(Restriction::Block)),
            "can block"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "＜Blocker＞ present"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes the Attack/Block restrictions
    /// (proven above), so the fold lands a `MOD\tEX3-060` record.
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
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX3-060"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the fold DOES contribute the restrictions"
        );

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
