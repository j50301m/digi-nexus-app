//! BT2-003 Nyaromon（ニャロモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Opponent's Turn] While this Digimon is suspended, all of your Security Digimon
//!            get +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

// +1000 to all your Security Digimon WHILE the carrier (this egg's host) is suspended.
fn security_plus_1000_while_suspended(c: &PersistentCtx) -> i32 {
    let suspended = c
        .game
        .battle(c.controller)
        .find(|b| Some(b.iid()) == c.self_iid.clone())
        .map(|b| b.suspended())
        .unwrap_or(false);
    if suspended { 1000 } else { 0 }
}

pub static CARD: CardDef = CardDef {
    number: "BT2-003",
    name: "ニャロモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Yellow],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::OpponentTurn,
        side: SecuritySide::Yours,
        apply: security_plus_1000_while_suspended,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    // The inherited buff is exercised through a real §13-1-8-3 Security-Digimon battle (the only
    // place a Security Digimon's DP is read), mirroring ST3-12's M2 test. The carrier must be
    // SUSPENDED for the +1000 to apply; an unsuspended carrier yields the control case.
    use super::*;

    // A Lv.4 attacker: beats a bare 3000 Security Digimon, loses to a buffed 3000+1000 = 4000.
    static ATKR: CardDef = CardDef {
        number: "T-ATKR",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3500),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.4 yellow top sitting OVER Nyaromon, so its inherited security_mod is live.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Security Digimon (the revealed card in a §13-1-8-3 security battle).
    static SECDIGI: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Suspended carrier on the opponent's turn: p0's 3000 SD reads 4000 (+1000) and beats the
    // 3500 checker. Unsuspended ⇒ control: 3000 < 3500 and the checker survives.
    #[test]
    fn suspended_carrier_buffs_your_security_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &ATKR, &HOST, &SECDIGI]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (relative to p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(9, &["BT2-003", "T-HOST"], true)); // carrier SUSPENDED
        g.players[0].security = vec!["T-SEC".into()]; // p0's 3000 Security Digimon
        g.players[1].battle.push(stack_of(1, &["T-ATKR"], false)); // p1's 3500 checker
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[1].battle.len(),
            0,
            "checker deleted by 4000 SD"
        );
    }

    #[test]
    fn no_buff_when_carrier_unsuspended() {
        let reg = Registry::new(vec![&CARD, &ATKR, &HOST, &SECDIGI]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(9, &["BT2-003", "T-HOST"], false)); // carrier UNSUSPENDED ⇒ no buff
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(stack_of(1, &["T-ATKR"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[1].battle.len(),
            1,
            "3000 SD loses to 3500 checker"
        );
    }
}
