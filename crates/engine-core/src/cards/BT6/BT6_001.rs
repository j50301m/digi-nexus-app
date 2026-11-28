//! BT6-001 DemiMeramon（プチメラモン） — Red Digi-Egg, Lv.2, In-Training, [Flame].
//! Effect: (none)
//! Inherited: [When Attacking] When this Digimon attacks a player, it gets +1000 DP for the turn.
//! Security: (none)
//!
//! References: Q1398, §11-2-7-6.

use crate::cards::prelude::*;

fn when_attacking_player(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if matches!(
        ctx.event.clone(),
        Event::Attacking {
            target: AttackTarget::Player,
            ..
        }
    ) {
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: me,
            delta: 1000,
            duration: Duration::ThisTurn,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT6-001",
    name: "プチメラモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLAME],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] When this Digimon attacks a player, it gets +1000 DP for the turn.",
            "【アタック時】プレイヤーにアタックしたとき、このターンの間、このデジモンのDPを+1000する。",
            "【攻擊時】攻擊玩家時，在這個回合，此數碼寶貝的DP值+1000。",
            "【攻击时】当攻击玩家时，本回合中，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_player(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 red top sitting over DemiMeramon, attacking the player.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // DP 1000 (< the attacker's 2000): with NO inherited bonus the attacker out-DPs it and
    // SURVIVES the §14 battle, so the test can read `has_dp_buff` after the attack. (An equal-DP
    // target would §14-2-1 double-KO the attacker before the assertion — that masked the real
    // "no bonus on a Digimon target" check.)
    static VICT: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }
    fn has_dp_buff(inst: &Instance, delta: i32) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Dp(d) if d == delta))
    }

    #[test]
    fn plus_1000_when_attacking_the_player() {
        let reg = Registry::new(vec![&CARD, &TOP, &SEC, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-001", "T-TOP"], false));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(has_dp_buff(atk, 1000));
    }

    #[test]
    fn no_bonus_when_attacking_a_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &SEC, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-001", "T-TOP"], false));
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true)); // suspended target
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
        assert!(!has_dp_buff(atk, 1000)); // attacked a Digimon ⇒ no bonus
    }
}
