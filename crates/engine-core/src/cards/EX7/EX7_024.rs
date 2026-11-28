//! EX7-024 Shoemon（シューモン） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, Virus, [Puppet][LIBERATOR].
//! Digivolve: Yellow Lv.2: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [Puppet] trait,
//!     reduce the digivolution cost by 1.
//! [Inherited] [Your Turn] All of your opponent's Security Digimon get -3000 DP.
//! [Security] (none)
//! Q&A:
//!   Q3845 — the [Your Turn] cost reduction does NOT trigger in the breeding area: only [Breeding]-icon
//!     effects activate there. Enforced by the zone gate. `ActiveAt::Top` does NOT enforce
//!     it, as this note used to claim: `for_each_stack_mod` labels the top of a breeding stack `Top`.
//!
//! - digivolve_cost_mods[0] `[Your Turn]`: the ST10-04 Gatomon idiom — while Shoemon is a battle-area
//!   top card on YOUR turn, digivolving INTO a hand card whose [`CardDef`] carries the [Puppet] trait
//!   costs 1 less (`delta: 1`, the reduction Σ floored at 0 by `Sim::digivolve_costs`). `applies` reads
//!   the TARGET card's [`CardDef`].
//! - inherited W4: a `SecuritySide::Opponents` `SecurityMod` (the ST19-08/EX7-003 idiom, §13-1-7 /
//!   §15-1-8) — on YOUR turn each of the opponent's Security Digimon gets -3000 DP. A face-down
//!   Security card has no instance, so a `SecurityMod` (not a `Persistent`) is the continuous
//!   Security-Digimon DP modifier. `TurnScope::YourTurn`, `ActiveAt::Inherited`.

use crate::cards::prelude::*;

/// `DigivolveCostMod::applies`: the TARGET hand card is a Digimon with the [Puppet] trait.
fn into_puppet(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex7_024::TRAIT_EXACT_1.matches(&def)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-024",
    name: "シューモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    // [Your Turn] digivolve INTO a [Puppet] Digimon card costs 1 less (battle-area only, Q3845).
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_puppet,
    }],
    // [Inherited] [Your Turn] the opponent's Security Digimon get -3000 DP.
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -3000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Puppet] Lv.4 with a printed cost-3 digivolve line — the target whose cost is reduced.
    static PUPPET4: CardDef = CardDef {
        number: "T-PUP4",
        name: "Puppet4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A non-[Puppet] Lv.4 with the same cost-3 line — the reduction must NOT apply.
    static PLAIN4: CardDef = CardDef {
        number: "T-PLN4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A 5000-DP Security Digimon — without the W4 debuff it beats a 4000 attacker.
    static SEC5000: CardDef = CardDef {
        number: "T-S5",
        name: "Sec5000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A 4000-DP host that sits ON TOP of Shoemon (so Shoemon's INHERITED W4 debuff is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn applies_predicate_only_matches_puppet_digimon() {
        assert!(
            into_puppet(LiveCard::loose(&PUPPET4)),
            "a [Puppet] Digimon is a valid reduction target"
        );
        assert!(
            !into_puppet(LiveCard::loose(&PLAIN4)),
            "a non-[Puppet] Digimon is NOT reduced"
        );
    }

    // [Your Turn] cost reducer: digivolving Shoemon INTO the [Puppet] Lv.4 costs 3-1 = 2 (memory
    // 10 → 8). Reverting `into_puppet` (or `delta`) makes it cost the full 3 (10 → 7).
    #[test]
    fn reduces_digivolve_cost_into_puppet() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0; // the controller's own turn → [Your Turn] window live
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // headroom so the cheap digivolve doesn't end the turn (assert the delta)
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX7-024"])];
        g.players[0].hand = vec!["T-PUP4".into()];
        g.players[0].deck = vec!["T-PLN4".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            8,
            "cost 3 - 1 ([Puppet] reduction) = 2 paid (10 → 8)"
        );
    }

    // Negative: digivolving INTO a non-[Puppet] Lv.4 gets no discount — full cost 3 (10 → 7).
    #[test]
    fn no_reduction_into_non_puppet() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX7-024"])];
        g.players[0].hand = vec!["T-PLN4".into()];
        g.players[0].deck = vec!["T-PUP4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            7,
            "no reduction into a non-[Puppet] Digimon (10 → 7)"
        );
    }

    // W4 inherited: on YOUR turn, the opponent's Security Digimon get -3000. The 4000-DP host (Shoemon
    // buried) attacks the player; p1's 5000 Security Digimon drops to 2000, so the attacker WINS the
    // §13-1-8-3 security battle and survives. Reverting the -3000 (or the Opponents side) flips it.
    #[test]
    fn inherited_debuffs_opponent_security_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX7-024", "T-HOST"])];
        g.players[1].security = vec!["T-S5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 4000 attacker survives — W4 debuffed the 5000 Security Digimon to 2000"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the security card was checked/trashed"
        );
    }
}
