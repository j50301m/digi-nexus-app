//! ST20-07 Tentomon（テントモン） — Green Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Insectoid/ADVENTURE],
//! Vaccine.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[ADVENTURE] trait: Cost 0
//!         [Opponent's Turn] Your opponent can't reduce digivolution costs.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: TWO lines — (a) the [Special Digivolution Condition] trait line from the effect
//!   text: `color: None`, Lv.2, `traits: ["アドベンチャー"]`, cost 0; and (b) the printed same-colour
//!   cost-area line: Green Lv.2, cost 0. An earlier pass dropped (b), believing the
//!   crawler had garbled its cost to 0; nothing was garbled — a promo printing was
//!   overwriting this card's base row.
//! - effect `[Opponent's Turn]` = the M5 declarative [`RuleLock::OpponentDigivolveCostReduction`]
//!   (`rules` family): while Tentomon is
//!   an active battle-area top card and its controller's `[Opponent's Turn]` window is live
//!   (exactly when the opponent is the turn player — i.e. when they digivolve), the OPPONENT's
//!   digivolve-cost REDUCTIONS are suppressed (`DigivolveCostMod` Σ + the ＜Delay＞ one-shot).
//!   Cost waivers and cheaper alternative requirement lines are NOT reductions (§1-3-9 boundary)
//!   and survive. Fully declarative — no `effects` entry, no decisions.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST20-07",
    name: "テントモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Green],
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
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::ADVENTURE],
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

    // A red Lv.3 base that discounts every digivolution out of it by 2 on its own turn —
    // the reduction Tentomon's lock must suppress when it sits on the OPPONENT's side.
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
    // A Lv.4 with one printed cost-3 line — the digivolution whose reduction is at stake.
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
    // A Lv.2 with the [ADVENTURE] trait — satisfies Tentomon's only digivolve line. It carries
    // DP because a DP-less Digimon in the battle area is a §17-1-3-2-1 trash target the state
    // check would sweep before the digivolve (the real source, the ST20-01 egg, lives in the
    // breeding area — what's under test here is only the trait-line predicate).
    static EGG_ADV: CardDef = CardDef {
        number: "T-EGGADV",
        name: "AdvEggmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A green Lv.2 WITHOUT the trait — a legal source via the Green Lv.2 same-colour line.
    static EGG_PLAIN: CardDef = CardDef {
        number: "T-EGGPL",
        name: "Plaineggmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DISC3, &UP4, &EGG_ADV, &EGG_PLAIN, &FILLER])
    }

    // [Opponent's Turn]: with Tentomon on p0's field on P1'S turn, p1's own digivolve-cost
    // discount is suppressed — the full printed cost 3 is paid (p0-signed memory: -10 → -7).
    #[test]
    fn lock_suppresses_opponents_reduction_on_their_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -10; // p0-signed: 10 on p1's side (p1 is the turn player)
        g.players[0].battle.push(stack_of(1, &["ST20-07"])); // Tentomon: lock live on p1's turn
        g.players[1].battle.push(stack_of(10, &["T-DISC3"])); // p1's discount source
        g.players[1].hand = vec!["T-UP4".into()];
        g.players[1].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 10,
            }),
            StepResult::Idle
        );
        // Full printed 3 paid (the −2 discount was locked); discounted would read −9.
        assert_eq!(e.committed().memory, -7);
    }

    // Control: the identical setup WITHOUT Tentomon pays the discounted cost 1 (−10 → −9),
    // proving the lock (not something else) caused the full price above.
    #[test]
    fn without_tentomon_the_same_reduction_applies() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -10;
        g.players[1].battle.push(stack_of(10, &["T-DISC3"]));
        g.players[1].hand = vec!["T-UP4".into()];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 10,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, -9); // 3 − 2 = 1 paid
    }

    // The lock is one-sided AND turn-gated: on its CONTROLLER's own turn it is dormant, so
    // p0's own digivolve-cost reductions go through untouched.
    #[test]
    fn own_reductions_unaffected_on_own_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST20-07"])); // Tentomon (lock dormant: [Opponent's Turn])
        g.players[0].battle.push(stack_of(2, &["T-DISC3"])); // p0's OWN discount source
        g.players[0].hand = vec!["T-UP4".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 9); // discounted 3 − 2 = 1 paid (10 → 9)
    }

    // Two lines now: (a) the [Special Digivolution Condition] trait line (any colour w/[ADVENTURE]),
    // and (b) the same-colour cost-area line (Green Lv.2). A trait-less GREEN Lv.2 is now a
    // legal source via (b); only a trait-less OFF-colour (red) Lv.2 matches neither. Both lines cost 0.
    #[test]
    fn digivolves_from_adventure_or_same_colour_lv2_for_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-EGGADV"])); // green [ADVENTURE] → trait line
        g.players[0].battle.push(stack_of(2, &["T-EGGPL"])); // green, no trait → Green line
        g.players[0].battle.push(stack_of(3, &["T-FILL"])); // red, no trait → neither line
        g.players[0].hand = vec!["ST20-07".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let dv = |target: crate::Iid| Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target,
        };
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(legal.contains(&dv(1)), "[ADVENTURE] Lv.2 → the trait line");
        assert!(
            legal.contains(&dv(2)),
            "trait-less green Lv.2 → the restored Green Lv.2 line"
        );
        assert!(
            !legal.contains(&dv(3)),
            "trait-less off-colour (red) Lv.2 matches neither line"
        );
        // Digivolve the trait-less green Lv.2 via the same-colour line — cost 0.
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(dv(2)), StepResult::Idle);
        let c = e.committed();
        let inst = c.players[0].battle.iter().find(|i| i.iid == 2);
        assert_eq!(
            inst.and_then(|i| i.stack_top()).map(String::as_str),
            Some("ST20-07"),
            "the green Lv.2 digivolved into Tentomon via the same-colour line"
        );
        assert_eq!(c.memory, 10, "the Green Lv.2 line costs 0");
    }
}
