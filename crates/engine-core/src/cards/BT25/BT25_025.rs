//! BT25-025 Aegiochusmon: Blue（アイギオテュースモン：ブルー） — Digimon / Blue·Black / Lv.5 / DP 8000 / play 8 / Ultimate /
//!   Vaccine / [Shaman]/[Iliad]/[TS].
//! Digivolve: Blue/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Aegiomon]: Cost 3 (§2-3-1-2 bare-bracket exact
//!   name line — any level/colour).
//! [Effect]
//!   ＜Blocker＞ ＜Decode ([Aegiomon])＞
//!   [On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, if you
//!     have 3 or fewer security cards, 1 of your Digimon unsuspends.
//!   (Rule) Trait: Has [Cyborg] Type.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When your security stack is removed from, 1 of your [Shaman]
//!     trait Digimon may unsuspend.
//! [Security] (none)
//! Q6289: Security effects resolve immediately before other simultaneously triggered effects.
//!
//! References: §1-3-3, §16-12, §4-23.

use crate::cards::prelude::*;

static DEC_AEGIOMON: DecodeSpec = DecodeSpec {
    name: Some("アイギオモン"),
    ..DecodeSpec::EMPTY
};

use crate::decision::prompt::catalog::bt25_025::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt25_025::SHAMAN_UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt25_025::SHAMAN_UNSUSPEND_PICK;
use crate::decision::prompt::catalog::bt25_025::UNSUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 1＞ 1 opponent Digimon; then if your security
/// is 3 or fewer, 1 of your Digimon unsuspends (mandatory).
fn dedigivolve_then_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    else {
        return then_unsuspend_at_three(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }],
        |ctx, _applied| then_unsuspend_at_three(ctx),
    ))
}

/// "Then, if you have 3 or fewer security cards" — the controller's own count, read on the board
/// the ＜De-Digivolve＞ left (§15-8-3-7).
fn then_unsuspend_at_three(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) > 3 {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    Ok(Outcome::Sequence(
        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)?
            .map(|target| vec![Op::Unsuspend { iid: target }])
            .unwrap_or_default(),
    ))
}

/// Inherited `[All Turns][Once Per Turn]`: when YOUR security stack is removed from, 1 of your
/// [Shaman] trait Digimon may unsuspend.
fn inherited_security_removed_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "your security stack"
    }
    let filter =
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt25_025::TRAIT_EXACT_1);
    if ctx.all_digimons(filter.clone()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SHAMAN_UNSUSPEND_GATE, |ctx| {
        match ctx.pick_digimon_prompt(filter, false, &SHAMAN_UNSUSPEND_PICK)? {
            Some(target) => Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }])),
            None => Ok(Outcome::Nothing),
        }
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-025",
    name: "アイギオテュースモン：ブルー",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // §4-24: the printed Blue/Black line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Aegiomon]: Cost 3 (bare-bracket exact name).
        DigivolveReq {
            name_exact: Some("アイギオモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["サイボーグ型"],
    properties: &[
        Property::Blocker,
        Property::Decode {
            spec: &DEC_AEGIOMON,
        },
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
                "[On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, if you have 3 or fewer security cards, 1 of your Digimon unsuspends.",
                "【登場時】【進化時】相手のデジモン1体を≪退化1≫。その後、自分のセキュリティが3枚以下なら、自分のデジモン1体をアクティブにする。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化1》。之後，若我方安全區卡片在3張以下，將我方1隻數碼寶貝置為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化1》。此后，若我方持有的安防卡牌不多于3张，则将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, 1 of your [Shaman] trait Digimon may unsuspend.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、特徴「神人型」を持つ自分のデジモン1体をアクティブにできる。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，我方1隻擁有「神人型」特徵的數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以将我方1只拥有“神人型”特征的数码宝贝转换为活跃状态。",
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
                run: |ctx| dedigivolve_then_unsuspend(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve_then_unsuspend(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_security_removed_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHAMAN: CardDef = CardDef {
        number: "T-SHAMAN",
        name: "シャーマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SHAMAN],
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] trashes p0's own top security card (fires SecurityRemoved{0}).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-SECTRASH",
        name: "SecTrasher",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play] with security ≤3: de-digivolve the opponent's stack (top trashed, the under-card
    // becomes the top), then a suspended own Digimon unsuspends.
    #[test]
    fn on_play_dedigivolves_and_unsuspends_with_low_security() {
        let reg = Registry::new(vec![&CARD, &SHAMAN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 3];
        g.players[0].battle.push(inst(1, &["T-SHAMAN"], true));
        g.players[0].hand = vec!["BT25-025".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-SHAMAN"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    let d = e.decision().expect("d");
                    if d.prompt.label.as_ref() == Some(&DEDIGI_PICK) {
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![1]))
                    }
                }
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
            opp.stack_top().map(String::as_str),
            Some("T-FILL"),
            "＜De-Digivolve 1＞ trashed the top, the under-card is the new top"
        );
        assert!(
            c.players[1].trash.iter().any(|t| t == "T-SHAMAN"),
            "the old top went to the trash"
        );
        let mine = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("mine");
        assert!(
            !mine.suspended,
            "1 of your Digimon unsuspended (security ≤3)"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Aegiochusmon: Blue also
    // de-digivolves an opponent and (security ≤3) unsuspends a friendly Digimon.
    #[test]
    fn when_digivolving_dedigivolves_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &SHAMAN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 3];
        g.players[0].battle.push(inst(1, &["T-SHAMAN"], false)); // digivolve source
        g.players[0].battle.push(inst(2, &["T-SHAMAN"], true)); // suspended, unsuspend target
        g.players[0].hand = vec!["BT25-025".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-SHAMAN"], false));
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
                DecisionKind::ChooseDigimon { .. } => {
                    let d = e.decision().expect("d");
                    if d.prompt.label.as_ref() == Some(&DEDIGI_PICK) {
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
                }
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
            opp.stack_top().map(String::as_str),
            Some("T-FILL"),
            "＜De-Digivolve 1＞ trashed the top, the under-card is the new top"
        );
        let mine = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("mine");
        assert!(
            !mine.suspended,
            "1 of your Digimon unsuspended (security ≤3)"
        );
    }

    // Security ≥4 → the unsuspend clause is skipped entirely.
    #[test]
    fn no_unsuspend_with_four_security() {
        let reg = Registry::new(vec![&CARD, &SHAMAN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 4];
        g.players[0].battle.push(inst(1, &["T-SHAMAN"], true));
        g.players[0].hand = vec!["BT25-025".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-SHAMAN"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    let d = e.decision().expect("d");
                    assert_eq!(
                        d.prompt.label.as_ref(),
                        Some(DEDIGI_PICK.text()),
                        "only the de-digivolve pick — no unsuspend with 4 security"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let mine = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("mine");
        assert!(mine.suspended, "no unsuspend at 4 security");
    }

    // Inherited [All Turns][OPT] while buried: an effect trashing your own security fires the
    // box → a suspended [Shaman] Digimon may unsuspend; a second removal the same turn is
    // swallowed by the [Once Per Turn].
    #[test]
    fn inherited_unsuspends_shaman_on_security_removal_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &SHAMAN, &SEC_TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 3];
        // Aegiochusmon buried under a filler top; a suspended [Shaman] to unsuspend.
        g.players[0]
            .battle
            .push(inst(1, &["BT25-025", "T-FILL"], false));
        g.players[0].battle.push(inst(2, &["T-SHAMAN"], true));
        g.players[0].battle.push(inst(3, &["T-SECTRASH"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("shaman")
                .suspended,
            "the [Shaman] unsuspended"
        );
        // Re-suspend it, remove security again — the OPT key is spent, no prompt.
        let mut g2 = e.committed().clone();
        if let Some(i) = g2.players[0].battle.iter_mut().find(|i| i.iid == 2) {
            i.suspended = true;
        }
        let mut e = Engine::new(g2, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("[Once Per Turn] already spent — no second offer");
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("shaman")
                .suspended,
            "no second unsuspend the same turn"
        );
    }

    // "Then, if you have 3 or fewer security cards, unsuspend" is read on the board the
    // ＜De-Digivolve＞ left: the opponent stack is already one card shorter at the unsuspend pick.
    #[test]
    fn unsuspend_pick_arrives_after_the_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &SHAMAN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 3];
        g.players[0].battle.push(inst(1, &["T-SHAMAN"], true));
        g.players[0].hand = vec!["BT25-025".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-SHAMAN"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut checked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&DEDIGI_PICK) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&UNSUSPEND_PICK) => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .any(|i| i.iid == 10 && i.stack().len() == 1),
                        "the De-Digivolve already happened"
                    );
                    checked = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(checked);
        assert_eq!(r, StepResult::Idle);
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
    fn selection_b_main_and_inherited_keep_active_targets() {
        let plain = &crate::cards::card_st1_03::CARD;
        assert_eq!(
            (plain.card_type, plain.dp, plain.level),
            (CardType::Digimon, CardNumber::new(2000), CardNumber::new(3))
        );
        let registry = Registry::new(vec![&CARD, plain, &SEC_TRASHER, &FILLER]);
        for chosen in [2, 3] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(2, &[plain.number], false),
                selection_b_instance(3, &[plain.number], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[1].battle = vec![selection_b_instance(10, &[plain.number], true)];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[2, 3, 100]);
                        Answer::Iids(vec![chosen])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != 3))
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2 && !i.suspended)
            );
        }
        for chosen in [Some(2), Some(3), None] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[CARD.number, plain.number], false),
                selection_b_instance(2, &[CARD.number], false),
                selection_b_instance(3, &[CARD.number], true),
                selection_b_instance(4, &[SEC_TRASHER.number], false),
            ];
            game.players[0].security = vec![SecCard::down(FILLER.number.into()); 3];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::ActivateMain { iid: 4 },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(SHAMAN_UNSUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[2, 3]);
                        selection_b_pick(chosen)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != Some(3)))
            );
            let mut second = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::ActivateMain { iid: 4 },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(SHAMAN_UNSUSPEND_PICK.text()) {
                        second = true;
                        selection_b_pick(Some(3))
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(
                second,
                chosen.is_none(),
                "same-state activation spends OPT; declining does not"
            );
        }
    }

    #[test]
    fn formal_opponent_security_checks_trigger_inherited_shaman_choice_and_opt() {
        let registry = crate::card_registry();
        let host = &crate::cards::card_bt1_044::CARD;
        let shaman = &crate::cards::card_bt5_044::CARD;
        let attacker = &crate::cards::card_st1_03::CARD;
        let drawn = &crate::cards::card_st1_04::CARD;
        assert_eq!(
            (CARD.level, CARD.colors),
            (CardNumber::new(5), &[Color::Blue, Color::Black][..])
        );
        assert_eq!(
            (host.card_type, host.level, host.dp),
            (
                CardType::Digimon,
                CardNumber::new(6),
                CardNumber::new(11000)
            )
        );
        assert!(
            host.digivolve.iter().any(|line| line.level == Some(5)
                && line.colors == [Color::Blue]
                && line.cost == 3)
        );
        assert!(shaman.traits.contains(&crate::TypeTrait::SHAMAN));
        assert_eq!(attacker.dp, CardNumber::new(2000));
        let physical_count = |g: &Game| -> usize {
            g.players
                .iter()
                .map(|p| {
                    p.hand.len()
                        + p.deck.len()
                        + p.trash.len()
                        + p.security.len()
                        + p.battle
                            .iter()
                            .map(|i| i.stack().len() + i.links().len())
                            .sum::<usize>()
                })
                .sum()
        };
        for chosen in [Some(2), Some(3), None] {
            // The inherited source is created by an actual printed Blue Lv.5 -> Lv.6 evolution; the opponent then checks security twice.
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[CARD.number], false),
                selection_b_instance(2, &[shaman.number], false),
                selection_b_instance(3, &[shaman.number], true),
            ];
            game.players[0].hand = vec![host.number.into()];
            game.players[0].deck = vec![drawn.number.into(); 2];
            game.players[0].security = vec![SecCard::down(attacker.number.into()); 3];
            game.players[1].battle = vec![
                selection_b_instance(10, &[attacker.number], false),
                selection_b_instance(11, &[attacker.number], false),
            ];
            game.players[1].deck = vec![drawn.number.into(); 3];
            let total = physical_count(&game);
            let mut engine = Engine::new(game, &registry);
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                |d, _| selection_b_default(d),
            );
            assert_eq!(engine.game().memory, 7);
            assert!(engine.game().players[0].battle.iter().any(|i| i.iid == 1
                && i.stack() == vec![CARD.number.to_string(), host.number.to_string()]));
            assert_eq!(physical_count(engine.game()), total);
            selection_b_drive(&mut engine, &registry, Action::Pass, |d, _| {
                selection_b_default(d)
            });
            assert_eq!(engine.game().turn, 1);
            assert_eq!(engine.game().phase, Phase::Main);
            let mut offered = false;
            let first = selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 10,
                    target: crate::AttackTargetData::Player,
                },
                |d, g| {
                    if d.prompt.label.as_ref() == Some(SHAMAN_UNSUSPEND_PICK.text()) {
                        offered = true;
                        selection_b_options(d, &[2, 3]);
                        assert_eq!(
                            g.turn, 1,
                            "the security owner's inherited effect is valid on the opponent's turn"
                        );
                        assert_eq!(
                            g.players[0].security.len(),
                            2,
                            "the actual security check has removed one card before this choice"
                        );
                        assert!(
                            g.players[0]
                                .battle
                                .iter()
                                .any(|i| i.iid == 1
                                    && i.stack_top().is_some_and(|c| c == host.number))
                        );
                        assert!(
                            g.players[0]
                                .battle
                                .iter()
                                .any(|i| i.iid == 2 && !i.suspended)
                        );
                        assert!(
                            g.players[0]
                                .battle
                                .iter()
                                .any(|i| i.iid == 3 && i.suspended)
                        );
                        // The publicly checked card is held outside zones until its security battle and final move.
                        assert_eq!(physical_count(g) + 1, total);
                        selection_b_pick(chosen)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(offered);
            assert_eq!(
                first
                    .iter()
                    .flat_map(|step| step.events.iter())
                    .filter(|event| matches!(event, ClientEvent::SecurityChecked { player: 0, .. }))
                    .count(),
                1
            );
            assert_eq!(engine.game().players[0].security.len(), 2);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != Some(3)))
            );
            assert_eq!(physical_count(engine.game()), total);
            let mut second_offered = false;
            let second = selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 11,
                    target: crate::AttackTargetData::Player,
                },
                |d, g| {
                    if d.prompt.label.as_ref() == Some(SHAMAN_UNSUSPEND_PICK.text()) {
                        second_offered = true;
                        selection_b_options(d, &[2, 3]);
                        assert_eq!(g.players[0].security.len(), 1);
                        // The publicly checked card is held outside zones until its security battle and final move.
                        assert_eq!(physical_count(g) + 1, total);
                        selection_b_pick(Some(2))
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(
                second_offered,
                chosen.is_none(),
                "accepting an already-active Shaman consumes OPT; declining leaves it for the next real check"
            );
            assert_eq!(
                second
                    .iter()
                    .flat_map(|step| step.events.iter())
                    .filter(|event| matches!(event, ClientEvent::SecurityChecked { player: 0, .. }))
                    .count(),
                1
            );
            assert_eq!(engine.game().players[0].security.len(), 1);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2 && !i.suspended)
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != Some(3)))
            );
            assert_eq!(
                engine.game().players[0]
                    .trash
                    .iter()
                    .filter(|c| *c == attacker.number)
                    .count(),
                2
            );
            assert_eq!(physical_count(engine.game()), total);
        }
    }
}
