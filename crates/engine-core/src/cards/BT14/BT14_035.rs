//! BT14-035 Unimon（ユニモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 4 / digivolve Yellow 2 from Lv.3
//!   / Champion / Vaccine
//! Traits: Mythical Beast
//! [Effect]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing the top card of your
//!     security stack, prevent that deletion.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! ＜Barrier＞ (§16-25) is a printed engine-enforced keyword (`Property::Barrier`); the would-be-deleted
//! prevention lives in `Sim::keyword_prevent_leave`, this card only declares the icon.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-035",
    name: "ユニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MYTHICAL_BEAST],
    properties: &[Property::Barrier],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_barrier() {
        assert!(CARD.properties.contains(&Property::Barrier));
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // ＜Barrier＞: attacked by a bigger Digimon, Unimon trashes the top of its own security to survive.
    #[test]
    fn barrier_prevents_battle_deletion_by_trashing_security_top() {
        let reg = Registry::new(vec![&CARD, &BIG, &SEC]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        // p1 is the turn player → memory must be on p1's side (negative) or the §16-16 turn-end gate
        // makes the attack illegal.
        g.memory = -3;
        g.next_iid = 30;
        let mut atk = inst(1, &["T-BIG"]);
        atk.suspended = false;
        g.players[1].battle.push(atk);
        let mut def = inst(2, &["BT14-035"]);
        def.suspended = true; // attackable
        g.players[0].battle.push(def);
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the ＜Barrier＞ cost
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "Unimon survived via ＜Barrier＞"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "the top security card was trashed as the ＜Barrier＞ cost"
        );
    }
}
