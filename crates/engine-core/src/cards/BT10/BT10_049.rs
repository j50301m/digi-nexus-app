//! BT10-049 Ballistamon（バリスタモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion,
//! [Machine]/[Xros Heart], Vaccine.
//! Digivolve: Green Lv.3: Cost 2.
//! Special Digivolution Condition: [Digivolve] 2 from Lv.3 w/[Xros Heart] in traits.
//! Effect: [Opponent's Turn] While you have another Digimon or Tamer with [Xros Heart] in its traits
//!           in play, this Digimon gains ＜Blocker＞.
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! Inherited: [Your Turn] While this Digimon has [Shoutmon] in its name, it gains ＜Piercing＞.
//! Security: (none)

use crate::card_query::catalog::bt10_049 as query;
use crate::cards::prelude::*;

/// Whether `controller` has ANOTHER live battle Digimon-or-Tamer (≠ `self_iid`) with the [Xros Heart]
/// trait — the §1 "other" self-exclusion read from this instance's point of view.
fn another_xros_heart_in_play(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        Some(inst.iid()) != pctx.self_iid.clone()
            && top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| {
                (d.is_digimon() || d.is_tamer())
                    && crate::card_query::catalog::bt10_049::TRAIT_EXACT_1.matches(&d)
            })
    })
}

fn conditional_blocker_condition(pctx: &PersistentCtx) -> bool {
    another_xros_heart_in_play(pctx)
}

/// Inherited ＜Piercing＞ while the recipient Digimon's name contains [Shoutmon].
fn shoutmon_piercing_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-049",
    prints_save: true,
    name: "バリスタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from a Lv.3 w/[Xros Heart] in traits.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::XROS_HEART],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: conditional_blocker_condition,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: shoutmon_piercing_condition,
                grants: &[Modifier::Keyword(Property::Piercing)],
            },
        },
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-3",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
            "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
            "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
            "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| save_on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XH_TAMER: CardDef = CardDef {
        number: "T-XHT",
        name: "Xrostamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SHOUTMON: CardDef = CardDef {
        number: "T-SHO",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Opponent's Turn] ＜Blocker＞ while another [Xros Heart] Tamer is in play; off without one.
    #[test]
    fn conditional_blocker_with_another_xros_heart() {
        let reg = Registry::new(vec![&CARD, &XH_TAMER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.players[0].battle.push(inst(1, &["BT10-049"], false));
        // No other [Xros Heart] yet → no Blocker.
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Blocker));
        g.players[0].battle.push(inst(2, &["T-XHT"], false)); // another [Xros Heart] Tamer
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "another [Xros Heart] Digimon/Tamer grants ＜Blocker＞ on the opponent's turn"
        );
        // [Opponent's Turn] only.
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "off on your own turn"
        );
    }

    // The grant is "ANOTHER" — Ballistamon's own [Xros Heart] trait doesn't satisfy itself.
    #[test]
    fn own_trait_does_not_self_satisfy() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["BT10-049"], false));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "its own [Xros Heart] is not 'another' — no ＜Blocker＞"
        );
    }

    // Inherited ＜Piercing＞ while a [Shoutmon] rides on top, on your turn only.
    #[test]
    fn inherited_shoutmon_piercing() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0]
            .battle
            .push(inst(1, &["BT10-049", "T-SHO"], false));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "Shoutmon top → Piercing"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Your Turn] only"
        );
    }

    // [On Deletion] ＜Save＞: a Ballistamon deleted (DP→0 by an opponent attack) on its own side may be
    // placed under a friendly Tamer (here forced — the only Tamer).
    #[test]
    fn save_places_under_tamer_on_deletion() {
        let reg = Registry::new(vec![&CARD, &XH_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent attacks on their turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT10-049"], true)); // suspended → attackable
        g.players[0].battle.push(inst(2, &["T-XHT"], false)); // a Tamer to save under
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // 12000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // yes: ＜Save＞
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Ballistamon left the field"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().contains(&"BT10-049".to_string()),
            "the deleted Ballistamon is stored under the Tamer (＜Save＞)"
        );
    }

    #[test]
    fn two_digivolve_lines_present() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["クロスハート"] && r.cost == 2)
        );
    }
}
