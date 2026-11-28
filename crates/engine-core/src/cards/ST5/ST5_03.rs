//! ST5-03 Agumon（アグモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Reptile], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Black.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to
//!   force the opponent to attack it instead.)
//! Inherited: (none)
//! Security: (none)
//!
//! `<Blocker>` is the printed §16-5 keyword icon → `Property::Blocker` (engine-fixed).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST5-03",
    name: "アグモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn blocker_redirects_the_attack() {
        // p1's Agumon (<Blocker>) redirects p0's attack-on-player onto itself; it suspends
        // as the §12-1-7 cost and loses the battle to the 3000 attacker (DP 1000).
        let reg = Registry::new(vec![&CARD, &SECOPT, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-ATK"));
        g.players[1].battle.push(on_field(2, "ST5-03"));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // block with Agumon
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 2)); // 1000 blocker died
        assert_eq!(e.committed().players[1].security.len(), 1); // security untouched
    }
}
