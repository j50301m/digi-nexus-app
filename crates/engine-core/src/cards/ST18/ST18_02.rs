//! ST18-02 Biyomon（ピヨモン） — Green/Red Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Bird], Vaccine.
//! Digivolve: Green Lv.2: Cost 1 / Red Lv.2: Cost 1.
//! Effect: ＜Fortitude＞ (When this Digimon with digivolution cards is deleted, play this card
//!         without paying the cost.)
//! Inherited: (none)
//! Security: (none)
//!
//! - properties: ＜Fortitude＞ (§16-27, V2) — the engine-fixed trigger keyword. When a Biyomon that
//!   HAS digivolution cards is deleted (any cause), the engine queues the mandatory replay into the
//!   deletion's §15-4-3 pending batch (the player orders it against the card's other
//!   pending effects; the body replays it free off the pending's trash-slot anchor). The card only
//!   declares the icon.
//! - digivolve: a dual-colour Rookie — modelled as two alternative lines (Green Lv.2 / Red Lv.2,
//!   each cost 1), so an In-Training of EITHER colour can digivolve into it.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST18-02",
    name: "ピヨモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BIRD],
    properties: &[Property::Fortitude],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // p1 (turn player) attacks p0's suspended Biyomon (3000, with an egg under it) with a 4000
    // attacker. Biyomon loses the battle and is deleted — ＜Fortitude＞ then replays it for free.
    #[test]
    fn fortitude_replays_a_deleted_digimon_with_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &EGG, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // memory on p1's side (turn player)
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-EGG", "ST18-02"], true)]; // suspended target
        g.players[1].battle = vec![inst(2, &["T-ATK"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true)); // no real choices in this line
        }
        let c = e.committed();
        // Biyomon was deleted then replayed for free: p0 again has a Biyomon, now a FRESH single-card
        // stack (its old egg digivolution card stayed in the trash).
        let bio: Vec<&Instance> = c.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(|s| s.as_str()) == Some("ST18-02"))
            .collect();
        assert_eq!(bio.len(), 1, "Fortitude should have replayed Biyomon");
        assert_eq!(
            bio[0].stack().len(),
            1,
            "the replay is a fresh Digimon (no digivolution cards)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-EGG"),
            "the former digivolution card stays in the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "ST18-02"),
            "the replayed Biyomon left the trash"
        );
    }

    // No digivolution cards (a fresh single-card Biyomon) → ＜Fortitude＞ does NOT replay it.
    #[test]
    fn fortitude_does_not_replay_without_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &EGG, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST18-02"], true)]; // no digivolution cards
        g.players[1].battle = vec![inst(2, &["T-ATK"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("ST18-02")),
            "no digivolution cards ⇒ Fortitude does not trigger ⇒ Biyomon stays deleted"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "ST18-02"));
    }
}
