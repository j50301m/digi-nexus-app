//! BT11-008 Bearmon（ベアモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beast], Vaccine.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When this Digimon's attack target is switched, this Digimon
//!            gets +3000 DP for the turn.
//! Security: (none)
//!
//! References: Q2053.

use crate::cards::prelude::*;

fn inherited_target_switched(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::TargetSwitched { attacker } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "THIS Digimon's attack target" — the carrier must be the attacker whose target switched.
    if Some(attacker.clone()) != ctx.self_iid.clone() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: attacker,
        delta: 3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-008",
    name: "ベアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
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
            "[Your Turn][Once Per Turn] When this Digimon's attack target is switched, this Digimon gets +3000 DP for the turn.",
            "【自分のターン】[ターンに1回]このデジモンのアタックの対象が変更されたとき、このターンの間、このデジモンをDP+3000。",
            "【我方回合】［每回合1次］此數碼寶貝的攻擊對象變更時，在這個回合，此數碼寶貝的DP值+3000。",
            "【我方的回合】[每回合1次]当此数码宝贝的攻击对象被变更时，本回合中，此数码宝贝的DP+3000。",
        ),
    }],
    effects: &[Effect::new(
        When::TargetSwitched,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_target_switched(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier (the attacker carrying Bearmon inherited) + a <Blocker> defender to switch the target.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Q2053: p0 attacks the player; p1 blocks → the carrier's attack target switches → the inherited
    // box gives the carrier +3000 DP for the turn.
    #[test]
    fn plus_3000_when_this_digimon_target_switched() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // The attacker (iid 1) over a buried Bearmon (inherited box live).
        g.players[0]
            .battle
            .push(inst(1, &["BT11-008", "T-CAR"], false));
        g.players[1].battle.push(inst(2, &["T-BLK"], false)); // <Blocker>, unsuspended
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "base DP before the switch"
        );
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // p1 declares the block with the <Blocker> (iid 2) → target switches.
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            8000,
            "carrier +3000 on the switch"
        );
    }
}
