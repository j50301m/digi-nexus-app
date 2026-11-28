//! BT3-010 ZubaEagermon（ズバイガーモン） — Red Digimon, Lv.4, DP 4000, play cost 4, Champion,
//! [Weapon/Legend-Arms], Vaccine.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn] While this Digimon is level 7, it gains ＜Security Attack +1＞. (This
//!            Digimon checks 1 additional security card.)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-010",
    name: "ズバイガーモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::WEAPON, crate::TypeTrait::LEGEND_ARMS],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card()
                    .map_or(CardNumber::ABSENT, |card| card.effective_level())
                    == 7
            },
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP7: CardDef = CardDef {
        number: "T-TOP7",
        name: "Top7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn security_attack_plus_one_at_level_7() {
        // ZubaEagermon under a Lv.7 carrier ⇒ checks 1 + 1 = 2 when attacking the player.
        let reg = Registry::new(vec![&CARD, &TOP7, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT3-010", "T-TOP7"]));
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 0); // both checked (count 2)
    }

    #[test]
    fn no_bonus_below_level_7() {
        let reg = Registry::new(vec![&CARD, &TOP6, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT3-010", "T-TOP6"]));
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 1); // only 1 checked (count 1)
    }
}
