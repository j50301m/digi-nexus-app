//! EX1-036 Togemon（トゲモン） — Digimon / Green / Lv.4 / DP 5000 / play 4 / Champion / Data / [Vegetation].
//! Digivolve: Green Lv.3: Cost 2.
//! [Effect] (none)
//! [Inherited]
//!   [Your Turn][Once Per Turn] When one of your opponent's Digimon is suspended, this Digimon gets
//!     +2000 DP for the turn.
//! [Security] (none)

use crate::cards::prelude::*;

fn inherited_opponent_suspended_dp(ctx: &Ctx) -> RunResult {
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
    number: "EX1-036",
    name: "トゲモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your opponent's Digimon is suspended, this Digimon gets +2000 DP for the turn.",
            "【自分のターン】[ターンに1回]相手のデジモンがレストしたとき、このターンの間、このデジモンのDPを+2000する。",
            "【我方回合】［每回合1次］對方的數碼寶貝休息時，在這個回合，此數碼寶貝的DP值+2000。",
            "【我方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，本回合中，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_opponent_suspended_dp(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 host carrying Togemon as a digivolution card (so the inherited box is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A p0 [Main] option that suspends the opponent's Digimon (iid 10) — a real suspend transition.
    fn suspend_opp(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
            iid: ctx.game.test_reference(10),
        }]))
    }
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspender",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| suspend_opp(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: suspending an opponent's Digimon on your turn gives the Togemon carrier +2000 DP.
    #[test]
    fn opponent_suspended_grants_carrier_plus_2000() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-036", "T-HOST"])); // carrier over buried Togemon
        g.players[0].hand = vec!["T-SUSP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // the opponent Digimon to suspend
        let base = crate::effective_dp(&g, &reg, 1);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            base + 2000,
            "carrier gained +2000 DP for the turn"
        );
    }

    // [Your Turn] gate: on the OPPONENT's turn the box does not fire (no DP buff).
    #[test]
    fn no_buff_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — but p1 suspends p0's Digimon? No: SUSPENDER suspends iid 10.
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-036", "T-HOST"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].hand = vec!["T-SUSP".into()]; // p1 (opponent) suspends its own iid 10
        let base = crate::effective_dp(&g, &reg, 1);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            base,
            "no buff — it isn't the Togemon controller's turn"
        );
    }
}
