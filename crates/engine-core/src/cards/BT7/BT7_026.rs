//! BT7-026 WereGarurumon（ワーガルルモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Beastkin], Vaccine.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [On Play] If you have a Tamer in play, gain 2 memory. If you don't have a Tamer in play,
//!         you may play 1 blue Tamer card from your hand without paying its memory cost.
//! Inherited: [Your Turn][Once Per Turn] When this Digimon becomes unsuspended during your main
//!            phase, gain 1 memory.
//! Security: (none)
//!
//! References: Q1545, §6-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_026::PLAY_TAMER_GATE;

/// "a blue Tamer card" — the [On Play] free-play target (a Tamer whose colours include Blue).
fn blue_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Blue)
}

/// Whether `controller` has a Tamer in play (a battle-area instance whose top card is a Tamer).
fn has_tamer_in_play(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer())
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    // Q1545: the branch is chosen by the snapshot taken HERE (before any play).
    if has_tamer_in_play(ctx) {
        // "If you have a Tamer in play, gain 2 memory." — and NOTHING else.
        return Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]));
    }
    // "If you don't have a Tamer in play, you may play 1 blue Tamer from hand for free." — NO memory
    // gain on this branch (Q1545), even though the played Tamer means you'd "have one" afterward.
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], blue_tamer, &PLAY_TAMER_GATE)
}

fn inherited_unsuspend_gain(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [Your Turn] + "during your main phase".
    if ctx.game.turn() != ctx.controller || ctx.game.phase() != Phase::Main {
        return Ok(Outcome::Nothing);
    }
    // The SELF self-trigger: this exact Digimon became unsuspended, owned by the controller.
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.iid == me && m.owner == ctx.controller)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-026",
    name: "ワーガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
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
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] If you have a Tamer in play, gain 2 memory. If you don't have a Tamer in play, you may play 1 blue Tamer card from your hand without paying its memory cost.",
                "【登場時】自分のテイマーがいるとき、メモリーを+2する。自分のテイマーがいないとき、自分の手札から、青のテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】場上存在我方馴獸師時，記憶體+2。場上不存在我方馴獸師時，從我方手牌中，1張藍色馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】当我方的场上存在驯兽师时，内存值+2。当我方的场上没有驯兽师时，可以从我方的手牌中，不支付费用登场1张蓝色驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon becomes unsuspended during your main phase, gain 1 memory.",
                "【自分のターン】［ターンに1回］このデジモンがメインフェイズでアクティブになったとき、メモリーを+1する。",
                "【我方回合】［每回合1次］此數碼寶貝在主要階段為活動狀態時，記憶體+1。",
                "【我方的回合】[每回合1次]当此数码宝贝在主要阶段中转换为活跃状态时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_unsuspend_gain(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        // A printed DP so a FILL-topped field Digimon isn't trashed by the §17-1-3-2-1 DP-less sweep.
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play] with a Tamer already in play → gain 2 memory; no Tamer-play branch.
    #[test]
    fn on_play_with_tamer_gains_two_memory() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BTMR"], false)); // a Tamer in play
        g.players[0].hand = vec!["BT7-026".into(), "T-BTMR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        // play WereGarurumon (idx 0). With a Tamer in play it just gains 2 memory (no pause).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        // played cost 7, then +2 from the effect → net memory −7 + 2 = −5.
        assert_eq!(crate::memory_from(c, 0), -5, "gained 2 memory (cost 7, +2)");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BTMR".to_string()),
            "the spare Tamer stayed in hand (no play-a-Tamer branch)"
        );
    }

    // [On Play] with NO Tamer in play → opt in and play a blue Tamer from hand for free; per Q1545
    // NO +2 memory is gained even though you now have a Tamer.
    #[test]
    fn on_play_without_tamer_plays_blue_tamer_free_no_memory() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT7-026".into(), "T-BTMR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // gate (no Tamer in play) → yes → the Tamer pick (only one blue Tamer).
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BTMR")),
            "a blue Tamer was played for free"
        );
        // ONLY the WereGarurumon play cost (7) was paid; the Tamer play was free and gave NO +2.
        assert_eq!(
            crate::memory_from(c, 0),
            -7,
            "no +2 memory on the play-a-Tamer branch"
        );
    }

    // Inherited [Your Turn][Once Per Turn]: an effect unsuspends this Digimon during the main phase →
    // gain 1 memory. (Driven via a helper card's [Main] `Op::Unsuspend`.)
    static UNSUSPENDER: CardDef = CardDef {
        number: "T-UNSUS",
        name: "Unsuspendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Unsuspend {
                            iid: _ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn inherited_unsuspend_gains_memory_on_your_main_phase() {
        let reg = Registry::new(vec![&CARD, &UNSUSPENDER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 20;
        // iid 1: a host (FILL top) carrying WereGarurumon as a digivolution card, currently SUSPENDED.
        g.players[0]
            .battle
            .push(inst(1, &["BT7-026", "T-FILL"], true));
        // iid 2: the unsuspender whose [Main] unsuspends iid 1.
        g.players[0].battle.push(inst(2, &["T-UNSUS"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "iid 1 was unsuspended"
        );
        assert_eq!(crate::memory_from(c, 0), 1, "inherited box gained 1 memory");
    }
}
