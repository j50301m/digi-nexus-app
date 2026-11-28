//! BT24-047 Kokatorimon（コカトリモン） — Digimon / Green / Lv.4 / DP 4000 / play 4 / Champion / Data /
//!   [Giant Bird].
//! Digivolve: Green Lv.3: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] You may suspend 1 Digimon. If this effect suspended your
//!     Digimon, 1 of your Digimon with [Avian] or [Bird] in any of its traits or the
//!     [Vortex Warriors] trait unsuspends. If this effect unsuspended, that Digimon may attack.
//! [Inherited] [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in
//!   battle, gain 1 memory.
//! [Security] (none)
//! Q&A: Q5636 — EITHER side's Digimon may be suspended. Q5637 — a simultaneous mutual deletion
//!   does not trigger the inherited box.

use crate::card_query::catalog::bt24_047 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_047::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt24_047::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt24_047::UNSUSPEND_PICK;

/// 「特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ」 — the fragment read plus the
/// exact team trait.
fn bird_or_vortex(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
        || d.matches_trait(&query::TRAIT_EXACT_VORTEX_WARRIORS)
}

/// `[On Play]/[When Digivolving]`: the optional suspend → the own-side unsuspend branch → the
/// may-attack tail.
fn suspend_unsuspend_attack(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::any_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(t) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &SUSPEND_PICK)? else {
            return Ok(Outcome::Nothing);
        };
        let yours = effect_suspends_your_digimon(ctx, t.clone());
        Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid: t }],
            move |ctx, applied| {
                if !yours || !applied.took_effect(0) {
                    return Ok(Outcome::Nothing);
                }
                let unsuspendable = ctx
                    .all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid)
                            .is_some_and(|d| bird_or_vortex(&d))
                    })
                    .collect();
                let Some(u) = ctx
                    .pick_from_iids_prompt(unsuspendable, 1, 1, &UNSUSPEND_PICK)?
                    .first()
                    .cloned()
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::then_sequence(
                    vec![Op::Unsuspend { iid: u.clone() }],
                    move |ctx, applied| {
                        Ok(
                            if applied.took_effect(0) && ctx.game.current_attack().is_none() {
                                Outcome::Sequence(vec![Op::EndOfTurnAttack {
                                    attacker: u,
                                    suspend: true,
                                }])
                            } else {
                                Outcome::Nothing
                            },
                        )
                    },
                ))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[All Turns][OPT]` `When::WhenWinningBattle`: gain 1 memory (Q5637: a surviving
/// winner only — engine-enforced).
fn inherited_win_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-047",
    name: "コカトリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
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
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may suspend 1 Digimon. If this effect suspended your Digimon, 1 of your Digimon with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait unsuspends. If this effect unsuspended, that Digimon may attack.",
                "【登場時】【進化時】デジモン1体をレストできる。この効果で自分のデジモンがレストしたなら、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン1体をアクティブにする。この効果でアクティブになったなら、そのデジモンでアタックできる。",
                "【登場時】【進化時】可使1隻數碼寶貝休息。若我方數碼寶貝因此效果休息，將我方1隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝置為活動狀態。若因此效果置為活動狀態，可以使用該數碼寶貝進行攻擊。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。若通过此效果将我方的数码宝贝转换为休息状态，则将我方1只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝转换为活跃状态。若通过此效果转换为活跃状态，则可以用该数码宝贝进行攻击。",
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
                run: |ctx| suspend_unsuspend_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_unsuspend_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_win_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIRD: CardDef = CardDef {
        number: "T-BIRD",
        name: "Birdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::GIANT_BIRD],
        ..CardDef::EMPTY
    };
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Green Lv.3 digivolve target for the printed line (cost 2).
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.colors == [Color::Green] && r.level == Some(3) && r.cost == 2)
        );
        assert!(bird_or_vortex(&crate::LiveCard::loose(&BIRD)));
        assert!(!bird_or_vortex(&crate::LiveCard::loose(&MINE)));
    }

    // Suspending YOUR OWN Digimon unsuspends a suspended bird (the attack tail is declined).
    #[test]
    fn suspending_own_unsuspends_a_bird() {
        let reg = Registry::new(vec![&CARD, &BIRD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MINE"], false)); // the suspend target
        g.players[0].battle.push(inst(2, &["T-BIRD"], true)); // the suspended bird
        g.players[0].hand = vec!["BT24-047".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if e.decision().expect("d").prompt.label.as_ref() == Some(&UNSUSPEND_PICK) {
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("host")
                        .suspended
                );
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // suspend my plain Digimon
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                // Decline the granted attack's target choice.
                DecisionKind::ChooseMode { .. } => {
                    assert!(
                        !e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 2)
                            .expect("bird")
                            .suspended
                    );
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the chosen Digimon was suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the suspended bird unsuspended"
        );
    }

    // Suspending the OPPONENT's Digimon (Q5636 legal) skips the unsuspend branch entirely.
    #[test]
    fn suspending_opponent_skips_the_branch() {
        let reg = Registry::new(vec![&CARD, &BIRD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-BIRD"], true));
        g.players[0].hand = vec!["BT24-047".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    panic!("no unsuspend pick when the opponent's Digimon was suspended")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| i.suspended),
            "Q5636: the opponent's Digimon may be suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the bird stays suspended — no unsuspend branch"
        );
    }

    // The just-suspended own Digimon may itself be the unsuspend target (suspend → unsuspend).
    #[test]
    fn the_suspend_target_itself_may_unsuspend() {
        let reg = Registry::new(vec![&CARD, &BIRD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-BIRD"], false)); // unsuspended bird
        g.players[0].hand = vec!["BT24-047".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "suspended by the effect, then unsuspended by the branch"
        );
    }

    // Inherited [All Turns][OPT]: the carrier deletes an opponent Digimon in battle and survives
    // → +1 memory.
    #[test]
    fn inherited_battle_win_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-047", "T-TOP"], false));
        g.players[1].battle.push(inst(20, &["T-OPP"], true)); // suspended → a legal target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "deleted in battle"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the winner survived"
        );
        assert_eq!(c.memory, 3, "the inherited box gained 1 memory");
    }

    // Box coverage: [When Digivolving] (effect[1], same body) — digivolving into
    // Kokatorimon suspends your own Digimon, which unsuspends a suspended bird.
    #[test]
    fn when_digivolving_suspends_own_unsuspends_a_bird() {
        let reg = Registry::new(vec![&CARD, &HOST3, &BIRD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST3"], false));
        g.players[0].battle.push(inst(2, &["T-MINE"], false)); // the suspend target
        g.players[0].battle.push(inst(3, &["T-BIRD"], true)); // the suspended bird
        g.players[0].hand = vec!["BT24-047".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the chosen Digimon was suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .is_some_and(|i| !i.suspended),
            "the suspended bird unsuspended"
        );
    }
    #[test]
    fn each_transition_must_happen_before_its_follow_up() {
        for blocked_step in [Restriction::Suspend, Restriction::Unsuspend] {
            let reg = Registry::new(vec![&CARD, &BIRD, &MINE, &OPP]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 40;
            let mut mine = inst(1, &["T-MINE"], false);
            let mut bird = inst(2, &["T-BIRD"], true);
            let buff = Buff::rule(
                BuffKind::Restrict(blocked_step),
                crate::DurationData::Permanent,
            );
            if blocked_step == Restriction::Suspend {
                mine.buffs_mut().push(buff);
            } else {
                bird.buffs_mut().push(buff);
            }
            g.players[0].battle.extend([mine, bird]);
            g.players[0].hand = vec!["BT24-047".into()];
            g.players[1].battle.push(inst(10, &["T-OPP"], true));
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut saw_unsuspend = false;
            for _ in 0..20 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("decision").clone();
                result = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { .. }
                        if d.prompt.label.as_ref() == Some(&SUSPEND_PICK) =>
                    {
                        e.answer_choice(Answer::Iids(vec![1]))
                    }
                    DecisionKind::ChooseDigimon { .. }
                        if d.prompt.label.as_ref() == Some(&UNSUSPEND_PICK) =>
                    {
                        saw_unsuspend = true;
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .any(|i| i.iid == 1 && i.suspended)
                        );
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => panic!("failed transition must not offer an attack: {d:?}"),
                };
            }
            assert_ne!(result, StepResult::AwaitDecision);
            assert_eq!(saw_unsuspend, blocked_step == Restriction::Unsuspend);
            assert!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2 && i.suspended)
            );
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
            );
        }
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_active_bird_is_legal_but_actual_unsuspend_controls_attack()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, suspend_own) in [(false, true), (true, true), (true, false)] {
            // Trusted snapshot: Deramon is an old Avian Digimon; Kokatorimon is a Giant Bird.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(2, &["ST1-03"], false),
                state_instance(3, &["BT24-048"], rested),
                state_instance(4, &["BT24-048"], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[1].battle = vec![state_instance(10, &["ST1-03"], false)];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 })
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                state_selection_answer(
                    &mut engine,
                    &registry,
                    Answer::Iids(vec![if suspend_own { 2 } else { 10 }])
                )?,
                if suspend_own {
                    StepResult::AwaitDecision
                } else {
                    StepResult::Idle
                }
            );
            if suspend_own {
                let d = engine.decision().ok_or("bird unsuspend choice")?;
                assert_eq!(d.prompt.label.as_ref(), Some(&*UNSUSPEND_PICK));
                let DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } = d.kind.selection_kind()
                else {
                    return Err("bird selection".into());
                };
                assert_eq!(options, &vec![3, 4, 30]);
                assert_eq!((*min, *max), (1, 1));
                let step = state_selection_answer(&mut engine, &registry, Answer::Iids(vec![3]))?;
                if rested {
                    assert_eq!(step, StepResult::AwaitDecision);
                    assert!(matches!(
                        engine
                            .decision()
                            .ok_or("actual unsuspend allows attack")?
                            .kind
                            .selection_kind(),
                        DecisionKind::ChooseMode { .. }
                    ));
                    assert_eq!(
                        state_selection_answer(&mut engine, &registry, Answer::Number(0))?,
                        StepResult::Idle
                    );
                } else {
                    assert_eq!(
                        step,
                        StepResult::Idle,
                        "an active target does not earn the attack"
                    );
                }
            }
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .map(|i| i.suspended),
                Some(rested && !suspend_own)
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 4)
                    .map(|i| i.suspended),
                Some(true)
            );
            assert!(
                !engine
                    .events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::AttackDeclared { .. }))
            );
        }
        Ok(())
    }
}
