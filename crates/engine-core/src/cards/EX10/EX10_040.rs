//! EX10-040 DemiDevimon（ピコデビモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Evil].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has 10 or fewer cards in their trash, trash the top
//!     2 cards of both players' decks. Then, if they have 10 or more cards in their trash, gain 1
//!     memory.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Trash the top card of both players' decks.
//! [Security] (none)
//! Q&A:
//!   Q5120 — opponent has 8 in trash: the ≤10 gate passes, so both decks are milled 2; the "Then"
//!     clause is then processed (after milling opp deck 2, their trash is 10 → the ≥10 gate passes →
//!     +1 memory). The two gates are evaluated at their OWN time (the milling happens BETWEEN them).
//!   Q5121 — opponent has 11 in trash: the ≤10 gate FAILS (no mill), but the "Then" clause is still
//!     processed (11 ≥ 10 → +1 memory). The "Then" is NOT conditional on the first clause having run.
//!
//! - digivolve: only the printed Purple Lv.2 cost-0 line (mono-purple).
//! - effect[0] `[Start of Your Main Phase]` (`When::StartOf(Phase::Main)`, `ActiveAt::Top`), no pick
//!   (mandatory, no player choice — pure `run`):
//!   1. if opp trash ≤10 → `Op::TrashTopDeck{player:me, n:2}` + `Op::TrashTopDeck{player:opp, n:2}`.
//!   2. THEN gate on opp trash ≥10 (read AFTER the mill lands — Q5120: opp 8 → mills opp to 10 →
//!      passes). Since `run` is pure (state not yet mutated), the post-mill opp count is predicted:
//!      opp_trash + (milled ? min(2, opp_deck) : 0). +1 `Op::GainMemory` if that predicted count ≥10.
//! - inherited `[When Attacking][OPT]` (`When::WhenAttacking`, `ActiveAt::Inherited`): trash the top
//!   card of both decks (`Op::TrashTopDeck{n:1}` ×2). `[Once Per Turn]` engine-keyed.

use crate::cards::prelude::*;

/// `[Start of Your Main Phase]`: mill both decks 2 if opp trash ≤10, then +1 memory if opp trash ≥10
/// (the ≥10 read reflects the mill that just landed — Q5120/Q5121). Mandatory, no player choice.
fn start_main(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    // The ≥10 gate reads only the OPPONENT's trash/deck (own deck count is irrelevant to it).
    let opp_trash = ctx.game.trash_len(opp);
    let mut ops = Vec::new();
    // Clause 1: mill both decks 2 if opp trash ≤10.
    let milled = opp_trash <= 10;
    if milled {
        ops.push(Op::TrashTopDeck { player: me, n: 2 });
        ops.push(Op::TrashTopDeck { player: opp, n: 2 });
    }
    if ops.is_empty() {
        return then_gain_if_opp_trash_ten(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_gain_if_opp_trash_ten(ctx)
    }))
}

fn then_gain_if_opp_trash_ten(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.trash_len(1 - ctx.controller) >= 10 {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

/// inherited `[When Attacking][OPT]`: trash the top card of both players' decks.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    Ok(Outcome::Sequence(vec![
        Op::TrashTopDeck { player: me, n: 1 },
        Op::TrashTopDeck { player: opp, n: 1 },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-040",
    name: "ピコデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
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
    traits: &[crate::TypeTrait::EVIL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Trash the top card of both players' decks.",
                "【アタック時】[ターンに1回]お互いのデッキの上から1枚破棄する。",
                "【攻擊時】［每回合1次］從雙方卡組最上面廢除1張卡片。",
                "【攻击时】[每回合1次]丢弃双方卡组最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has 10 or fewer cards in their trash, trash the top 2 cards of both players' decks. Then, if they have 10 or more cards in their trash, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のトラッシュが10枚以下なら、お互いのデッキの上から2枚破棄する。その後、相手のトラッシュが10枚以上なら、メモリー+1。",
                "【我方主要階段開始時】若對方廢卡區的卡片10張以下，從雙方卡組最上面廢除2張卡片。之後，若對方廢卡區的卡片10張以上，記憶體+1。",
                "【我方的主要阶段开始时】若对方废弃区中的卡牌不多于10张，则丢弃双方卡组最上方的2张卡牌。此后，若对方的废弃区中有10张或更多卡牌，则内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.digivolve.len(), 1);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"小悪魔型")
        );
        assert_eq!(CARD.effects.len(), 2);
        assert_eq!(CARD.effects[1].when, When::WhenAttacking);
        assert!(
            (CARD.effects[1].uses_per_turn == 1),
            "[When Attacking][OPT]"
        );
    }

    // box #0 [Start of Your Main Phase] (real drive, Q5120): opp has 8 in trash → mill BOTH decks 2,
    // then (opp trash → 10) +1 memory.
    #[test]
    fn start_main_real_opp_eight_trash_mills_both_and_gains_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.players[0].battle.push(inst(1, &["EX10-040"]));
        g.players[0].deck = vec!["D".into(); 5];
        g.players[1].deck = vec!["D".into(); 5];
        g.players[1].trash = vec!["J".into(); 8];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 3, "own deck milled 2");
        assert_eq!(c.players[1].deck.len(), 3, "opp deck milled 2");
        assert_eq!(c.players[1].trash.len(), 10, "opp trash reaches 10");
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            1,
            "opp trash reached 10 after the mill → +1 memory (Q5120)"
        );
    }

    // Q5120: opp has 8 in trash → mill BOTH decks 2, then (opp trash → 10) +1 memory.
    #[test]
    fn opp_eight_trash_mills_both_and_gains_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.phase = Phase::Breeding;
        g.players[0].battle.push(inst(1, &["EX10-040"]));
        g.players[0].deck = vec!["D".into(); 5];
        g.players[1].deck = vec!["D".into(); 5];
        g.players[1].trash = vec!["J".into(); 8];
        let memory = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 3, "mills own deck 2");
        assert_eq!(c.players[1].deck.len(), 3, "mills opponent deck 2");
        assert_eq!(c.players[1].trash.len(), 10, "post-mill trash reaches 10");
        assert_eq!(
            crate::memory_from(c, 0) - memory,
            1,
            "Q5120 gains after the post-mill threshold"
        );
    }

    // Q5121: opp has 11 in trash → the ≤10 gate FAILS (no mill), but +1 memory still (11 ≥ 10).
    #[test]
    fn opp_eleven_trash_no_mill_but_gains_memory() {
        let reg = Registry::new(vec![&CARD]);
        let ctx_answers: [Answer; 0] = [];
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-040"]));
        g.players[0].deck = vec!["D".into(); 5];
        g.players[1].deck = vec!["D".into(); 5];
        g.players[1].trash = vec!["J".into(); 11];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-040".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &ctx_answers,
            0,
        );
        match start_main(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::TrashTopDeck { .. })),
                    "no mill (opp trash 11 > 10)"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1
                        }
                    )),
                    "opp trash 11 ≥ 10 → +1 memory (Q5121)"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Opp has 5 in trash → mill both, but after milling opp is only 7 (< 10) → NO memory.
    #[test]
    fn opp_five_trash_mills_but_no_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.phase = Phase::Breeding;
        g.players[0].battle.push(inst(1, &["EX10-040"]));
        g.players[0].deck = vec!["D".into(); 5];
        g.players[1].deck = vec!["D".into(); 5];
        g.players[1].trash = vec!["J".into(); 5];
        let memory = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 3, "mills own deck 2");
        assert_eq!(c.players[1].deck.len(), 3, "mills opponent deck 2");
        assert_eq!(
            c.players[1].trash.len(),
            7,
            "post-mill trash remains below 10"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            memory,
            "below-threshold continuation grants no memory"
        );
    }

    // Inherited [When Attacking]: mill the top card of both decks. Driven through the engine so the
    // real §11-2 attacking event fires the inherited box.
    #[test]
    fn inherited_when_attacking_mills_both_top_one() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = base();
        g.memory = 3;
        // Attacker with DemiDevimon buried (inherited box live). Suspend/DP set so it can attack.
        g.players[0].battle.push(inst(1, &["EX10-040", "T-ATK"]));
        g.players[0].deck = vec!["D".into(); 3];
        g.players[1].deck = vec!["D".into(); 3];
        g.players[1].security = vec!["D".into()]; // so the attack doesn't end the game mid-resume
        let own_before = g.players[0].deck.len();
        let opp_before = g.players[1].deck.len();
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
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), own_before - 1, "milled own deck 1");
        assert_eq!(c.players[1].deck.len(), opp_before - 1, "milled opp deck 1");
    }
}
