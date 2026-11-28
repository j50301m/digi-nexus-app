//! ST8-07 Wingdramon（ウイングドラモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Sky Dragon].
//! Digivolve: cost 3 from a Lv.4 Blue.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to
//!         force the opponent to attack it instead.)
//! Inherited: (none)
//! Security: (none)
//!
//! A plain printed `<Blocker>` (§16-5) — `Property::Blocker`, recomputed on read by the engine.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST8-07",
    name: "ウイングドラモン",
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
    traits: &[crate::TypeTrait::SKY_DRAGON],
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST8-07"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    #[test]
    fn blocks_an_incoming_attack_and_wins_the_battle() {
        // p1 (turn player) attacks the player; p0 may switch the attack to its <Blocker>.
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[1].battle.push(stack_of(20, &["T-ATK"])); // attacker (5000)
        g.players[0].battle.push(stack_of(1, &["ST8-07"])); // Wingdramon (7000), unsuspended
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision // block timing offered to p0
        );
        // p0 blocks with Wingdramon (iid 1).
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20)); // 5000 attacker deleted by 7000
        let blk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("blocker survives");
        assert!(blk.suspended); // §12-1-7: blocking suspended it
    }
}
