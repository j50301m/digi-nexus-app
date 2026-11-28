//! BT10-060 Sparrowmon（スパロウモン） — Black Digimon, Lv.3, DP 2000, play cost 4, Rookie, [Bird]/[Twilight]/[Xros
//! Heart], Data.
//! Digivolve: Black Lv.2: Cost 0.
//! Special Digivolution Condition: [Digivolve] 0 from Lv.2 w/[Xros Heart] in traits.
//! Effect: [All Turns] While you have another Digimon or Tamer with [Xros Heart] or [Twilight] in its
//!           traits in play, this Digimon gets +3000 DP.
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! Inherited: [Opponent's Turn] While this Digimon has [Shoutmon] or [Mervamon] in its name, it gains
//!           ＜Reboot＞.
//! Security: (none)

use crate::card_query::catalog::bt10_060 as query;
use crate::cards::prelude::*;

/// ANOTHER live battle Digimon-or-Tamer (≠ `self_iid`) with [Xros Heart] or [Twilight] (§1 "other").
fn another_xh_or_twilight_in_play(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        Some(inst.iid()) != pctx.self_iid.clone()
            && top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| {
                (d.is_digimon() || d.is_tamer())
                    && (crate::card_query::catalog::bt10_060::TRAIT_EXACT_1.matches(&d)
                        || crate::card_query::catalog::bt10_060::TRAIT_EXACT_2.matches(&d))
            })
    })
}

fn conditional_plus_3000_condition(pctx: &PersistentCtx) -> bool {
    another_xh_or_twilight_in_play(pctx)
}

/// Inherited ＜Reboot＞ while the recipient's name contains [Shoutmon] or [Mervamon].
fn shoutmon_mervamon_reboot_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-060",
    prints_save: true,
    name: "スパロウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from a Lv.2 w/[Xros Heart] in traits.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::AVIAN,
        crate::TypeTrait::TWILIGHT,
        crate::TypeTrait::XROS_HEART,
    ],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: conditional_plus_3000_condition,
                grants: &[Modifier::Dp(3000)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: shoutmon_mervamon_reboot_condition,
                grants: &[Modifier::Keyword(Property::Reboot)],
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

    static TWI_TAMER: CardDef = CardDef {
        number: "T-TWT",
        name: "Twitamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TWILIGHT],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns] +3000 while another [Twilight] Tamer is in play; off without one; own trait doesn't
    // self-satisfy.
    #[test]
    fn conditional_plus_3000_dp() {
        let reg = Registry::new(vec![&CARD, &TWI_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT10-060"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "no other XH/Twilight → base DP"
        );
        g.players[0].battle.push(inst(2, &["T-TWT"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "another [Twilight] Tamer → +3000"
        );
        // On the opponent's turn too ([All Turns]).
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000, "[All Turns]");
    }

    // Inherited ＜Reboot＞ while a [Shoutmon] rides on top, on the opponent's turn only.
    #[test]
    fn inherited_reboot_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.players[0].battle.push(inst(1, &["BT10-060", "T-SHO"]));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Reboot, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "Shoutmon top → ＜Reboot＞"
        );
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "[Opponent's Turn] only"
        );
    }

    /// A Tamer with neither [Xros Heart] nor [Twilight] — a ＜Save＞ destination that does not
    /// also switch on the +3000 DP clause.
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Plaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    /// Sparrowmon (2000) attacks a 9000 blocker-less Digimon and dies; `script` answers the
    /// `[On Deletion]` ＜Save＞ window. Returns the committed board.
    fn suicide_attack(script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &PLAIN_TAMER, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT10-060"]));
        g.players[0].battle.push(inst(2, &["T-PT"]));
        let mut target = inst(3, &["T-BIG"]);
        target.suspended = true; // §11-3: a suspended Digimon is a legal attack target
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(3),
            },
            script,
        );
        e.committed().clone()
    }

    // `[On Deletion]` ＜Save＞: the deleted Sparrowmon goes under the chosen Tamer, not the trash.
    #[test]
    fn on_deletion_save_places_it_under_a_tamer() {
        let c = suicide_attack(&[Answer::Iids(vec![2])]);
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Tamer is still in play");
        assert!(
            tamer.stack().iter().any(|x| x == "BT10-060"),
            "＜Save＞ placed the card under the Tamer, stack = {:?}",
            tamer.stack()
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT10-060"),
            "it left the trash"
        );
    }

    // Declining the "you may" leaves the card in the trash.
    #[test]
    fn on_deletion_save_can_be_declined() {
        let c = suicide_attack(&[Answer::Bool(false)]);
        assert!(c.players[0].trash.iter().any(|x| x == "BT10-060"));
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Tamer is still in play");
        assert_eq!(tamer.stack(), vec!["T-PT".to_string()]);
    }

    #[test]
    fn special_digivolve_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["クロスハート"] && r.cost == 0),
            "[Digivolve] 0 from a Lv.2 w/[Xros Heart] line present"
        );
    }

    /// The Japanese face prints 「鳥型」; the English face mistranslates it as [Bird], so a
    /// requirement line written from the English face missed this card.
    #[test]
    fn a_line_requiring_the_printed_type_accepts_this_card() {
        let line = DigivolveReq {
            traits: &["鳥型"],
            ..DigivolveReq::EMPTY
        };
        assert!(
            line.traits
                .iter()
                .all(|t| crate::TraitRef::test_exact(t).matches(&crate::LiveCard::loose(&CARD)))
        );
        assert!(!crate::TraitRef::test_exact("Bird").matches(&crate::LiveCard::loose(&CARD)));
    }
}
