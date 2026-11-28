//! BT11-010 Grizzlymon（グリズモン） — Red Digimon, Lv.4, DP 5000, play cost 5, Champion, [Beast], Vaccine.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: ＜Raid＞ (When this Digimon attacks, you may switch the target of attack to 1 of your
//!         opponent's unsuspended Digimon with the highest DP.)
//! Inherited: [Your Turn][Once Per Turn] When this Digimon's attack target is switched, this Digimon
//!            gets +3000 DP for the turn.
//! Security: (none)
//!
//! References: Q2055.

use crate::cards::prelude::*;

fn inherited_target_switched(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::TargetSwitched { attacker } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if Some(attacker.clone()) != ctx.self_iid.clone() {
        return Ok(Outcome::Nothing); // "THIS Digimon's attack target"
    }
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: attacker,
        delta: 3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-010",
    name: "グリズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    properties: &[Property::Raid],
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

    // <Raid> highest-DP target precedent: an attacker over a buried Grizzlymon (inherited box) with
    // <Raid>, two unsuspended opponents at different DP → on attack, the target switches to the
    // highest-DP one and the inherited box fires.
    static OPP_HI: CardDef = CardDef {
        number: "T-OHI",
        name: "OppHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_LO: CardDef = CardDef {
        number: "T-OLO",
        name: "OppLow",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // <Raid>: attacking the LOW opponent → may switch to the highest-DP unsuspended opponent; the
    // switch fires the inherited +3000.
    #[test]
    fn raid_switch_grants_plus_3000() {
        // Grizzlymon ITSELF as the top (its <Raid> is printed on the top) over a digivolution card
        // carrying its own inherited box → both the printed <Raid> and the inherited fire on it.
        let reg = Registry::new(vec![&CARD, &OPP_HI, &OPP_LO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Grizzlymon on top, over a buried Grizzlymon (the inherited carrier). It is unsuspended.
        g.players[0]
            .battle
            .push(inst(1, &["BT11-010", "BT11-010"], false));
        // §11-2-7-1: the DECLARED target must be a SUSPENDED opponent Digimon. The high-DP
        // <Raid> retarget candidate must stay UNSUSPENDED (`highest_dp_unsuspended`).
        g.players[1].battle.push(inst(10, &["T-OHI"], false)); // highest DP (7000), unsuspended <Raid> target
        g.players[1].battle.push(inst(11, &["T-OLO"], true)); // low DP (3000), suspended declared target
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "base DP before the switch"
        );
        let mut e = Engine::new(g, &reg);
        // Attack the LOW opponent; <Raid> offers a switch to the highest-DP unsuspended opponent.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(11),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // <Raid> yes/no to switch.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // pick the highest-DP target (iid 10) if asked.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            8000,
            "the <Raid> switch fired the inherited +3000"
        );
    }
}
