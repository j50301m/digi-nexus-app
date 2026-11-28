//! ST20-10 Agumon（アグモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie,
//! [Reptile/ADVENTURE/Hero], Vaccine.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[ADVENTURE]/[Hero] trait: Cost 0
//!         [Your Turn] While your opponent has a Digimon with 10000 DP or more, or your Tamers
//!         have 3 or more total colors, this Digimon can digivolve into [WarGreymon] in the hand
//!         for a digivolution cost of 4, ignoring digivolution requirements.
//! Inherited: ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! Security: (none)

use crate::cards::prelude::*;

/// O1 grant gate: "your opponent has a Digimon with 10000 DP or more, or your Tamers have 3 or
/// more total colors".
fn wargreymon_window(ctx: &PersistentCtx) -> bool {
    // The DP arm reads EFFECTIVE DP (a buffed 9000 counts at 10000). The `PersistentCtx`
    // surface contract bans effective_* reads to keep `collect_modifiers` from recursing,
    // but a `DigivolveGrant` condition is only ever evaluated from `Sim::digivolve_costs`,
    // which is NOT on the `collect_modifiers` recursion path — the direct call is safe here
    let opp_has_10k = ctx
        .matching(InstanceFilter::opponent_digimon())
        .into_iter()
        .any(|iid| ctx.dp(&iid) >= 10000);
    opp_has_10k || tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |_| true) >= 3
}

pub static CARD: CardDef = CardDef {
    number: "ST20-10",
    name: "アグモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["ヒーロー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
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
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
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
    traits: &[
        crate::TypeTrait::REPTILE,
        crate::TypeTrait::ADVENTURE,
        crate::TypeTrait::HERO,
    ],
    digivolve_grants: &[DigivolveGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        into_name: "ウォーグレイモン",
        into_pred: None,
        cost: 4,
        condition: wargreymon_window,
    }],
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

    // An opponent Digimon printed at 9000 DP — only an effective-DP buff lifts it to 10000.
    static OPP9K: CardDef = CardDef {
        number: "T-OPP9K",
        name: "Big9kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // Two-colour Tamers: together 4 distinct colours ≥ 3 — the second grant arm.
    static TAMER_RY: CardDef = CardDef {
        number: "T-TMRY",
        name: "RedYellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER_GB: CardDef = CardDef {
        number: "T-TMGB",
        name: "GreenBlackTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ST20-11 (WarGreymon ACE) is authored in this same batch — the REAL def, so the
    // alias-aware `into_name: "ウォーグレイモン"` matching is exercised against its `also_named`.
    fn registry() -> Registry {
        let wargreymon = crate::cards::card("ST20-11").expect("ST20-11 authored in this set");
        Registry::new(vec![
            &CARD, wargreymon, &OPP9K, &TAMER_RY, &TAMER_GB, &FILLER,
        ])
    }

    // DP arm: a printed-9000 opponent Digimon with a +1000 buff reads 10000 EFFECTIVE DP ⇒ the
    // grant is live. A Lv.3 Agumon jumps to the Lv.6 WarGreymon ACE (its printed Lv.5 trait
    // lines are ignored) for exactly cost 4.
    #[test]
    fn grant_fires_on_10000_effective_dp_ignoring_requirements() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST20-10"]));
        g.players[0].hand = vec!["ST20-11".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut big = stack_of(10, &["T-OPP9K"]);
        big.buffs_mut().push(Buff::rule(
            BuffKind::Dp(1000),
            crate::DurationData::ThisTurn, // 9000 printed + 1000 = 10000 effective
        ));
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        // Single grant cost {4} ⇒ no mode prompt. ST20-11's [When Digivolving] boxes then run:
        // the immunity grant skips (no Tamers) and the lowest-DP delete auto-takes the sole
        // opponent Digimon — so the whole action resolves without a decision.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            inst.stack(),
            vec!["ST20-10", "ST20-11"],
            "WarGreymon stacked via the grant"
        );
        assert_eq!(
            c.memory, 1,
            "the grant's digivolution cost 4 was paid (5 → 1)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "ST20-11's [When Digivolving] deleted the sole (lowest-DP) opponent Digimon"
        );
    }

    // Tamer arm: no big opponent Digimon, but two two-colour Tamers total 4 distinct colours
    // (≥ 3) ⇒ the grant is live by the second condition.
    #[test]
    fn grant_fires_on_three_or_more_tamer_colors() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST20-10"]));
        g.players[0].battle.push(stack_of(5, &["T-TMRY"]));
        g.players[0].battle.push(stack_of(6, &["T-TMGB"]));
        g.players[0].hand = vec!["ST20-11".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        // ST20-11's [When Digivolving]: 4 Tamer colours ⇒ 2 immunities, but WarGreymon is the
        // only Digimon — all (1) targets are forced, no pick; no opponent Digimon to delete.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(inst.stack(), vec!["ST20-10", "ST20-11"]);
        assert_eq!(c.memory, 1, "cost 4 paid");
    }

    // Neither arm holds (opponent tops out at 9000 effective, no Tamers) ⇒ no grant, and the
    // printed Lv.5 lines can't apply to a Lv.3 source ⇒ the digivolution is illegal (no-op).
    #[test]
    fn no_grant_when_neither_condition_holds() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST20-10"]));
        g.players[0].hand = vec!["ST20-11".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP9K"])); // 9000 < 10000, unbuffed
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
        assert_eq!(c.players[0].battle[0].stack(), vec!["ST20-10"], "unchanged");
        assert_eq!(
            c.players[0].hand,
            vec!["ST20-11".to_string()],
            "stayed in hand"
        );
        assert_eq!(c.memory, 5, "nothing paid");
    }

    // Inherited ＜Reboot＞: granted while Agumon is a digivolution card; not printed on the top.
    #[test]
    fn inherited_reboot_only_as_digivolution_card() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(stack_of(1, &["ST20-10", "T-OPP9K"]));
        g.players[0].battle.push(stack_of(2, &["ST20-10"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
        assert!(!crate::has_keyword(&g, &reg, 2, Property::Reboot));
    }
}
