//! BT1-115 Veedramon（ブイドラモン） — Blue Lv.4 Digimon, DP 6000, play cost 6, Champion, [Mythical Dragon], Vaccine.
//! Digivolve: cost 3 from a Lv.3 Blue.
//! Effect: [When Attacking][Once Per Turn] If you have a Tamer in play, unsuspend this Digimon.
//! Inherited: [All Turns] While you have a blue Tamer in play, this Digimon gets +1000 DP.
//! Security: (none)
//!
//! - Inherited [All Turns] persistent: while the controller has a BLUE Tamer in play, +1000 DP.
//!   Reads only static card_type/colors of the controller's battle-area cards.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-115",
    name: "ブイドラモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】［每回合1次］",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If you have a Tamer in play, unsuspend this Digimon.",
            "【アタック時】［ターンに1回］自分のテイマーがいるとき、このデジモンをアクティブにする。",
            "【攻擊時】［每回合1次］場上存在我方馴獸師時，此數碼寶貝置為活動狀態。",
            "【攻击时】［每回合1次］当我方的场上存在驯兽师时，将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(Outcome::Nothing);
                };
                if controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer()) {
                    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
                } else {
                    Ok(Outcome::Nothing)
                }
            },
        },
    )],
    persistent: &[Persistent {
        // Inherited [All Turns] While you have a blue Tamer in play, +1000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
                    d.is_tamer() && d.has_color(Color::Blue)
                })
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER_BLUE: CardDef = CardDef {
        number: "T-TMB",
        name: "BlueTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER_RED: CardDef = CardDef {
        number: "T-TMR",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.6 blue top so Veedramon can sit under it as an inherited card.
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_attacking_unsuspends_with_tamer() {
        // Veedramon attacks a player while a Tamer is in play → it unsuspends after attacking.
        let reg = Registry::new(vec![&CARD, &TAMER_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT1-115"]));
        g.players[0].battle.push(stack_of(2, &["T-TMR"])); // a Tamer in play
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        // Attacking suspends, then [When Attacking] unsuspends it back.
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
    }

    #[test]
    fn when_attacking_no_tamer_stays_suspended() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT1-115"]));
        g.players[1].security = vec!["T-FOE".into()]; // weak (4000) — Veedramon (6000) survives the check
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        // No Tamer in play → the [When Attacking] does not unsuspend, so it stays suspended.
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
    }

    #[test]
    fn inherited_plus_1000_with_blue_tamer() {
        // Veedramon as an inherited card under a Lv.6 top, with a blue Tamer in play → +1000.
        let reg = Registry::new(vec![&CARD, &TOP6, &TAMER_BLUE, &TAMER_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-115", "T-TOP6"]));
        g.players[0].battle.push(stack_of(2, &["T-TMB"])); // blue Tamer
        let e = Engine::new(g, &reg);
        crate::persistent_test_support::assert_dp_zero_boundary(e.committed(), &reg, 1, 6000);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 6000); // 5000 + 1000
    }

    // Regression: "a blue Tamer in play" is the Tamer's CURRENT colour. A printed-red
    // Tamer that an effect made blue (§2-2 gained colour, Q1728) IS a blue Tamer → +1000. (The
    // printed read answered "red" and withheld the bonus.)
    #[test]
    fn inherited_plus_1000_with_a_tamer_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &TOP6, &TAMER_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-115", "T-TOP6"]));
        let mut tamer = stack_of(2, &["T-TMR"]); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        let e = Engine::new(g, &reg);
        crate::persistent_test_support::assert_dp_zero_boundary(e.committed(), &reg, 1, 6000);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 6000);
    }

    #[test]
    fn inherited_no_bonus_with_only_red_tamer() {
        let reg = Registry::new(vec![&CARD, &TOP6, &TAMER_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-115", "T-TOP6"]));
        g.players[0].battle.push(stack_of(2, &["T-TMR"])); // red Tamer only
        let e = Engine::new(g, &reg);
        crate::persistent_test_support::assert_dp_zero_boundary(e.committed(), &reg, 1, 5000);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 5000); // no bonus
    }
}
