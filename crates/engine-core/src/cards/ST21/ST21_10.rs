//! ST21-10 Gabumon（ガブモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie,
//! [Reptile/ADVENTURE], Data.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[ADVENTURE] trait: Cost 0
//!         [Your Turn] While your opponent has a Digimon with 10000 DP or more, or your Tamers
//!         have 3 or more total colors, this Digimon can digivolve into [MetalGarurumon] in the
//!         hand for a digivolution cost of 4, ignoring digivolution requirements.
//! Inherited: [When Attacking] [Once Per Turn] ＜Draw 1＞. (Draw 1 card from your deck.) Then,
//!            trash 1 card in your hand.
//! Security: (none)
//!

use crate::cards::prelude::*;

/// Grant gate: "your opponent has a Digimon with 10000 DP or more, or your Tamers have 3 or
/// more total colors".
fn metalgarurumon_window(ctx: &PersistentCtx) -> bool {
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
    number: "ST21-10",
    name: "ガブモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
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
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Purple],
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
            colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::ADVENTURE],
    digivolve_grants: &[DigivolveGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        into_name: "メタルガルルモン",
        into_pred: None,
        cost: 4,
        condition: metalgarurumon_window,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
            "【アタック時】[ターンに1回]≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札1枚を破棄する。",
            "【攻擊時】［每回合1次］《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方手牌1張。",
            "【攻击时】[每回合1次]《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| draw_one_then_trash_one(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An opponent Digimon printed at 9000 DP — only an effective-DP buff lifts it to 10000.
    // Lv.5 — above ST21-11's base level cap of 4, so its on-digivolve bounce silently skips.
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
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ST21-11 (MetalGarurumon ACE) is authored in this same batch — the REAL def, so
    // the alias-aware `into_name: "メタルガルルモン"` matching is exercised against its `also_named`.
    fn registry() -> Registry {
        let metalgarurumon = crate::cards::card("ST21-11").expect("ST21-11 authored in this set");
        Registry::new(vec![
            &CARD,
            metalgarurumon,
            &OPP9K,
            &TAMER_RY,
            &TAMER_GB,
            &TOP,
            &SECOPT,
            &FILLER,
        ])
    }

    // DP arm: a printed-9000 opponent Digimon with a +1000 buff reads 10000 EFFECTIVE DP ⇒ the
    // grant is live. A Lv.3 Gabumon jumps to the Lv.6 MetalGarurumon ACE (its printed Lv.5
    // trait line is ignored) for exactly cost 4.
    #[test]
    fn grant_fires_on_10000_effective_dp_ignoring_requirements() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST21-10"]));
        g.players[0].hand = vec!["ST21-11".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut big = stack_of(10, &["T-OPP9K"]);
        big.buffs_mut().push(Buff::rule(
            BuffKind::Dp(1000),
            crate::DurationData::ThisTurn, // 9000 printed + 1000 = 10000 effective
        ));
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        // Single grant cost {4} ⇒ no mode prompt. ST21-11's [When Digivolving] bounce then
        // skips (the sole opponent Digimon is Lv.5, above the cap of 4 with no Tamer colours)
        // — so the whole action resolves without a decision.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            inst.stack(),
            vec!["ST21-10", "ST21-11"],
            "MetalGarurumon stacked via the grant"
        );
        assert_eq!(
            c.memory, 1,
            "the grant's digivolution cost 4 was paid (5 → 1)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 was above ST21-11's bounce cap and stayed"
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
        g.players[0].battle.push(stack_of(1, &["ST21-10"]));
        g.players[0].battle.push(stack_of(5, &["T-TMRY"]));
        g.players[0].battle.push(stack_of(6, &["T-TMGB"]));
        g.players[0].hand = vec!["ST21-11".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        // ST21-11's [When Digivolving] bounce: no opponent Digimon at all ⇒ skip, no decision.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(inst.stack(), vec!["ST21-10", "ST21-11"]);
        assert_eq!(c.memory, 1, "cost 4 paid");
    }

    // Neither arm holds (opponent tops out at 9000 effective, no Tamers) ⇒ no grant, and the
    // printed Lv.5 line can't apply to a Lv.3 source ⇒ the digivolution is illegal (no-op).
    #[test]
    fn no_grant_when_neither_condition_holds() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST21-10"]));
        g.players[0].hand = vec!["ST21-11".into()];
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
        assert_eq!(c.players[0].battle[0].stack(), vec!["ST21-10"], "unchanged");
        assert_eq!(
            c.players[0].hand,
            vec!["ST21-11".to_string()],
            "stayed in hand"
        );
        assert_eq!(c.memory, 5, "nothing paid");
    }

    // Inherited [When Attacking][Once Per Turn]: draws 1, then trashes 1 from the now-larger
    // hand (the just-drawn card is a legal trash candidate — the ST6-03 contract).
    #[test]
    fn inherited_when_attacking_draws_then_trashes_a_hand_card() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // Gabumon inherited under a Lv.4 attacker.
        g.players[0].battle.push(stack_of(1, &["ST21-10", "T-TOP"]));
        g.players[0].hand = vec!["T-OPT".into()]; // 1 existing hand card
        g.players[0].deck = vec!["T-FILL".into()]; // 1 to draw
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        // Attacking the player fires the inherited draw-then-trash; 2 candidates ⇒ a choice.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // Trash candidate 0 (the existing hand card "T-OPT").
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-FILL".to_string()]); // drew T-FILL, trashed T-OPT
        assert!(c.players[0].deck.is_empty());
        assert!(c.players[0].trash.iter().any(|x| x == "T-OPT"));
    }

    // [Once Per Turn] (the rider ST6-03 lacks): a second attack the same turn (re-armed by
    // unsuspending on a cloned committed state — `used_once` lives in `Game`) neither draws
    // nor prompts a trash.
    #[test]
    fn inherited_draw_trash_is_once_per_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["ST21-10", "T-TOP"]));
        g.players[0].hand = vec!["T-OPT".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].deck.len(),
            1,
            "first attack drew 1"
        );
        // Re-arm the attacker on the committed state and attack again the SAME turn.
        let mut g2 = e.committed().clone();
        for inst in &mut g2.players[0].battle {
            inst.suspended = false;
        }
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle,
            "[Once Per Turn] — no trash pick on the second attack"
        );
        let c = e2.committed();
        assert_eq!(c.players[0].deck.len(), 1, "no second draw");
        assert_eq!(c.players[0].hand.len(), 1, "hand untouched");
    }
}
