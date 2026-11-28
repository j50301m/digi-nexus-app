//! BT2-112 BlackWarGreymon（ブラックウォーグレイモン） — Black Digimon, Lv.6, DP 12000, cost 13, [Dragonkin].
//! Effect: While your opponent has a Digimon with 10000 DP or more in play, reduce the memory cost
//!         to play this card from your hand by 6.
//!         [When Attacking] If you attack your opponent's Digimon with the highest DP, unsuspend
//!         this Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! §2-5: each Digimon tied for highest DP satisfies the highest-DP condition.

use crate::cards::prelude::*;

/// box1: -6 while the opponent has a ≥10000-DP Digimon in play (read at play time, card in hand).
fn play_cost_reduction(c: &PersistentCtx) -> i32 {
    if c.controller > 1 {
        return 0; // defensive: out-of-range controller (zero-panic, never index)
    }
    let opp = 1 - c.controller;
    let opp_has_10k = c.game.battle(opp).any(|b| c.dp(&b.iid()) >= 10000);
    if opp_has_10k { 6 } else { 0 }
}

fn attack_trigger(ctx: &Ctx) -> bool {
    let Event::Attacking {
        target: AttackTarget::Digimon(target),
        ..
    } = ctx.event.clone()
    else {
        return false;
    };
    // Ties at the highest effective DP qualify at attack declaration.
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let max = CardNumber::highest(opps.iter().map(|i| ctx.dp(i)));
    if !max.exists() {
        return false;
    }
    ctx.dp(&target) == max
}

fn when_attacking_highest(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-112",
    name: "ブラックウォーグレイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Mega,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    play_cost_mods: &[PlayCostMod {
        reduction: play_cost_reduction,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you attack your opponent's Digimon with the highest DP, unsuspend this Digimon.",
            "【アタック時】最もDPの高い相手のデジモンにアタックしたとき、このデジモンをアクティブにする。",
            "【攻擊時】攻擊對方DP值最高的數碼寶貝時，此數碼寶貝置為活動狀態。",
            "【攻击时】当攻击对方场上DP最高的数码宝贝时，将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(attack_trigger)),
            run: |ctx| when_attacking_highest(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000), // ≥ 10000 ⇒ triggers box1
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn play_cost_reduced_by_six_when_opp_has_10k() {
        // Digivolve onto a Lv.5 base; pay the digivolve cost — but the box1 reduction is a PLAY
        // cost mod, so test the play path: play BlackWarGreymon from hand. With an 11000-DP
        // opponent Digimon in play, cost 13 − 6 = 7.
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // afford the reduced cost; assert the delta
        g.players[0].hand = vec!["BT2-112".into()];
        g.players[1].battle.push(stack_of(10, &["T-BIG"], false)); // 11000 ⇒ reduce by 6
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 3); // 10 − (13 − 6) = 3
    }

    #[test]
    fn no_reduction_without_10k_opponent() {
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 13; // need the full cost
        g.players[0].hand = vec!["BT2-112".into()];
        g.players[1].battle.push(stack_of(10, &["T-SML"], false)); // 4000 < 10000
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 0); // 13 − 13 = 0, full cost
    }

    #[test]
    fn unsuspends_when_attacking_highest_dp_digimon() {
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        // Attacker is BlackWarGreymon (12000) over a Lv.5 base.
        g.players[0]
            .battle
            .push(stack_of(1, &["T-LV5", "BT2-112"], false));
        // Opponent: an 11000 (highest) suspended target + a 4000.
        g.players[1].battle.push(stack_of(10, &["T-BIG"], true)); // 11000 = highest, suspended
        g.players[1].battle.push(stack_of(11, &["T-SML"], true)); // 4000
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(
            !atk.suspended,
            "unsuspended after attacking the highest-DP Digimon"
        );
    }

    #[test]
    fn does_not_unsuspend_when_attacking_lower_dp_digimon() {
        // Attacking the 4000 while an 11000 (higher) sits in play ⇒ the target is NOT the highest
        // ⇒ the box does nothing. The attack suspends the attacker (§11-2-5), and since the box did
        // NOT fire, it stays suspended afterwards.
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-LV5", "BT2-112"], false));
        g.players[1].battle.push(stack_of(10, &["T-BIG"], true)); // 11000, the highest
        g.players[1].battle.push(stack_of(11, &["T-SML"], true)); // 4000, the target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(11),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(
            atk.suspended,
            "attacking suspended it and the box did NOT unsuspend (not highest)"
        );
    }
}
