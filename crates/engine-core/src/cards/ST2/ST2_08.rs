//! ST2-08 WereGarurumon（ワーガルルモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, [Beastkin].
//! Digivolve: cost 3 from Lv.4 Blue.
//! Effect: (none)
//! Inherited: [Your Turn] While your opponent has a Digimon with no digivolution cards,
//!            this Digimon gains ＜Security Attack +1＞.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST2-08",
    name: "ワーガルルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    persistent: &[Persistent {
        // [Your Turn] While your opponent has a Digimon with no digivolution cards, this
        // Digimon gains <Security Attack +1>.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                !pctx
                    .matching(InstanceFilter::opponent_digimon().max_digivolution_cards(0))
                    .is_empty()
            },
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static NAKED: CardDef = CardDef {
        number: "T-NAK",
        name: "Nakedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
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
    fn security_attack_plus_one_when_opponent_has_a_naked_digimon() {
        // p1 has a naked Digimon ⇒ p0's [ST2-08-inherited, Top] checks 1 + 1 = 2 security.
        let reg = Registry::new(vec![&CARD, &TOP, &NAKED, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST2-08", "T-TOP"]));
        g.players[1].battle.push(stack_of(2, &["T-NAK"])); // naked ⇒ condition holds
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 0); // both checked (count 2)
    }

    // §4-3-2: a FACE-DOWN digivolution card counts, so this opponent is not bare and the grant
    // never happens — one extra security check is a difference the player sees immediately.
    #[test]
    fn a_face_down_digivolution_card_is_not_a_naked_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &NAKED, &EGG, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST2-08", "T-TOP"]));
        g.players[1]
            .battle
            .push(stack_of(2, &["T-NAK"]).with_facedown_digivolution(vec!["T-EGG".to_string()]));
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 1); // only 1 checked (count 1)
    }

    #[test]
    fn no_bonus_when_opponent_has_no_naked_digimon() {
        // p1's only Digimon has a digivolution card ⇒ no grant ⇒ checks just 1 security.
        let reg = Registry::new(vec![&CARD, &TOP, &NAKED, &EGG, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST2-08", "T-TOP"]));
        g.players[1].battle.push(stack_of(2, &["T-EGG", "T-NAK"])); // not naked
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 1); // only 1 checked (count 1)
    }
}
