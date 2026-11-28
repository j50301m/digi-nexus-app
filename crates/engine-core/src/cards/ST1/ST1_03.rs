//! ST1-03 Agumon（アグモン） — Red Digimon, Lv.3, DP 2000, play cost 3, [Reptile].
//! Effect: (none)
//! Inherited: [Your Turn] This Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST1-03",
    name: "アグモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::REPTILE],
    persistent: &[Persistent {
        // [Your Turn] This Digimon gets +1000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 red top so Agumon can sit as an inherited card and the stack reads as a
    // battle Digimon (printed DP 3000).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A DP-3500 attacker to straddle the +1000 boost.
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3500),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn your_turn_grants_plus_1000() {
        // p0's turn: [Agumon-inherited, Topmon-top] = 3000 + 1000 = 4000 > 3500 ⇒ wins.
        let reg = Registry::new(vec![&CARD, &TOP, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST1-03", "T-TOP"], false));
        g.players[1].battle.push(stack_of(2, &["T-ATK"], true)); // suspended target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].battle.len(), 0); // 3500 deleted
        assert_eq!(e.committed().players[0].battle.len(), 1); // 4000 survives
    }

    #[test]
    fn opponent_turn_no_boost() {
        // p1's turn: Agumon's [Your Turn] is inactive ⇒ the stack is only 3000, so when
        // p1's 3500 attacker hits the suspended stack, the stack loses (boost gated off).
        let reg = Registry::new(vec![&CARD, &TOP, &ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST1-03", "T-TOP"], true)); // suspended target
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1)
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].battle.len(), 0); // 3000 (no boost) deleted
    }
}
