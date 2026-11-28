//! BT11-014 GrapLeomon（グラップレオモン） — Red Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Beastkin], Vaccine.
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: ＜Raid＞ (When this Digimon attacks, you may switch the target of attack to 1 of your
//!         opponent's unsuspended Digimon with the highest DP.)
//! Inherited: [Your Turn][Once Per Turn] When this Digimon's attack target is switched, trash the
//!            top card of your opponent's security stack.
//! Security: (none)

use crate::cards::prelude::*;

fn inherited_target_switched(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::TargetSwitched { attacker } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if Some(attacker) != ctx.self_iid.clone() {
        return Ok(Outcome::Nothing); // "THIS Digimon's attack target"
    }
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-014",
    name: "グラップレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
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
            "[Your Turn][Once Per Turn] When this Digimon's attack target is switched, trash the top card of your opponent's security stack.",
            "【自分のターン】[ターンに1回]このデジモンのアタックの対象が変更されたとき、相手のセキュリティを上から1枚破棄する。",
            "【我方回合】［每回合1次］此數碼寶貝的攻擊對象變更時，從對方安全區最上面廢除1張卡片。",
            "【我方的回合】[每回合1次]当此数码宝贝的攻击对象被变更时，丢弃对方安防区最上方的1张卡牌。",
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
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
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

    // <Raid>: attacking the low opponent → switch to the highest-DP one → inherited trashes opp
    // security top.
    #[test]
    fn raid_switch_trashes_opp_security_top() {
        let reg = Registry::new(vec![&CARD, &OPP_HI, &OPP_LO, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // GrapLeomon top (its <Raid>) over a buried GrapLeomon (inherited box live).
        g.players[0]
            .battle
            .push(inst(1, &["BT11-014", "BT11-014"], false));
        // §11-2-7-1: the DECLARED target must be SUSPENDED; the high-DP <Raid> retarget candidate
        // must stay UNSUSPENDED (`highest_dp_unsuspended`).
        g.players[1].battle.push(inst(10, &["T-OHI"], false)); // highest DP, unsuspended <Raid> target
        g.players[1].battle.push(inst(11, &["T-OLO"], true)); // low DP, suspended declared target
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()]; // 2 security cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(11),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // <Raid> switch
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
            e.committed().players[1].security.len(),
            1,
            "opp security top trashed on the <Raid> switch (2 → 1)"
        );
    }
}
