//! EX7-003 Kyaromon（キャロモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser][LIBERATOR].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [Your Turn] All of your opponent's Security Digimon get -2000 DP.
//! Security: (none)
//!
//! - Inherited W4: a `SecuritySide::Opponents` `SecurityMod` (the ST19-03/EX4-009 idiom — §13-1-7 /
//!   §15-1-8): while Kyaromon sits as a digivolution card on YOUR turn, the opponent's Security
//!   Digimon each get -2000 DP (weakening the security you attack into). `TurnScope::YourTurn`,
//!   `ActiveAt::Inherited`. A face-down Security card has no instance, so a `SecurityMod` (not a
//!   `Persistent`) is the correct continuous Security-Digimon DP modifier.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX7-003",
    name: "キャロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -2000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 4000-DP host that sits ON TOP of Kyaromon (so Kyaromon's INHERITED W4 debuff is live).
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
    // A 5000-DP Security Digimon — without the W4 debuff it beats the 4000 attacker.
    static SEC5000: CardDef = CardDef {
        number: "T-S5",
        name: "Sec5000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // W4 inherited: on YOUR turn, your opponent's Security Digimon get -2000 DP. The 4000-DP host
    // (with Kyaromon buried) attacks the player; p1's 5000 Security Digimon is debuffed to 3000, so
    // the attacker WINS the §13-1-8-3 security battle and survives (without W4 it would die).
    // Reverting the -2000 (or the Opponents side) flips this: the attacker would lose.
    #[test]
    fn inherited_debuffs_opponent_security_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        // Host stack: [Kyaromon (inherited), Hostmon (top, 4000 DP attacker)].
        g.players[0].battle = vec![inst(1, &["EX7-003", "T-HOST"])];
        g.players[1].security = vec!["T-S5".into()]; // a 5000 Security Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 4000 attacker survives — W4 debuffed the 5000 Security Digimon to 3000"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the security card was checked/trashed"
        );
    }
}
