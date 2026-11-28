//! EX2-026 Gargomon（ガルゴモン） — Digimon / Green / Lv.4 / DP 5000 / play 5 / digivolve Green 2 from Lv.3
//!   / Champion / Vaccine
//! Traits: Beastkin
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve, if you have a green Tamer in play, reduce the
//!     digivolution cost by 1.
//! [Inherited]
//!   [Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, this Digimon gets
//!     +2000 DP for the turn.
//! [Security] (none)

use crate::cards::prelude::*;

fn would_digivolve_discount(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid) {
        return Ok(Outcome::Nothing); // "this Digimon would digivolve"
    }
    if !controls_green_tamer(ctx.game, ctx.registry, ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    // Mandatory reduction (no "you may"): no gate.
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

fn inherited_opp_suspended_dp2000(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-026",
    name: "ガルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, this Digimon gets +2000 DP for the turn.",
                "【自分のターン】［ターンに1回］相手のデジモンがレストしたとき、このターンの間、このデジモンをDP+2000。",
                "【我方回合】［每回合1次］對方的數碼寶貝休息時，在這個回合，此數碼寶貝的DP值+2000。",
                "【我方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，本回合中，此数码宝贝的DP+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon would digivolve, if you have a green Tamer in play, reduce the digivolution cost by 1.",
                "【自分のターン】このデジモンが進化するとき、緑の自分のテイマーがいるなら、支払う進化コスト-1。",
                "【我方回合】此數碼寶貝進化時，若場上存在我方綠色馴獸師，耗費進化消耗值-1。",
                "【我方的回合】当此数码宝贝将要进化时，若我方的场上存在绿色驯兽师，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_digivolve_discount(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_suspended_dp2000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 green Digimon Gargomon can digivolve INTO (Green Lv.4 cost 3).
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Ultimon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTMR",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Gargomon on the field digivolving INTO a Lv.5 (line cost 3): with a green Tamer the cost is
    // 3 − 1 = 2, so memory 5 → 3.
    #[test]
    fn digivolve_discount_with_green_tamer() {
        let reg = Registry::new(vec![&CARD, &LV5, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-026"], false)); // Gargomon (the source that digivolves)
        g.players[0].battle.push(inst(2, &["T-GTMR"], false)); // green Tamer → discount live
        g.players[0].hand = vec!["T-L5".into()];
        g.players[0].deck = vec!["T-L5".into()]; // digivolve draws 1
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
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .last()
                .unwrap(),
            "T-L5",
            "Gargomon digivolved into the Lv.5"
        );
        assert_eq!(c.memory, 3, "paid the reduced cost 2 (5 → 3)");
    }

    // Without a green Tamer the Lv.5 line costs the full 3: memory 5 → 2.
    #[test]
    fn no_discount_without_green_tamer() {
        let reg = Registry::new(vec![&CARD, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-026"], false));
        g.players[0].hand = vec!["T-L5".into()];
        g.players[0].deck = vec!["T-L5".into()];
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
        assert_eq!(e.committed().memory, 2, "paid the full cost 3 (5 → 2)");
    }

    /// The carrier Gargomon is buried under — big enough to survive the block it provokes.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    /// An opponent ＜Blocker＞ — blocking suspends it, which is the trigger under test.
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    /// p0 attacks the player; `block` decides whether the opponent's ＜Blocker＞ suspends to block.
    /// Returns the carrier's effective DP on the committed board.
    fn carrier_dp_after_attack(block: bool) -> i32 {
        let reg = Registry::new(vec![&CARD, &CARRIER, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX2-026", "T-CAR"], false));
        g.players[1].battle.push(inst(2, &["T-BLK"], false));
        g.players[1].security = vec!["T-BLK".into()];
        let mut e = Engine::new(g, &reg);
        let script: Vec<Answer> = if block {
            vec![Answer::Bool(true), Answer::Iids(vec![2])]
        } else {
            // Same two windows, declining the block: the blocker stays unsuspended.
            vec![Answer::Bool(true), Answer::Iids(vec![])]
        };
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &script,
        );
        let c = e.committed();
        crate::effective_dp(c, &reg, 1)
    }

    // Inherited `[Your Turn][OPT]`: the opponent's Digimon suspending to block gives the carrier
    // +2000 DP for the turn.
    #[test]
    fn inherited_opponent_suspension_gives_the_carrier_2000() {
        assert_eq!(carrier_dp_after_attack(true), 12000 + 2000);
    }

    // No opponent suspension ⇒ no buff.
    #[test]
    fn inherited_does_not_fire_without_an_opponent_suspension() {
        assert_eq!(carrier_dp_after_attack(false), 12000);
    }
}
