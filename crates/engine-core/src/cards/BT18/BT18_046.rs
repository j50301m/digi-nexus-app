//! BT18-046 Waspmon（ワスプモン） — Digimon / Green·Black / Lv.4 / DP 4000 / play cost 4 / Champion / Virus /
//!   [Cyborg][X Antibody][Royal Base].
//! Digivolve: Green·Black Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Royal Base] trait: Cost 2
//!         {Security} [All Turns] All of your [Royal Base] trait Digimon get +1000 DP.
//!         [Opponent's Turn] None of your opponent's Digimon with as much or less DP as this Digimon
//!           can attack players.
//!         (Rule) Trait: Has [Insectoid] Type.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

/// "All of your [Royal Base] trait Digimon" — a friendly field Digimon with the [Royal Base] trait.
fn field_royal_base(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt18_046::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT18-046",
    name: "ワスプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Printed Green·Black Lv.3 cost-3 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Royal Base] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
    ],
    rule_traits: &["昆虫型"],
    persistent: &[
        // {Security} [All Turns]: while FACE UP in security, +1000 DP to the owner's [Royal Base]
        // field Digimon (M8 zone persistent).
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(field_royal_base),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
        // [Opponent's Turn]: opposing Digimon with DP at most this Digimon's cannot attack players.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(|card, _| card.is_digimon()),
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::SourceDpThresholdGrant {
                grants: &[Modifier::Restrict(Restriction::AttackPlayers)],
            },
        },
        // Inherited [All Turns] +1000 DP (self), while a digivolution card.
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RB_DIGIMON: CardDef = CardDef {
        number: "T-RB",
        name: "RoyalBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    // An opponent Digimon with DP 3000 (≤ 4000 → restricted on the opponent's turn).
    static OPP_LOW: CardDef = CardDef {
        number: "T-OL",
        name: "OppLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with DP 7000 (> 4000 → NOT restricted).
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OH",
        name: "OppHighmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn]: on the OPPONENT's turn, opponent Digimon with DP ≤ Waspmon's (4000) gain
    // Restrict(AttackPlayers); a higher-DP one does NOT.
    #[test]
    fn opponent_turn_restricts_le_dp_opponents() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's turn (p0 is Waspmon's controller)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-046"])); // Waspmon (4000 DP)
        g.players[1].battle.push(inst(2, &["T-OL"])); // 3000 ≤ 4000 → restricted
        g.players[1].battle.push(inst(3, &["T-OH"])); // 7000 > 4000 → not restricted
        assert!(
            crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "≤-DP opponent restricted on the opponent's turn"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 3)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            ">-DP opponent NOT restricted"
        );
    }

    // [Opponent's Turn] is turn-scoped: on YOUR (the controller's) turn, no restriction is granted.
    #[test]
    fn no_restriction_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0; // the CONTROLLER's turn → [Opponent's Turn] gate is off
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-046"]));
        g.players[1].battle.push(inst(2, &["T-OL"]));
        assert!(
            !crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "no restriction on the controller's own turn"
        );
    }

    // {Security}: while FACE UP in security, the owner's [Royal Base] field Digimon get +1000 DP.
    #[test]
    fn security_buffs_royal_base() {
        use crate::SecCard;
        let reg = Registry::new(vec![&CARD, &RB_DIGIMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RB"]));
        g.players[0].security = vec![SecCard {
            card: "BT18-046".into(),
            faceup: true,
        }];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 1000,
            "[Royal Base] Digimon +1000 while Waspmon is a face-up security card"
        );
    }

    // Inherited [All Turns] +1000 DP while a digivolution card under a carrier.
    #[test]
    fn inherited_plus_1000() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-046", "T-CAR"]));
        let e = Engine::new(g, &reg);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            7000 + 1000,
            "inherited +1000 DP"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the INHERITED box (persistent[2]) contributes +1000
    /// (proven above), so the fold lands a `MOD\tBT18-046` record.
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
        g.players[0].battle.push(inst(1, &["BT18-046", "T-CAR"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
    #[test]
    fn dp_threshold_prevents_attacking_player() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 1;
        g.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        let mut foe = Instance::new(2, vec![CARRIER.number.into()]);
        foe.buffs_mut().push(Buff::rule(
            BuffKind::Dp(CARD.dp.test_value() - CARRIER.dp.test_value()),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(foe);
        crate::persistent_test_support::assert_attack_allowed(&g, &reg, 2, false);
        g.players[1].battle[0]
            .buffs_mut()
            .push(Buff::rule(BuffKind::Dp(1), crate::DurationData::Permanent));
        crate::persistent_test_support::assert_attack_allowed(&g, &reg, 2, true);
    }
}
