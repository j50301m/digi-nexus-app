//! ST4-04 Palmon（パルモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Vegetation], Data.
//! Digivolve: cost 0 from a Lv.2 Green.
//! Effect: (none)
//! Inherited: [When Attacking] If you attack an opponent's Digimon, this Digimon gets
//!            +2000 DP for the turn.
//! Security: (none)
//!
//! References: §11-2-7-6.

use crate::cards::prelude::*;

fn when_attacking_digimon(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if matches!(
        ctx.event.clone(),
        Event::Attacking {
            target: AttackTarget::Digimon(_),
            ..
        }
    ) {
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: me,
            delta: 2000,
            duration: Duration::ThisTurn,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST4-04",
    name: "パルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Rookie,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::VEGETATION],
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
            "[When Attacking] If you attack an opponent's Digimon, this Digimon gets +2000 DP for the turn.",
            "【アタック時】相手のデジモンにアタックしたとき、このターンの間、このデジモンのDPを+2000する。",
            "【攻擊時】攻擊對方的數碼寶貝時，在這個回合，此數碼寶貝的DP值+2000。",
            "【攻击时】当攻击对方的数码宝贝时，本回合中，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_digimon(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 green top that sits over Palmon and attacks (DP 3000 — survives the test
    // target after the +2000).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000), // > attacker's 3000, but < 3000 + 2000 ⇒ the buff decides the battle
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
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
    fn plus_2000_and_wins_when_attacking_a_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &VICTIM, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST4-04", "T-TOP"], false)); // attacker w/ Palmon
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true)); // suspended target (§11-2-7-1)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // attacker's 3000 + 2000 = 5000 beats the 4000 victim ⇒ victim deleted, attacker survives.
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // victim deleted
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(has_dp_buff(atk, 2000)); // M-A applied
    }

    #[test]
    fn no_bonus_when_attacking_the_player() {
        let reg = Registry::new(vec![&CARD, &TOP, &VICTIM, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST4-04", "T-TOP"], false));
        g.players[1].security = vec!["T-OPT".into()]; // an attack on the player resolves cleanly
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
        assert!(!has_dp_buff(atk, 2000)); // attacked the player ⇒ NO bonus
    }
}
