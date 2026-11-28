//! BT21-065 Ghostmon（ゴースモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, Data, [Ghost]/[LIBERATOR].
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [Your Turn] When this Digimon would digivolve into a card with the [Ghost] trait, reduce
//!           the digivolution cost by 1.
//! Inherited: [On Deletion] Gain 1 memory.
//! Security: (none)
//!
//! - effect: the declarative `digivolve_cost_mods` template (BT9-052 idiom) — a flat −1 to the
//!   digivolution cost when digivolving INTO a [Ghost]-trait Digimon, on the controller's own turn.
//!   Q4573 (a Ghostmon in the BREEDING area does NOT apply this reduction) is honoured by the
//!   Zone gate, NOT by `active_at: Top` — the top of a breeding stack is `Top` too, so
//!   the old claim here was false and the reduction did apply. No "by X" cost ⇒ declarative
//!   (applied inside `Sim::digivolve_costs`, the single cost source).
//! - inherited `[On Deletion]` gain 1 memory (`When::OnDeletion` / `ActiveAt::Inherited`).

use crate::cards::prelude::*;

/// "into a card with the [Ghost] trait" — the cost-cut predicate over the digivolve-INTO card.
fn into_ghost(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt21_065::TRAIT_EXACT_1.matches(&d)
}

fn on_deletion_gain(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-065",
    name: "ゴースモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_ghost,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Gain 1 memory.",
            "【消滅時】メモリー+1。",
            "【消滅時】記憶體+1。",
            "【消灭时】内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_gain(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A [Ghost] Lv.4 in hand to exercise the cost cut (printed digivolve cost 3).
    static GHOST4: CardDef = CardDef {
        number: "T-GH4",
        name: "Ghost4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::GHOST],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // [Your Turn]: digivolving Ghostmon into a [Ghost] Lv.4 costs 1 less (3 → 2).
    #[test]
    fn digivolve_into_ghost_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &GHOST4, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-065"]));
        g.players[0].hand = vec!["T-GH4".into()];
        g.players[0].deck = vec!["T-PL4".into()];
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let after = e.committed().memory;
        assert_eq!(
            before - after,
            2,
            "printed 3 reduced to 2 by the [Your Turn] cut"
        );
    }

    // Digivolving into a NON-[Ghost] Digimon is not reduced (full cost 3).
    #[test]
    fn digivolve_into_non_ghost_full_cost() {
        let reg = Registry::new(vec![&CARD, &GHOST4, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-065"]));
        g.players[0].hand = vec!["T-PL4".into()];
        g.players[0].deck = vec!["T-GH4".into()];
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let after = e.committed().memory;
        assert_eq!(before - after, 3, "non-[Ghost] target → no reduction");
    }

    // A Digimon big enough to delete the attacker in battle.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // Inherited [On Deletion]: the carrier dies in battle → its controller gains 1 memory.
    #[test]
    fn inherited_on_deletion_gains_one_memory() {
        let reg = Registry::new(vec![&CARD, &GHOST4, &PLAIN4, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        // Ghostmon is a digivolution card of the attacker — that is where the box lives.
        g.players[0].battle.push(inst(1, &["BT21-065", "T-GH4"]));
        let mut defender = inst(2, &["T-BIG"]);
        defender.suspended = true; // §11-2: only a suspended Digimon may be attacked
        g.players[1].battle.push(defender);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 5000 attacker lost to the 9000 defender"
        );
        assert_eq!(
            c.memory, 4,
            "the inherited [On Deletion] gained p0 1 memory"
        );
    }
}
