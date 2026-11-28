//! BT16-043 Runnermon（ランナモン） — Digimon / Green / Lv.4 / DP 4000 / play 4 / digivolve Green 2 from Lv.3
//!   / Champion / Virus / [Beast].
//! Effect: [Special Digivolution Condition] [Digivolve] [Pulsemon]: Cost 2
//!         [On Play] [When Digivolving] If you have 3 or more security cards, suspend 1 of your
//!           opponent's Digimon. If you have 3 or fewer, gain 1 memory.
//! Inherited: [All Turns] While this Digimon has [Pulsemon] in its text, it gets +1000 DP.
//! Security: (none)
//! Q&A: Q2635 — with EXACTLY 3 security, BOTH branches fire.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_043::SUSPEND_OPP;

fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let sec = ctx.game.security_len(ctx.controller);
    let mut ops = Vec::new();
    // 3+ security → suspend 1 opponent Digimon.
    if sec >= 3
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_OPP)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    // 3 or fewer security → gain 1 memory.
    if ops.is_empty() {
        return after_security_step(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        after_security_step(ctx)
    }))
}

fn after_security_step(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.security_len(ctx.controller) <= 3 {
        ops.push(Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        });
    }
    Ok(ops_or_nothing(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-043",
    name: "ランナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Pulsemon]: Cost 2 — bare [Pulsemon] exact name.
        DigivolveReq {
            cost: 2,
            name_exact: Some("パルスモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] If you have 3 or more security cards, suspend 1 of your opponent's Digimon. If you have 3 or fewer, gain 1 memory.",
            "【登場時】【進化時】自分のセキュリティが3枚以上なら、相手のデジモン1体をレストさせる。自分のセキュリティが3枚以下なら、メモリー+1。",
            "【登場時】【進化時】若我方安全區卡片有3張以上，使對方1隻數碼寶貝休息。若我方安全區卡片在3張以下，記憶體+1。",
            "【登场时】【进化时】若我方持有3张或更多的安防卡牌，则将对方的1只数码宝贝转换为休息状态。若我方持有的安防卡牌不多于3张，则内存值+1。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                inherited_pulsemon_condition(
                    ctx,
                    &crate::card_query::catalog::bt16_043::TEXT_PULSEMON,
                )
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC_LV3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    /// A top that HAS [Pulsemon] in its text — §4-23-2: a Digimon's text is its top card's, so
    /// this is what makes the buried inherited box's own condition true.
    static PULSE_TOP: CardDef = CardDef {
        number: "BT16-047", // Achillesmon — on the [Pulsemon] text list, not named for it
        name: "アキレウスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving] at EXACTLY 3 security → BOTH: suspend opp AND gain 1 memory.
    #[test]
    fn exactly_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &SRC_LV3, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        // Start high enough that paying the digivolve cost (2) keeps memory ≥ 0 — otherwise §6-1-4
        // flips the turn and the opponent's just-suspended Digimon unsuspends at their turn start.
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SRC3"], false));
        g.players[0].hand = vec!["BT16-043".into()];
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        g.players[0].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mem_before = e.committed().memory;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![9]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .expect("opp")
                .suspended,
            "opp suspended (3+ branch)"
        );
        // Digivolve cost 2 was paid (−2 to p0), then +1 memory gained (≤3 branch). Net −1 on p0's side.
        assert_eq!(
            c.memory,
            mem_before - 2 + 1,
            "paid digivolve cost 2, then +1 memory"
        );
    }

    // 4 security → only suspend (no memory gain).
    #[test]
    fn four_security_only_suspend_branch() {
        let reg = Registry::new(vec![&CARD, &SRC_LV3, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        // High enough that paying the digivolve cost (2) keeps memory ≥ 0 (no §6-1-4 turn flip,
        // which would unsuspend the opponent's just-suspended Digimon).
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SRC3"], false));
        g.players[0].hand = vec!["BT16-043".into()];
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        g.players[0].security = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mem_before = e.committed().memory;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![9]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .expect("opp")
                .suspended
        );
        assert_eq!(
            c.memory,
            mem_before - 2,
            "only the digivolve cost 2, no memory gain"
        );
    }

    // inherited [All Turns]: a buried Runnermon grants +1000 DP (it has [Pulsemon] in its text by number).
    #[test]
    fn inherited_plus_1000_to_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT16-043", "BT16-047"], false));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "6000 carrier + 1000 inherited"
        );
    }

    /// §4-23-2: with the [Pulsemon] text on the BURIED card only, it is that card's text and not
    /// the Digimon's — the inherited box's own condition is not met, so no DP is granted.
    #[test]
    fn a_buried_pulsemon_text_card_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT16-043", "T-CAR"], false));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "the buried card's text is not the carrier's"
        );
    }

    // box0 [On Play] at exactly 3 security → BOTH: suspend opp AND gain 1 memory.
    #[test]
    fn on_play_exactly_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-043".into()];
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        g.players[0].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![9]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .expect("opp")
                .suspended,
            "opp suspended (3+ branch)"
        );
        assert_eq!(c.memory, 1, "play cost 4 paid (4 → 0), then +1 memory");
    }
}
