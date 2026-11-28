//! ST15-01 Koromon（コロモン） — Black Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [All Turns][Once Per Turn] When an attack target is switched, this Digimon gets
//!            +1000 DP until the end of the turn.
//! Security: (none)
//!
//! References: §11-2-7-2/3.

use crate::cards::prelude::*;

fn on_target_switched(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(me) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: me,
            delta: 1000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST15-01",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns][Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns][Once Per Turn] When an attack target is switched, this Digimon gets +1000 DP until the end of the turn.",
            "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、ターン終了まで、このデジモンをDP+1000。",
            "【雙方回合】［每回合1次］攻擊對象變更時，在回合結束前，此數碼寶貝的DP值+1000。",
            "【双方的回合】[每回合1次]当攻击对象被变更时，直到回合结束为止，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::TargetSwitched,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_target_switched(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A small black <Blocker> for the defender, so a block actually switches the attack target
    // (its low DP lets the buffed host survive the battle so we can read its effective DP).
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    // A host carrying Koromon as a digivolution card (the +1000 lands on this instance).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn target_switch_by_block_grants_host_1000_dp() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &HOST]);
        let mut g = Game::new();
        g.turn = 0; // p0 attacks; p1 blocks → the attack target switches
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0's attacker carrying Koromon as its digivolution card.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST15-01", "T-HOST"]));
        // p1's <Blocker> + a suspended target so the attack is legal on a Digimon.
        g.players[1].battle.push(stack_of(2, &["T-BLK"]));
        let mut victim = stack_of(3, &["T-HOST"]);
        victim.suspended = true;
        g.players[1].battle.push(victim);
        let base = crate::effective_dp(&g, &reg, 1);
        let mut e = Engine::new(g, &reg);
        // p0 attacks the suspended victim; p1 may block with iid 2.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::AwaitDecision
        );
        // p1 blocks → the target switches → Koromon's [All Turns] TargetSwitched fires on the host.
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // The host (iid 1) survived (3000 + 1000 buff = 4000 vs the 1000 blocker) → its effective
        // DP reads the +1000 this-turn buff, and the blocker was deleted.
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host alive");
        assert_eq!(
            crate::effective_dp(c, &reg, host.iid),
            4000,
            "host got +1000 DP from the switch"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "blocker lost the battle"
        );
        assert!(base < crate::effective_dp(c, &reg, host.iid));
    }

    #[test]
    fn no_switch_no_buff() {
        // A direct attack on the player with no block/raid → no target switch → no buff. The host
        // attacks the player, checks 0 security (none), and stays put unbuffed.
        let reg = Registry::new(vec![&CARD, &BLOCKER, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST15-01", "T-HOST"]));
        // p1 has no blocker and no security → a plain player attack, no switch.
        let before = crate::effective_dp(&g, &reg, 1);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let after = crate::effective_dp(e.committed(), &reg, 1);
        assert_eq!(before, after, "no target switch ⇒ no +1000 DP");
    }
}
