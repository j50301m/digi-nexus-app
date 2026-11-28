//! BT5-021 Syakomon（シャコモン） — Blue Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Crustacean], Virus.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [Opponent's Turn] Your opponent can't reduce digivolution costs.
//! Inherited: (none)
//! Security: (none)
//!
//! M5: the declarative [`RuleLock::OpponentDigivolveCostReduction`] (`rules` family),
//! `[Opponent's Turn]` / `ActiveAt::Top`. While Syakomon is an active battle-area top on the
//! opponent's turn, the opponent's digivolve-cost REDUCTIONS (`DigivolveCostMod` Σ + the one-shot
//! ＜Delay＞ discount) are suppressed. Q1303 — also blocks [Activate Main]-effect reductions.
//! Q1304 — does NOT block a "digivolve for X ignoring requirements" alternative line (not a
//! reduction). Fully declarative — no `effects` entry. (Same lock as BT5-008 Gaossmon box2.)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-021",
    name: "シャコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::CRUSTACEAN],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::OpponentTurn,
        lock: RuleLock::OpponentDigivolveCostReduction,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DISC3: CardDef = CardDef {
        number: "T-DISC3",
        name: "Discount3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve_cost_mods: &[DigivolveCostMod {
            subject: DigivolveCostSubject::Digimon,
            origin: None,
            active_at: ActiveAt::Top,
            turn: TurnScope::YourTurn,
            delta: 2,
            applies: |_| true,
        }],
        ..CardDef::EMPTY
    };
    static UP4: CardDef = CardDef {
        number: "T-UP4",
        name: "Up4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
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
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn lock_suppresses_opponents_reduction_on_their_turn() {
        let reg = Registry::new(vec![&CARD, &DISC3, &UP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -10; // p0-signed: 10 on p1's side
        g.players[0].battle.push(inst(1, &["BT5-021"])); // Syakomon: lock live on p1's turn
        g.players[1].battle.push(inst(10, &["T-DISC3"]));
        g.players[1].hand = vec!["T-UP4".into()];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 10
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            -7,
            "full cost 3 paid (the -2 discount was locked)"
        );
    }

    #[test]
    fn without_syakomon_the_reduction_applies() {
        let reg = Registry::new(vec![&CARD, &DISC3, &UP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -10;
        g.players[1].battle.push(inst(10, &["T-DISC3"]));
        g.players[1].hand = vec!["T-UP4".into()];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 10
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, -9, "3 − 2 = 1 paid (control)");
    }
}
