//! EX11-035 Zephagamon（ゼファーガモン） — Digimon / Green / Lv.6 / DP 12000 / play cost 11 / Mega / Data /
//!   [Magic Knight]/[Vortex Warriors]/[LIBERATOR].
//! Digivolve: Green Lv.5: Cost 3.
//! [Effect]
//!   ＜Piercing＞ ＜Vortex＞ ＜Blocker＞
//!   [When Digivolving] You may unsuspend 1 Digimon. Then, you may suspend 1 Digimon.
//!   [All Turns] [Once Per Turn] When any of your Digimon suspend, you may play 1 3000 DP or lower
//!     green Digimon card with [Avian] or [Bird] in any of its traits from your hand without paying
//!     the cost. For each suspended Digimon, add 2000 to this effect's DP maximum.
//!   (Rule) Trait: Has [Bird Dragon] Type.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5857 — the [When Digivolving] unsuspend / suspend can each target EITHER player's Digimon
//!   ("1 Digimon", no side restriction).
//!
//! References: §15-1-2, §15-8-3-7.

use crate::cards::prelude::*;

// Q5857: either player's Digimon. The side is in every one of these because it is the decision —
// a player reading "1 Digimon" assumes their own and stops looking at the opponent's board.
use crate::decision::prompt::catalog::ex11_035::PLAY_GATE;
use crate::decision::prompt::catalog::ex11_035::PLAY_PICK;
use crate::decision::prompt::catalog::ex11_035::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex11_035::UNSUSPEND_PICK;

/// 「特徴に「鳥」を含む緑のデジモンカード」 (the play candidate; DP cap applied dynamically by the
/// caller).
fn green_avian_bird_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Green)
        && crate::card_query::catalog::ex11_035::TRAIT_CONTAINS_1.matches(&d)
}

/// The number of suspended Digimon on the field (both sides — the text is unqualified "each suspended
/// Digimon").
fn suspended_digimon_count(ctx: &Ctx) -> usize {
    (0..2usize)
        .flat_map(|__seat| ctx.game.battle(__seat))
        .filter(|i| {
            i.suspended()
                && top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
        })
        .count()
}

/// `[When Digivolving]`: you may unsuspend 1 Digimon, then you may suspend 1 Digimon (Q5857 — either
/// player's; two separate optional picks).
fn when_digivolving(ctx: &Ctx) -> RunResult {
    // Q5857: either player's Digimon, regardless of orientation (§1-3-3).
    let unsusp_pool = ctx.all_digimons(Filter::any_digimon());
    if unsusp_pool.is_empty() {
        return may_suspend_one(ctx);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(unsusp_pool, 0, 1, &UNSUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return may_suspend_one(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid }],
        |ctx, _applied| may_suspend_one(ctx),
    ))
}

/// "Then, you may suspend 1 Digimon" (Q5857 — either player's). Read on the post-unsuspend board
/// (§15-8-3-7). §1-3-3 permits choosing a Digimon already suspended.
fn may_suspend_one(ctx: &Ctx) -> RunResult {
    let susp_pool = ctx.all_digimons(Filter::any_digimon());
    if susp_pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(susp_pool, 0, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
}

/// `[All Turns][Once Per Turn]` `When::WhenSuspended`: when any of your Digimon suspend, you may play
/// 1 green [Avian]/[Bird] Digimon from hand with DP ≤ (3000 + 2000 × suspended count) free.
fn when_your_digimon_suspends(ctx: &ActivationCtx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner == ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let cap = 3000 + 2000 * suspended_digimon_count(ctx) as i32;
    // Build the hand candidate list inline (the DP cap is dynamic — a static `fn accept` can't read it).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| green_avian_bird_digimon(d) && d.is_dp_at_most(cap))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_index, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_index,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-035",
    name: "ゼファーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::MAGIC_KNIGHT,
        crate::TypeTrait::VORTEX_WARRIORS,
        crate::TypeTrait::LIBERATOR,
    ],
    rule_traits: &["鳥竜型"],
    properties: &[Property::Piercing, Property::Vortex, Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may unsuspend 1 Digimon. Then, you may suspend 1 Digimon.",
                "【進化時】デジモン1体をアクティブにできる。その後、デジモン1体をレストできる。",
                "【進化時】1隻數碼寶貝可置為活動狀態。之後，可使1隻數碼寶貝休息。",
                "【进化时】可以将1只数码宝贝转换为活跃状态。此后，可以将1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon suspend, you may play 1 3000 DP or lower green Digimon card with [Avian] or [Bird] in any of its traits from your hand without paying the cost. For each suspended Digimon, add 2000 to this effect's DP maximum.",
                "【お互いのターン】[ターンに1回]自分のデジモンがレストしたとき、自分の手札から、特徴に「鳥」を含む緑のDP3000以下のデジモンカード1枚をコストを支払わずに登場できる。レスト状態のデジモン1体ごとに、この効果のDP上限+2000。",
                "【雙方回合】［每回合1次］我方數碼寶貝休息時，從我方手牌中，1張含有「鳥」特徵綠色DP值3000以下的數碼寶貝卡不需耗費消耗值即可登場。每有1隻休息狀態的數碼寶貝，此效果的DP上限+2000。",
                "【双方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，可以从我方的手牌中，不支付费用登场1张特征中包含“鸟”且DP不高于3000的绿色数码宝贝卡牌。场上每存在1只休息状态的数码宝贝，此效果的DP上限+2000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_your_digimon_suspends(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green [Avian] Lv.3 (a valid free-play candidate; DP 2000 ≤ any positive cap).
    static AVI: CardDef = CardDef {
        number: "T-AVI",
        name: "Avimon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AVIAN],
        ..CardDef::EMPTY
    };
    // A green non-Avian/Bird Digimon (never a candidate).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Green Lv.5 base for Zephagamon's digivolve line.
    static G5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(CARD.properties.contains(&Property::Vortex));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            test_base_traits(&CARD).any(|t| t == "鳥竜型"),
            "(Rule) Bird Dragon joins traits"
        );
    }

    // The "Then, you may suspend 1 Digimon" reads the post-unsuspend board: the digivolving stack is
    // the only Digimon and it is suspended, so the suspend window exists only because this effect's
    // own first half unsuspended it. Reverting the two-step split leaves the suspend pool empty.
    #[test]
    fn the_suspend_sees_the_digimon_its_own_unsuspend_freed() {
        let reg = Registry::new(vec![&CARD, &G5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G5"], true)); // the only Digimon, suspended
        g.players[0].hand = vec!["EX11-035".into()];
        g.players[0].deck = vec!["T-G5".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut suspend_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_suspend = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == SUSPEND_PICK.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if is_suspend {
                        suspend_offered = true;
                        assert_eq!(
                            options,
                            vec![1],
                            "the just-unsuspended Digimon is the suspend candidate"
                        );
                    }
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            suspend_offered,
            "the Then clause offered a suspend on the post-unsuspend board"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "unsuspended, then suspended again"
        );
    }

    // effect[1] [All Turns]: when your Digimon suspends (via the [When Digivolving] suspend), you may
    // play a green [Avian] Digimon from hand for free.
    #[test]
    fn suspend_lets_you_play_avian_free() {
        let reg = Registry::new(vec![&CARD, &AVI, &G5]);
        let mut g = base();
        // A Green Lv.5 base to digivolve Zephagamon over; an [Avian] in hand; another own Digimon to
        // suspend via the [When Digivolving] "you may suspend 1 Digimon".
        g.players[0].battle.push(inst(1, &["T-G5"], false));
        g.players[0].battle.push(inst(2, &["T-G5"], false));
        g.players[0].hand = vec!["EX11-035".into(), "T-AVI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut suspended_iid2 = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Prefer suspending iid 2 (an unsuspended own Digimon) to trigger the play box.
                    if options.contains(&2) && !suspended_iid2 {
                        suspended_iid2 = true;
                        e.answer_choice(Answer::Iids(vec![2]))
                    } else if let Some(&first) = options.first() {
                        e.answer_choice(Answer::Iids(vec![first]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![]))
                    }
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AVI")),
            "the green [Avian] Digimon entered play for free after a suspend"
        );
    }

    // The play candidate must be a green [Avian]/[Bird] Digimon (a plain green Digimon never qualifies).
    #[test]
    fn play_candidate_requires_avian_or_bird() {
        assert!(
            !green_avian_bird_digimon(LiveCard::loose(&PLAIN)),
            "a plain green Digimon is not an [Avian]/[Bird]"
        );
        assert!(
            green_avian_bird_digimon(LiveCard::loose(&AVI)),
            "a green [Avian] Digimon qualifies"
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    fn selection_b_pick(chosen: Option<crate::Iid>) -> Answer {
        Answer::Iids(chosen.into_iter().collect())
    }

    #[test]
    fn selection_b_both_independent_choices_keep_both_orientations() {
        let plain = &crate::cards::card_st1_03::CARD;
        // G5 is an explicit source fixture; all other field cards are formal cards.
        let registry = Registry::new(vec![&CARD, &G5, plain]);
        for (unsuspend, suspend) in [(Some(2), Some(10)), (Some(3), Some(11)), (None, None)] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[G5.number], false),
                selection_b_instance(2, &[plain.number], false),
                selection_b_instance(3, &[plain.number], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].deck = vec![plain.number.into(); 3];
            game.players[1].battle = vec![
                selection_b_instance(10, &[plain.number], true),
                selection_b_instance(11, &[plain.number], false),
            ];
            let mut engine = Engine::new(game, &registry);
            let (mut first, mut second) = (false, false);
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        first = true;
                        selection_b_options(d, &[1, 2, 3, 10, 11]);
                        selection_b_pick(unsuspend)
                    } else if d.prompt.label.as_ref() == Some(SUSPEND_PICK.text()) {
                        second = true;
                        selection_b_options(d, &[1, 2, 3, 10, 11]);
                        selection_b_pick(suspend)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(first && second);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (unsuspend != Some(3)))
            );
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && i.suspended == (suspend == Some(11)))
            );
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10 && i.suspended)
            );
        }
    }
}
