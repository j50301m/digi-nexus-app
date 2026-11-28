//! BT25-026 Crescemon（クレシェモン） — Digimon / Blue / Lv.5 / DP 7000 / play 6 / Ultimate / Data /
//!   [Wizard]/[Iliad]/[TS].
//! Digivolve: Blue/Red Lv.4: Cost 3 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3
//! [Effect]
//!   [On Play] [When Digivolving] Trash the bottom 3 digivolution cards of 1 of your opponent's
//!     Digimon. Then, 1 of their Digimon with no digivolution cards can't suspend until their
//!     turn ends.
//!   [Your Turn] When your Digimon are played or digivolve, if any of them are red, this Digimon
//!     may digivolve into [Dianamon] in the trash with the cost reduced by 2.
//! [Inherited]
//!   [Your Turn] This Digimon's attack target can't change.
//! [Security] (none)
//! Q6290/Q6291: the red play/digivolve observer checks the Digimon after digivolution.
//!
//! Rules: §11-2-7-2/3; Q2280/Q6081 prohibit block, Raid and effect-driven target changes.

use crate::cards::card_bt25_024::red_observer_trash_digivolve;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_026::SUSPEND_LOCK_PICK;
use crate::decision::prompt::catalog::bt25_026::TRASH_BOTTOM_PICK;
use crate::decision::prompt::catalog::bt25_026::TRASH_DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt25_026::TRASH_DIGIVOLVE_PICK;

/// `[On Play]`/`[When Digivolving]`: trash the bottom 3 digivolution cards of 1 opponent Digimon;
/// then 1 opponent Digimon with no digivolution cards can't suspend until their turn ends.
fn strip_then_suspend_lock(ctx: &Ctx) -> RunResult {
    // Q2007 permits a bare host for ordinary digivolution-card trash.
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_BOTTOM_PICK)?
    else {
        return then_suspend_lock(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashBottomDigivolution {
            iid: target,
            count: Declared::Fixed(3),
        }],
        |ctx, _applied| then_suspend_lock(ctx),
    ))
}

/// "Then, 1 of their Digimon with no digivolution cards can't suspend until their turn ends." — the
/// pool is read on the POST-trash board (§15-8-3-7): the target step 1 really stripped qualifies,
/// one whose trash was blocked does not. Face-down §4-3-2 digivolution cards are untouched by the
/// trash op and still count as digivolution cards.
fn then_suspend_lock(ctx: &Ctx) -> RunResult {
    let lock_cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| digivolution_card_count(ctx.game, iid) == 0) // §4-3-2: face-down counts
        .collect();
    let dur = until_their_turn_end(ctx);
    Ok(
        match ctx
            .pick_from_iids_prompt(lock_cands, 1, 1, &SUSPEND_LOCK_PICK)?
            .first()
        {
            Some(target) => Outcome::Sequence(vec![Op::Restrict {
                iid: target.clone(),
                restriction: Restriction::Suspend,
                duration: dur,
            }]),
            None => Outcome::Nothing,
        },
    )
}

fn red_observer_into_dianamon(ctx: &ActivationCtx) -> RunResult {
    red_observer_trash_digivolve(
        ctx,
        &crate::card_query::catalog::bt25_026::NAME_EXACT_1,
        2,
        &TRASH_DIGIVOLVE_GATE,
        &TRASH_DIGIVOLVE_PICK,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-026",
    name: "クレシェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // §4-24: the printed Blue/Red line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::WIZARD,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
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
                "[On Play] [When Digivolving] Trash the bottom 3 digivolution cards of 1 of your opponent's Digimon. Then, 1 of their Digimon with no digivolution cards can't suspend until their turn ends.",
                "【登場時】【進化時】相手のデジモン1体の進化元を下から3枚破棄する。その後、相手のターン終了まで、進化元を持たない相手のデジモン1体はレストできない。",
                "【登場時】【進化時】從最下面廢除對方1隻數碼寶貝的進化元卡3張。之後，在對方回合結束前，對方1隻未持有進化元的數碼寶貝無法休息。",
                "【登场时】【进化时】丢弃对方1只数码宝贝最下方的3张进化源。此后，直到对方的回合结束为止，对方1只没有进化源的数码宝贝无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your Digimon are played or digivolve, if any of them are red, this Digimon may digivolve into [Dianamon] in the trash with the cost reduced by 2.",
                "【自分のターン】自分のデジモンが登場/進化したとき、そのデジモンが赤なら、このデジモンをトラッシュの「ディアナモン」に支払うコスト-2で進化できる。",
                "【我方回合】我方數碼寶貝登場/進化時，若該數碼寶貝為紅色，此數碼寶貝可以耗費消耗值-2進化成廢卡區中的「狄安娜獸」。",
                "【我方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝为红色，则可以将此数码宝贝以需支付的费用-2进化成废弃区中的“狄安娜兽”。",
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
                run: |ctx| strip_then_suspend_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| strip_then_suspend_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| red_observer_into_dianamon(ctx),
            },
        ),
    ],
    // The printed `[Inherited] [Your Turn] This Digimon's attack target can't change`
    // box, in the one shared spelling (§11-2-7-2/3, Q6081 — bars EVERY switch, not just a block).
    persistent: &[INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A trash [Dianamon] whose special line "Lv.5 w/[TS]: Cost 3" accepts Crescemon.
    static DIANAMON: CardDef = CardDef {
        number: "T-DIANA",
        name: "ディアナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        }],
        traits: &[
            crate::TypeTrait::SHAMAN,
            crate::TypeTrait::ILIAD,
            crate::TypeTrait::TS,
        ],
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-RED3",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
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

    fn reach_strip_pick(engine: &mut Engine<'_>, action: Action) {
        let mut step = engine.act(action);
        for _ in 0..8 {
            assert_eq!(step, StepResult::AwaitDecision);
            let decision = engine.decision().expect("pending decision");
            if decision.prompt.label.as_ref() == Some(TRASH_BOTTOM_PICK.text()) {
                return;
            }
            let DecisionKind::ChoosePendingEffect { options } = decision.kind.selection_kind()
            else {
                panic!("unexpected decision before the trash: {decision:?}");
            };
            step = engine.answer_choice(Answer::Number(options.len() as i32));
        }
        panic!("trash target was not offered");
    }

    #[test]
    fn ordinary_trash_offers_a_bare_target_beside_an_evolved_target() {
        static BLUE4: CardDef = CardDef {
            number: "T-BLUE4",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-TAMER",
            card_type: CardType::Tamer,
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD, &FILLER, &BLUE4, &TAMER]);
        for player in [0, 1] {
            for digivolve in [false, true] {
                let opponent = 1 - player;
                let mut game = Game::new();
                game.turn = player;
                game.phase = Phase::Main;
                game.turn_count = 5;
                game.memory = if player == 0 { 10 } else { -10 };
                game.next_iid = 40;
                game.players[player].hand = vec!["BT25-026".into()];
                game.players[player].deck = vec!["T-FILL".into(); 3];
                game.players[player].battle.push(inst(2, &["T-FILL"]));
                game.players[opponent].breeding.push(inst(13, &["T-FILL"]));
                game.players[opponent].battle = vec![
                    inst(10, &["T-FILL"]),
                    inst(11, &["T-FILL", "T-FILL", "T-FILL", "T-FILL"]),
                    inst(12, &["T-TAMER"]),
                ];
                let action = if digivolve {
                    game.players[player].battle.push(inst(1, &["T-BLUE4"]));
                    Action::Digivolve {
                        player,
                        hand_idx: 0,
                        target: 1,
                    }
                } else {
                    Action::PlayFromHand { player, idx: 0 }
                };
                let mut engine = Engine::new(game, &registry);
                reach_strip_pick(&mut engine, action);
                let decision = engine.decision().expect("trash target");
                assert_eq!(decision.chooser, player);
                assert!(
                    matches!(
                        decision.kind.selection_kind(),
                        DecisionKind::ChooseDigimon { options, min: 1, max: 1, .. }
                            if options == &[10, 11]
                    ),
                    "ordinary trash must offer both opponent Digimon: {decision:?}"
                );
                let continuation = engine.snapshot();
                let roundtrip = serde_json::from_slice(
                    &serde_json::to_vec(&continuation).expect("serialize trash pause"),
                )
                .expect("deserialize trash pause");
                for mut engine in [
                    engine,
                    Engine::restore(continuation.clone(), &registry),
                    Engine::restore(roundtrip, &registry),
                ] {
                    let step = engine.answer_choice(Answer::Iids(vec![10]));
                    assert_eq!(step, StepResult::AwaitDecision);
                    assert_eq!(
                        engine
                            .decision()
                            .expect("independent lock")
                            .prompt
                            .label
                            .as_ref(),
                        Some(SUSPEND_LOCK_PICK.text())
                    );
                    let continuation = engine.snapshot();
                    let mut engine = Engine::restore(
                        serde_json::from_slice(
                            &serde_json::to_vec(&continuation).expect("serialize lock pause"),
                        )
                        .expect("deserialize lock pause"),
                        &registry,
                    );
                    let mut step = engine.answer_choice(Answer::Iids(vec![10]));
                    for _ in 0..8 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let decision = engine.decision().expect("pending effect order");
                        let DecisionKind::ChoosePendingEffect { options } =
                            decision.kind.selection_kind()
                        else {
                            panic!("unexpected decision after the lock: {decision:?}");
                        };
                        step = engine.answer_choice(Answer::Number(options.len() as i32));
                    }
                    assert_eq!(step, StepResult::Idle);
                    let state = engine.committed();
                    assert!(state.players[opponent].trash.is_empty());
                    assert_eq!(state.players[opponent].battle[1].stack().len(), 4);
                    assert!(
                        state.players[opponent].battle[0]
                            .buffs()
                            .iter()
                            .any(|buff| { buff.kind == BuffKind::Restrict(Restriction::Suspend) })
                    );
                    let remaining = if digivolve { 7 } else { 4 };
                    assert_eq!(
                        state.memory,
                        if player == 0 { remaining } else { -remaining }
                    );
                }
            }
        }
    }

    #[test]
    fn bare_trash_host_keeps_the_replacement_window_and_independent_lock() {
        let registry = Registry::new(vec![&CARD, &FILLER, &crate::cards::card_bt10_084::CARD]);
        for player in [0, 1] {
            for accept in [false, true] {
                for responder_has_cards in [false, true] {
                    let opponent = 1 - player;
                    let mut game = Game::new();
                    game.turn = player;
                    game.phase = Phase::Main;
                    game.turn_count = 5;
                    game.memory = if player == 0 { 10 } else { -10 };
                    game.next_iid = 40;
                    game.players[player].hand = vec!["BT25-026".into()];
                    game.players[opponent].battle = vec![
                        inst(10, &["T-FILL"]),
                        inst(
                            20,
                            if responder_has_cards {
                                &["T-FILL", "T-FILL", "T-FILL", "BT10-084"]
                            } else {
                                &["BT10-084"]
                            },
                        ),
                    ];
                    let mut engine = Engine::new(game, &registry);
                    reach_strip_pick(&mut engine, Action::PlayFromHand { player, idx: 0 });
                    let mut step = engine.answer_choice(Answer::Iids(vec![10]));
                    let mut gates = 0;
                    let mut locks = 0;
                    for _ in 0..16 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let pause = engine.snapshot();
                        engine = Engine::restore(
                            serde_json::from_slice(
                                &serde_json::to_vec(&pause).expect("serialize replacement"),
                            )
                            .expect("deserialize replacement"),
                            &registry,
                        );
                        let decision = engine.decision().expect("replacement or lock");
                        let answer = match decision.kind.selection_kind() {
                            DecisionKind::YesNo | DecisionKind::Confirm => {
                                assert_eq!(decision.chooser, opponent);
                                assert_eq!(decision.prompt.source.as_deref(), Some("BT10-084"));
                                gates += 1;
                                Answer::Bool(accept)
                            }
                            DecisionKind::ChooseCards { options, max, .. } => {
                                assert!(accept && responder_has_cards);
                                assert_eq!(decision.chooser, opponent);
                                Answer::Indices((0..usize::from(*max).min(options.len())).collect())
                            }
                            DecisionKind::ChooseDigimon { options, .. } => {
                                assert_eq!(decision.chooser, player);
                                assert_eq!(
                                    decision.prompt.label.as_ref(),
                                    Some(SUSPEND_LOCK_PICK.text())
                                );
                                assert!(options.contains(&10));
                                locks += 1;
                                Answer::Iids(vec![10])
                            }
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            _ => panic!("unexpected replacement decision: {decision:?}"),
                        };
                        step = engine.answer_choice(answer);
                    }
                    assert_eq!(step, StepResult::Idle);
                    assert_eq!((gates, locks), (1, 1));
                    let state = engine.committed();
                    let removed = if accept && responder_has_cards { 3 } else { 0 };
                    assert_eq!(state.players[opponent].trash.len(), removed);
                    assert_eq!(state.players[opponent].battle[0].stack().len(), 1);
                    assert_eq!(
                        state.players[opponent].battle[1].stack().len(),
                        if responder_has_cards { 4 - removed } else { 1 }
                    );
                    assert!(
                        crate::collect_modifiers(state, &registry, 10)
                            .contains(&Modifier::Restrict(Restriction::Suspend))
                    );
                    assert_eq!(state.memory, if player == 0 { 4 } else { -4 });
                }
            }
        }
    }

    #[test]
    fn an_immune_host_remains_selectable_and_then_uses_the_actual_board() {
        let registry = Registry::new(vec![&CARD, &FILLER, &crate::cards::card_ex2_007::CARD]);
        for player in [0, 1] {
            for has_sources in [false, true] {
                let opponent = 1 - player;
                let mut game = Game::new();
                game.turn = player;
                game.phase = Phase::Main;
                game.turn_count = 5;
                game.memory = if player == 0 { 10 } else { -10 };
                game.next_iid = 40;
                game.players[player].hand = vec!["BT25-026".into()];
                game.players[opponent].battle = vec![
                    inst(
                        10,
                        if has_sources {
                            &["T-FILL", "T-FILL", "T-FILL", "EX2-007"]
                        } else {
                            &["EX2-007"]
                        },
                    ),
                    inst(20, &["T-FILL"]),
                ];
                let mut engine = Engine::new(game, &registry);
                reach_strip_pick(&mut engine, Action::PlayFromHand { player, idx: 0 });
                assert!(
                    matches!(engine.decision().expect("trash").kind.selection_kind(),
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&10))
                );
                assert_eq!(
                    engine.answer_choice(Answer::Iids(vec![10])),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    engine.decision().expect("lock").prompt.label.as_ref(),
                    Some(SUSPEND_LOCK_PICK.text())
                );
                assert_eq!(
                    engine.answer_choice(Answer::Iids(vec![if has_sources { 20 } else { 10 }])),
                    StepResult::Idle
                );
                let state = engine.committed();
                assert_eq!(
                    state.players[opponent].battle[0].stack().len(),
                    if has_sources { 4 } else { 1 }
                );
                assert!(state.players[opponent].trash.is_empty());
                assert!(
                    !crate::collect_modifiers(state, &registry, 10)
                        .contains(&Modifier::Restrict(Restriction::Suspend))
                );
                assert_eq!(
                    crate::collect_modifiers(state, &registry, 20)
                        .contains(&Modifier::Restrict(Restriction::Suspend)),
                    has_sources
                );
            }
        }
    }

    // [On Play]: strip the 4-stack opponent (3 bottom digivolution cards trashed), then the SAME
    // Digimon — now at 0 digivolution cards by prediction — is a legal lock target and gets the
    // can't-suspend buff.
    #[test]
    fn on_play_strips_bottom_three_then_locks_the_stripped_digimon() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT25-026".into()];
        // Opponent: a 4-card stack (3 under + top) and a bare filler (already 0 under).
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL", "T-FILL", "T-FILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack().len(),
            1,
            "the bottom 3 digivolution cards were trashed"
        );
        assert_eq!(c.players[1].trash.len(), 3);
        assert!(
            opp.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Suspend)),
            "the stripped Digimon got the can't-suspend lock"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Crescemon also strips the bottom 3
    // digivolution cards and locks the stripped Digimon.
    #[test]
    fn when_digivolving_strips_bottom_three_then_locks() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT25-026".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL", "T-FILL", "T-FILL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Iids(vec![10]),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack().len(),
            1,
            "the bottom 3 digivolution cards were trashed"
        );
        assert!(
            opp.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Suspend)),
            "the stripped Digimon got the can't-suspend lock"
        );
    }

    // A bare host can be selected for both independent parts of the effect.
    #[test]
    fn no_digivolution_cards_still_offers_trash_and_independent_lock() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT25-026".into()];
        g.players[1].battle.push(inst(10, &["T-FILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut picks = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    picks += 1;
                    let d = e.decision().expect("d");
                    assert_eq!(
                        d.prompt.label.as_ref(),
                        Some(if picks == 1 {
                            TRASH_BOTTOM_PICK.text()
                        } else {
                            SUSPEND_LOCK_PICK.text()
                        })
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(picks, 2);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(
            opp.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Suspend))
        );
        assert!(c.players[1].trash.is_empty(), "nothing was trashed");
    }

    // [Your Turn]: a RED Digimon is played → Crescemon may digivolve into the trash [Dianamon];
    // the accepting line costs 3, reduced by 2 → 1 memory paid.
    #[test]
    fn red_play_offers_trash_dianamon_digivolve() {
        let reg = Registry::new(vec![&CARD, &DIANAMON, &RED3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-026"]));
        g.players[0].hand = vec!["T-RED3".into()];
        g.players[0].trash = vec!["T-DIANA".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("T-DIANA")),
            "Crescemon digivolved into the trash Dianamon"
        );
        // 8 − 2 (red play) − (3 − 2) (reduced digivolve) = 5.
        assert_eq!(c.memory, 5, "the line cost 3 was paid at −2");
    }

    // Inherited [Your Turn] "attack target can't change": a CONTINUOUS persistent on
    // the carrier, live only on the controller's turn. The switch-refusal behaviour itself is
    // engine-tested at `sim::attack_retarget_restrictions_tests`; here we assert the box is the shared lock AND that
    // `[Your Turn]` gates it — the retired `[When Attacking]` wiring emitted the op unconditionally.
    #[test]
    fn inherited_lock_is_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // controller's (p0's) turn
        g.players[0].battle.push(inst(1, &["BT25-026", "T-FILL"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "[Your Turn] the §11-2-7-2/3 attack-target lock is live"
        );
        g.turn = 1; // opponent's turn → [Your Turn] is inactive
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "inactive on the opponent's turn"
        );
    }
}
