//! ST22-13 GrandGalemon（グランゲイルモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Bird Dragon][Vortex Warriors][LIBERATOR], Data, rarity SR.
//! Digivolve: Green Lv.4: Cost 3 (the DB's plain printed line).
//! Effect: ＜Fortitude＞ ＜Vortex＞
//!         [On Play] [When Digivolving] [When Attacking] You may suspend 1 Digimon. Then,
//!         this Digimon gets +3000 DP for the turn.
//! Inherited: [When Attacking] [Once Per Turn] If your opponent has no unsuspended Digimon,
//!            this Digimon with the [Vortex Warriors] trait may unsuspend.
//! Security: (none)
//! JA effect: ≪不屈≫≪ヴォルテクス≫【登場時】【進化時】【アタック時】デジモン1体をレストできる。
//!            その後、ターン終了まで、このデジモンをDP+3000。
//! JA inherited: 【アタック時】[ターンに1回]アクティブ状態の相手のデジモンがいないなら、特徴に
//!               「ヴォルテクスウォリアー」を持つこのデジモンをアクティブにできる。
//!
//! References: §15-8-3-9, §16-27, §16-33.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_13::SUSPEND_PICK;
use crate::decision::prompt::catalog::st22_13::UNSUSPEND_GATE;

// [On Play] [When Digivolving] [When Attacking] You may suspend 1 Digimon. Then, this
// Digimon gets +3000 DP for the turn.
fn may_suspend_then_pump(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = Vec::new();
    // Q5445: either player's Digimon, regardless of orientation (§1-3-3).
    let filter = Filter::any_digimon();
    if !ctx.all_digimons(filter.clone()).is_empty()
        && let Some(target) = ctx.pick_digimon_prompt(filter, true, &SUSPEND_PICK)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    // "Then, +3000": JA 「その後」 — an independent sequential process, NOT a §15-7 "by X"
    // condition, so it applies regardless of the suspend (see the header ruling).
    ops.push(Op::ModifyDp {
        iid: me,
        delta: 3000,
        duration: Duration::ThisTurn,
    });
    Ok(Outcome::Sequence(ops))
}

// Inherited [When Attacking] [Once Per Turn]: if your opponent has no unsuspended Digimon,
// this Digimon with the [Vortex Warriors] trait may unsuspend.
fn inherited_may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon with the [Vortex Warriors] trait": the host's CURRENT top must carry it.
    let Some(top) = top_card_def(ctx.game, ctx.registry, &me) else {
        return Ok(Outcome::Nothing);
    };
    if !crate::card_query::catalog::st22_13::TRAIT_EXACT_1.matches(&top) {
        return Ok(Outcome::Nothing);
    }
    // "If your opponent has no unsuspended Digimon" — read at activation (§15-8-3-9).
    if !ctx
        .all_digimons(Filter::opponent_digimon().suspended(false))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST22-13",
    name: "グランゲイルモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[
        crate::TypeTrait::BIRD_DRAGON,
        crate::TypeTrait::VORTEX_WARRIORS,
        crate::TypeTrait::LIBERATOR,
    ],
    properties: &[Property::Fortitude, Property::Vortex],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] You may suspend 1 Digimon. Then, this Digimon gets +3000 DP for the turn.",
                "【登場時】【進化時】【アタック時】デジモン1体をレストできる。その後、ターン終了まで、このデジモンをDP+3000。",
                "【登場時】【進化時】【攻擊時】可使1隻數碼寶貝休息。之後，在回合結束前，此數碼寶貝的DP值+3000。",
                "【登场时】【进化时】【攻击时】可以将1只数码宝贝转换为休息状态。此后，直到回合结束为止，此数码宝贝的DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If your opponent has no unsuspended Digimon, this Digimon with the [Vortex Warriors] trait may unsuspend.",
                "【アタック時】[ターンに1回]アクティブ状態の相手のデジモンがいないなら、特徴に「ヴォルテクスウォリアー」を持つこのデジモンをアクティブにできる。",
                "【攻擊時】［每回合1次］若場上不存在對方活動狀態的數碼寶貝，擁有「渦旋戰士」特徵的此數碼寶貝可置為活動狀態。",
                "【攻击时】[每回合1次]若对方场上不存在活跃状态的数码宝贝，则可以将拥有“旋风战士”特征的此数码宝贝转换为活跃状态。",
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
                run: |ctx| may_suspend_then_pump(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| may_suspend_then_pump(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| may_suspend_then_pump(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_may_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.6 top WITH the [Vortex Warriors] trait — the inherited carrier.
    static VW6: CardDef = CardDef {
        number: "T-VW6",
        name: "Vortexmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::VORTEX_WARRIORS],
        ..CardDef::EMPTY
    };
    // A Lv.6 top WITHOUT the trait — the inherited box must stay silent under it.
    static PLAIN6: CardDef = CardDef {
        number: "T-PLN6",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &SMALL, &MINE, &VW6, &PLAIN6])
    }

    // [On Play]: the pick spans BOTH sides (and the fresh GrandGalemon itself); suspending
    // the opponent's Digimon works, and the "Then" +3000 lands for the turn.
    #[test]
    fn on_play_suspends_either_side_and_pumps_self() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST22-13".into()];
        g.players[0].battle = vec![inst(3, &["T-MINE"], false)];
        g.players[1].battle = vec![inst(2, &["T-SML"], false)];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(SUSPEND_PICK.text().clone())
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(
                    options.contains(&2) && options.contains(&3),
                    "JA names no side — both players' unsuspended Digimon are legal: {options:?}"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            10000,
            "7000 + the 'Then' 3000 for the turn"
        );
        assert_eq!(c.memory, 3, "play cost 7 paid");
    }

    // Declining the gate skips the suspend — but the JA-「その後」 +3000 STILL applies
    // (the header ruling: 「できる。その後…」 is not a §15-7 「ことで」 cost).
    #[test]
    fn decline_skips_suspend_but_still_pumps() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST22-13".into()];
        g.players[1].battle = vec![inst(2, &["T-SML"], false)];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| !i.suspended),
            "nothing suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            10000,
            "the 'Then' +3000 runs regardless of the declined suspend"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Source4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: same may-suspend-then-pump body, driven by a real digivolve.
    #[test]
    fn when_digivolving_suspends_and_pumps_self() {
        let reg = Registry::new(vec![&CARD, &SRC4, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-S4"], false)); // Lv.4 green digivolve source
        g.players[0].hand = vec!["ST22-13".into()];
        g.players[0].deck = vec!["T-SML".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(2, &["T-SML"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended via [When Digivolving]"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            10000,
            "7000 + the 'Then' 3000 for the turn"
        );
    }

    // effect[2] [When Attacking]: same body, driven by a real attack.
    #[test]
    fn when_attacking_suspends_and_pumps_self() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["ST22-13"], false));
        let mut target = inst(2, &["T-SML"], true);
        target.suspended = true;
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the may-suspend half
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            10000,
            "7000 + the 'Then' 3000 via [When Attacking]"
        );
    }

    // Inherited [When Attacking]: opponent has NO unsuspended Digimon + the top carries
    // [Vortex Warriors] → the gate offers, and the attacker unsuspends after its attack.
    #[test]
    fn inherited_unsuspends_when_opponent_all_suspended() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST22-13", "T-VW6"], false)];
        g.players[1].battle = vec![inst(2, &["T-SML"], true)]; // suspended — a legal target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(UNSUSPEND_GATE.text().clone())
        );
        r = e.answer_choice(Answer::Bool(true));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the attacker unsuspended"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the 2000 defender lost the 11000 battle"
        );
    }

    // Gate blocked (a): the opponent still has an unsuspended Digimon → no offer at all.
    #[test]
    fn inherited_gate_blocked_by_an_unsuspended_opponent_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST22-13", "T-VW6"], false)];
        g.players[1].battle = vec![
            inst(2, &["T-SML"], true),
            inst(3, &["T-SML"], false), // UNsuspended → the condition fails
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle,
            "no gate"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the attacker stays suspended"
        );
    }

    // Gate blocked (b): a top WITHOUT the [Vortex Warriors] trait — "this Digimon with the
    // [Vortex Warriors] trait" fails, no offer even with the opponent all-suspended.
    #[test]
    fn inherited_gate_blocked_without_the_trait_on_top() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST22-13", "T-PLN6"], false)];
        g.players[1].battle = vec![inst(2, &["T-SML"], true)];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle,
            "no gate"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the attacker stays suspended"
        );
    }

    // ＜Fortitude＞ + ＜Vortex＞ are printed properties (their behaviours are engine-fixed and
    // ST18-tested) — the icons must surface through the one `has_keyword` read.
    #[test]
    fn has_fortitude_and_vortex_properties() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST22-13"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Fortitude));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Vortex));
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
    fn selection_b_same_state_suspend_keeps_independent_dp() {
        let plain = &crate::cards::card_st1_03::CARD;
        let registry = Registry::new(vec![&CARD, plain]);
        for chosen in [Some(10), Some(11), None] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(2, &[plain.number], false),
                selection_b_instance(3, &[plain.number], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[1].battle = vec![
                selection_b_instance(10, &[plain.number], true),
                selection_b_instance(11, &[plain.number], false),
            ];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(SUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[2, 3, 100, 10, 11]);
                        selection_b_pick(chosen)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw);
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 100),
                10000,
                "the independent Then grants DP even after declining or a same-state choice"
            );
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && i.suspended == (chosen == Some(11)))
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended)
            );
        }
    }

    #[test]
    fn selection_b_previous_unsuspend_does_not_hide_inherited_gate_or_opt_choice() {
        let earlier = &crate::cards::card_st18_10::CARD;
        let carrier = &crate::cards::card_ex11_035::CARD;
        let plain = &crate::cards::card_st1_03::CARD;
        assert!(carrier.traits.contains(&crate::TypeTrait::VORTEX_WARRIORS));
        assert_eq!(
            (carrier.level, carrier.dp),
            (CardNumber::new(6), CardNumber::new(12000))
        );
        // Explicit initial pile fixture of formal cards: the earlier inherited attack effect resolves first.
        let registry = Registry::new(vec![&CARD, earlier, carrier, plain]);
        for accept in [true, false] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[earlier.number, CARD.number, carrier.number], false),
                selection_b_instance(2, &[plain.number], true),
            ];
            game.players[1].battle = vec![
                selection_b_instance(10, &[plain.number], true),
                selection_b_instance(11, &[plain.number], true),
            ];
            game.players[1].security = vec![SecCard::down(plain.number.into()); 4];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10),
                },
                |d, g| {
                    if let DecisionKind::ChoosePendingEffect { options } = d.kind.selection_kind() {
                        if let Some(index) = options
                            .iter()
                            .position(|o| o.inherited_from.as_deref() == Some(earlier.number))
                        {
                            return Answer::Number(index as i32);
                        }
                        return Answer::Number(options.len() as i32);
                    }
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        saw = true;
                        assert!(
                            g.players[0]
                                .battle
                                .iter()
                                .any(|i| i.iid == 1 && !i.suspended),
                            "earlier formal inherited effect already unsuspended the host"
                        );
                        Answer::Bool(accept)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(
                saw,
                "already-active host still has a real optional activation gate"
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2 && i.suspended)
            );
            let mut second = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(11),
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        second = true;
                        Answer::Bool(true)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(
                second, !accept,
                "same-state acceptance spends this inherited OPT; declining preserves it"
            );
        }
    }
}
