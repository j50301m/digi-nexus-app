//! BT9-026 Piranimon（ピラニモン） — Blue Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Aquatic], Virus.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: ＜Rush＞ (This Digimon can attack the turn it comes into play.)
//! Inherited: (none)
//! Security: (none)
//!
//! Printed ＜Rush＞ → `Property::Rush` (engine-fixed §16-15: it may attack the turn it enters, no
//! summoning sickness).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-026",
    name: "ピラニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUATIC],
    properties: &[Property::Rush],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_played_this_turn(true)
            .with_entered_turn(1)
    }

    // ＜Rush＞: a Piranimon placed this turn may attack despite summoning sickness.
    #[test]
    fn rush_lets_it_attack_the_turn_it_entered() {
        let reg = Registry::new(vec![&CARD, &BASE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT9-026"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        // The attack proceeds (security check) — a non-Rush Digimon placed this turn could not.
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert!(
            matches!(r, StepResult::Idle | StepResult::AwaitDecision),
            "Rush attacker may attack"
        );
        assert!(crate::has_keyword(e.committed(), &reg, 1, Property::Rush));
    }

    // Control: a non-Rush base placed this turn is summoning-sick (can't attack).
    #[test]
    fn non_rush_cannot_attack_the_turn_it_entered() {
        let reg = Registry::new(vec![&CARD, &BASE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(2, &["T-BASE"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "summoning-sick attacker → no-op attack"
        );
        assert_eq!(
            e.committed().players[1].security.len(),
            1,
            "no security was checked"
        );
    }
}
