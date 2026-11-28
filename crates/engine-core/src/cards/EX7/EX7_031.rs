//! EX7-031 Pteromon（プテロモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, Data,
//!   [Bird Dragon]/[LIBERATOR].
//! Digivolve: Green Lv.2: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with [Avian] or [Bird] in any
//!     of its traits, reduce the digivolution cost by 1.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1
//!     memory.
//! [Security] (none)
//! Q&A: Q3848 — the [Your Turn] reduction does NOT trigger for a digivolve in the BREEDING area (only
//!   [Breeding]-icon effects trigger there). Upheld by the §3-4-7-3 gate inside `for_each_digivolve_cost_mod` / `Reader::digivolve_price`.
//!
//! - effect[1] inherited `[All Turns][Once Per Turn]` = `When::WhenWinningBattle` (the EX7-004 idiom
//!   BUT [All Turns] — NO turn gate; a blocker winning on the opponent's turn also gains memory).
//!   Fires only for a surviving winner (engine-enforced) → `Op::GainMemory { +1 }`.
//! - the `[Your Turn]` cost reducer is the DECLARATIVE `digivolve_cost_mods` (ST10-04) rather than
//!   an imperative `When::WouldDigivolve` responder: widened that Σ from the standard §8-1
//!   line pricing to all eleven paid digivolve paths, which was the only thing the responder form
//!   still bought. Migrating gains the drag preview (the quote now shows the discounted line) and
//!   drops the hand-written gates: "this Digimon" is implicit because the Σ is scanned per
//!   digivolve SOURCE, `[Your Turn]` is `TurnScope::YourTurn`, and the §3-4-7-3 breeding exclusion
//!   plus the §1-3-9 floor live inside the shared pricing answer.

use crate::cards::prelude::*;

/// 「特徴に「鳥」を含むデジモンカード」 — a trait fragment read, so 鳥竜型 matches too.
fn avian_or_bird_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex7_031::TRAIT_CONTAINS_1.matches(&d)
}

/// inherited `[All Turns][Once Per Turn]` `When::WhenWinningBattle`: this Digimon deleted an
/// opponent's Digimon in battle → gain 1 memory. NO turn gate ([All Turns]).
fn inherited_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-031",
    name: "プテロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BIRD_DRAGON, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1 memory.",
            "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、メモリー+1。",
            "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，記憶體+1。",
            "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::Always,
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
        applies: avian_or_bird_digimon,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Bird Dragon] Lv.4 that digivolves from a green Lv.3 for 3.
    static BIRD4: CardDef = CardDef {
        number: "T-B4",
        name: "Bird4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BIRD_DRAGON],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A traitless Lv.4 with the same line — the reduction must NOT apply.
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 3);
        // The `[Your Turn]` reducer left `effects` for `digivolve_cost_mods`; what
        // remains here is the inherited box.
        assert_eq!(CARD.effects.len(), 1);
        assert_eq!(CARD.digivolve_cost_mods.len(), 1);
        assert!(
            avian_or_bird_digimon(LiveCard::loose(&BIRD4)),
            "鳥竜型 contains 「鳥」"
        );
        assert!(!avian_or_bird_digimon(LiveCard::loose(&PLAIN4)));
    }

    // [Your Turn]: a battle-area digivolve into a [Bird Dragon] card costs 3 - 1 = 2.
    #[test]
    fn battle_digivolve_into_bird_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &BIRD4, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-031"]));
        g.players[0].hand = vec!["T-B4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-B4")
        );
        assert_eq!(c.memory, 5 - 2, "cost 3 reduced by 1 → 2 paid");
    }

    // Target-gated: a traitless card pays the full cost (revert-proof for the trait filter).
    #[test]
    fn digivolve_into_plain_pays_full_cost() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-031"]));
        g.players[0].hand = vec!["T-P4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().memory,
            5 - 3,
            "no [Avian]/[Bird] → full cost 3"
        );
    }

    // Q3848 regression: a BREEDING-area Pteromon digivolving into a [Bird Dragon] card pays FULL cost.
    #[test]
    fn q3848_breeding_digivolve_gets_no_discount() {
        let reg = Registry::new(vec![&CARD, &BIRD4, &FILLER]);
        let mut g = base_game();
        g.players[0].breeding.push(inst(1, &["EX7-031"]));
        g.players[0].hand = vec!["T-B4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().memory,
            5 - 3,
            "Q3848: no -1 in the breeding area — full cost 3"
        );
    }

    // The inherited box driven through the ENGINE: a real attack, a real deletion, a real memory
    // move. Its sibling below runs the handler directly to isolate the [All Turns] property, which
    // cannot prove the box is REACHED — and once moved the cost reducer out of `effects`,
    // this card's only remaining handler had no engine-driven test at all and the coverage gate
    // said so. Buried EX7-031 (4000 host) deletes a suspended 2000 foe → +1 memory.
    #[test]
    fn inherited_gains_memory_through_a_real_battle() {
        let reg = Registry::new(vec![&CARD, &BIRD4, &FILLER]);
        let mut g = base_game();
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX7-031", "T-B4"]));
        let mut foe = inst(10, &["T-FILL"]);
        foe.suspended = true; // §11-2-7: a suspended Digimon is a legal attack target
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was deleted in battle"
        );
        assert_eq!(
            c.memory, 1,
            "deleting in battle gains the controller 1 memory"
        );
    }

    // inherited [All Turns]: the memory gain has NO turn gate — a pure-run on the opponent's turn
    // still returns +1 (revert-proof: adding a `turn != controller → Nothing` gate breaks this).
    #[test]
    fn inherited_gains_memory_on_any_turn() {
        let reg = Registry::new(vec![&CARD]);
        let no: [Answer; 0] = [];
        let mut g = base_game();
        g.turn = 1; // the OPPONENT's turn (controller is p0)
        g.players[0].battle.push(inst(1, &["EX7-031"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-031".into()),
            0,
            crate::LiveEvent::WonBattle {
                winner: 1,
                loser_top: "T-FILL".into(),
            },
            When::WhenWinningBattle,
            None,
            None,
            None,
            &no,
            0,
        );
        match inherited_gain_memory(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1
                        }
                    )),
                    "[All Turns] delete-in-battle → +1 memory even on the opponent's turn, got {ops:?}"
                )
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }
}
