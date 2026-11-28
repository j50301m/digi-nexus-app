//! BT21-031 Sangomon（サンゴモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Mollusk]·[LIBERATOR] (+ (Rule) Trait [Aquatic]).
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [Your Turn] When this Digimon would digivolve into a Digimon card with the [Mollusk] or
//!           [Aquatic] trait, reduce the digivolution cost by 1.
//!         (Rule) Trait: Has [Aquatic] Type.
//! Inherited: [End of Attack] [Once Per Turn] Gain 1 memory.
//! Security: (none)
//! Q&A: Q4543 — the [Your Turn] effect does NOT trigger from the breeding area (it fires only from the
//!   battle area). The engine upholds this with the §3-4-7-3 gate inside `for_each_digivolve_cost_mod` / `Reader::digivolve_price` —
//!   an explicit exclusion, not a side effect of which zone a responder sweep happened to scan.
//!
//! - `(Rule) Trait: Has [Aquatic]` → `rule_traits: &["水棲型"]` (ST18-06 idiom; folded into
//!   `base_traits`), on top of the printed [Mollusk]/[LIBERATOR] types.
//! - inherited `[End of Attack][OPT]` Gain 1 memory: `When::EndOfAttack`, `ActiveAt::Inherited`, OPT.
//! - the `[Your Turn]` cost reducer is the DECLARATIVE `digivolve_cost_mods` (ST10-04) rather than
//!   an imperative `When::WouldDigivolve` responder: widened that Σ from the standard §8-1
//!   line pricing to all eleven paid digivolve paths, which was the only thing the responder form
//!   still bought. Migrating gains the drag preview (the quote now shows the discounted line) and
//!   drops the hand-written gates: "this Digimon" is implicit because the Σ is scanned per
//!   digivolve SOURCE, `[Your Turn]` is `TurnScope::YourTurn`, and the §3-4-7-3 breeding exclusion
//!   plus the §1-3-9 floor live inside the shared pricing answer.

use crate::cards::prelude::*;

/// "a Digimon card with the [Mollusk] or [Aquatic] trait" — the digivolve-INTO target predicate.
fn into_mollusk_or_aquatic(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_031::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_031::TRAIT_EXACT_2.matches(&d))
}

fn inherited_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-031",
    name: "サンゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::LIBERATOR],
    rule_traits: &["水棲型"],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Attack] [Once Per Turn]",
            "【アタック終了時】[ターンに1回]",
            "【攻擊結束時】［每回合1次］",
            "【攻击结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Attack] [Once Per Turn] Gain 1 memory.",
            "【アタック終了時】[ターンに1回]メモリー+1。",
            "【攻擊結束時】［每回合1次］記憶體+1。",
            "【攻击结束时】[每回合1次]内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfAttack,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_gain_memory(ctx),
        },
    )],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_mollusk_or_aquatic,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MOLLUSK4: CardDef = CardDef {
        number: "T-MOL4",
        name: "Molluskmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::MOLLUSK],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-PLN4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY // no [Mollusk]/[Aquatic] → window must NOT fire
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Weak Security Digimon (DP 1000) so the DP-4000 attacker WINS the §13-1-8-3 security battle
    // and stays on the field — [End of Attack] only fires while the attacker is still in play.
    static WEAKSEC: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn rule_trait_aquatic_present() {
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "水棲型"),
            "(Rule) Trait [Aquatic]"
        );
        assert!(crate::test_base_traits(&CARD).any(|t| t == "軟体型"));
    }

    // [Your Turn] window: digivolving Sangomon INTO a [Mollusk] card reduces the cost by 1 (3 − 1 = 2),
    // with NO decision (the reduction is unconditional).
    #[test]
    fn window_reduces_mollusk_digivolve_by_one() {
        let reg = Registry::new(vec![&CARD, &MOLLUSK4, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-031"]));
        g.players[0].hand = vec!["T-MOL4".into()];
        g.players[0].deck = vec!["T-CAR".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no decision — the reduction is unconditional"
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "digivolve cost 3 reduced by 1 = 2");
        assert_eq!(c.players[0].battle[0].stack(), vec!["BT21-031", "T-MOL4"]);
    }

    // "When THIS Digimon would digivolve": a bystander BT21-031 must NOT hand its −1 to a
    // DIFFERENT Digimon digivolving into a [Mollusk] card (cross-instance responder pool;
    // the self-iid gate rejects it — pass-2 sweep, revert-proven).
    #[test]
    fn bystander_gives_no_discount_to_another_digimon() {
        static B3: CardDef = CardDef {
            number: "T-B3",
            name: "Blue3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MOLLUSK4, &B3, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"])); // the digivolving Digimon
        g.players[0].battle.push(inst(2, &["BT21-031"])); // bystander BT21-031
        g.players[0].hand = vec!["T-MOL4".into()];
        g.players[0].deck = vec!["T-MOL4".into(); 3];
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
            10 - 3,
            "full cost 3 paid — no bystander discount"
        );
    }

    // Digivolving INTO a non-[Mollusk]/[Aquatic] card does NOT open the window (full cost paid).
    #[test]
    fn window_does_not_fire_for_plain_target() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-031"]));
        g.players[0].hand = vec!["T-PLN4".into()];
        g.players[0].deck = vec!["T-CAR".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 10 - 3, "plain target → full cost 3");
    }

    // Inherited [End of Attack][OPT]: gain 1 memory when the carrier finishes attacking.
    #[test]
    fn inherited_end_of_attack_gains_memory() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &WEAKSEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        // Sangomon buried under a Lv.4 attacker (inherited box live).
        g.players[0].battle.push(inst(1, &["BT21-031", "T-CAR"]));
        g.players[1].security = vec!["T-WEAK".into()]; // attacker (DP 4000) beats it → survives
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().memory > before,
            "gained memory at end of attack"
        );
    }
}
