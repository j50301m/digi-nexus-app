//! EX1-016 Ikkakumon（イッカクモン） — Digimon / Blue / Lv.4 / DP 6000 / play cost 6 / Champion / Vaccine /
//!   [Sea Beast].
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [Your Turn] This Digimon can also attack your opponent's unsuspended Digimon with no
//!         digivolution cards.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "EX1-016",
    name: "イッカクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SEA_BEAST],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::AttackUnsuspended(
                AttackUnsuspendedScope::NoDigivolutionCards,
            )],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An UNSUSPENDED opponent Digimon with NO digivolution cards (a single-card stack) + low DP.
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_entered_turn(1)
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &FOE, &UNDER])
    }

    // [Your Turn]: Ikkakumon may attack an UNSUSPENDED opponent Digimon with no digivolution cards.
    #[test]
    fn attacks_unsuspended_no_digivolution_target() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-016"])); // 6000
        g.players[1].battle.push(inst(10, &["T-FOE"])); // UNSUSPENDED 4000, no digivolution cards
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut r = r;
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000 foe was deleted in battle"
        );
    }

    // Negative: an unsuspended opponent Digimon WITH digivolution cards is NOT a legal target (the
    // scope is NoDigivolutionCards only).
    #[test]
    fn cannot_attack_unsuspended_with_digivolution_cards() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-016"]));
        g.players[1].battle.push(inst(10, &["T-UND", "T-FOE"])); // unsuspended, HAS a digivolution card
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle,
            "an unsuspended target with digivolution cards is illegal"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "it survives — no attack"
        );
    }
}
