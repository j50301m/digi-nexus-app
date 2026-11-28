//! BT21-011 Shoutmon（シャウトモン） — Digimon / Red·Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Mini Dragon]/[Xros Heart]/[Hero].
//! Digivolve: Red/Yellow Lv.2: Cost 1 (the two single-colour OR lines, §4-24).
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Xros Heart]/[Hero] trait: Cost 0
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [Xros Heart] or [Hero]
//!     trait, reduce the digivolution cost by 1.
//!   [On Deletion] ＜Save＞
//! [Inherited] [Your Turn] This Digimon with the [Xros Heart] trait gains ＜Rush＞.
//! [Security] (none)
//!
//! Q&A references: Q4521.

use crate::cards::prelude::*;

/// "into a Digimon card with the [Xros Heart] or [Hero] trait" — the discount target predicate.
fn xros_heart_or_hero(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt21_011::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt21_011::TRAIT_EXACT_2.matches(&d)
}

/// inherited `[Your Turn]` ＜Rush＞ while the carrier's top has the [Xros Heart] trait.
fn xros_heart_rush_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt21_011::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-011",
    name: "シャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Xros Heart]/[Hero] trait: Cost 0 (OR → two lines).
        DigivolveReq {
            level: Some(2),
            traits: &["クロスハート"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            traits: &["ヒーロー"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MINI_DRAGON,
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::HERO,
    ],
    prints_save: true, // [On Deletion] ＜Save＞ (§4-23-1)
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: xros_heart_or_hero,
    }],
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
            "[On Deletion] ＜Save＞",
            "【消滅時】≪セーブ≫",
            "【消滅時】《儲存》",
            "【消灭时】《保存》",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: xros_heart_rush_condition,
            grants: &[Modifier::Keyword(Property::Rush)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red Lv.2 source so Shoutmon is the digivolving top.
    static RED2: CardDef = CardDef {
        number: "T-R2",
        name: "Red2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Xros Heart] Lv.4 hand target whose printed line accepts a Lv.3 red source for cost 3.
    static XH4: CardDef = CardDef {
        number: "T-XH4",
        name: "XrosHeart4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN_CARRIER: CardDef = CardDef {
        number: "T-PC",
        name: "PlainCarrier",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static XH_CARRIER: CardDef = CardDef {
        number: "T-XHC",
        name: "XrosCarrier",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] reduce-by-1: Shoutmon digivolving into a [Xros Heart] target pays 3 − 1 = 2.
    #[test]
    fn discount_into_xros_heart() {
        let reg = Registry::new(vec![&CARD, &RED2, &XH4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R2", "BT21-011"])); // Shoutmon top over a Lv.2
        g.players[0].hand = vec!["T-XH4".into()];
        g.players[0].deck = vec!["T-R2".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(
            e.committed().memory,
            6,
            "[Xros Heart] line cost 3 − 1 = 2 (8 → 6)"
        );
    }

    // [On Deletion] ＜Save＞: Shoutmon dies in battle → it may be placed under one of your Tamers.
    #[test]
    fn on_deletion_save_places_under_a_tamer() {
        static TAMER: CardDef = CardDef {
            number: "T-TAM",
            name: "Tamermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED2, &TAMER, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-011"])); // 1000 DP — loses the battle
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        let mut defender = inst(3, &["T-BIG"]);
        defender.suspended = true; // §11-2: only a suspended Digimon may be attacked
        g.players[1].battle.push(defender);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(3),
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Tamer is still in play");
        assert!(
            tamer.stack().iter().any(|x| x == "BT21-011"),
            "＜Save＞ tucked the deleted Shoutmon under the Tamer: {:?}",
            tamer.stack()
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "BT21-011"));
    }

    // Inherited ＜Rush＞ only while the carrier's top has the [Xros Heart] trait.
    #[test]
    fn inherited_rush_gated_by_xros_heart_carrier() {
        let reg = Registry::new(vec![&CARD, &PLAIN_CARRIER, &XH_CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-011", "T-XHC"])); // Xros Heart carrier
        g.players[0].battle.push(inst(2, &["BT21-011", "T-PC"])); // plain carrier
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "＜Rush＞ on a [Xros Heart] carrier"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Rush),
            "no ＜Rush＞ on a non-[Xros Heart] carrier"
        );
    }

    #[test]
    fn prints_save_for_on_deletion() {
        assert!(CARD.prints_save, "[On Deletion] ＜Save＞ → prints_save");
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
    }
}
