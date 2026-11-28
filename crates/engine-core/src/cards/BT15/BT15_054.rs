//! BT15-054 Rosemon (X Antibody)（ロゼモンX抗体） — Digimon / Green / Lv.6 / DP 12000 / play 13 / digivolve Green 4
//!   from Lv.5 / Mega / Data
//! Traits: Fairy / X-Antibody
//! [Special Digivolution Condition] [Digivolve] [Rosemon]: Cost 1
//! [Effect]
//!   [When Digivolving] Suspend 1 of your opponent's Digimon and 1 of their Tamers. They can't
//!     unsuspend until the end of their turn.
//!   [Opponent's Turn] [Once Per Turn] When an opponent's Digimon is played, you may suspend 1 of
//!     their Digimon.
//!   [Opponent's Turn] [Once Per Turn] When an opponent's Digimon moves from the breeding area to
//!     the battle area, if [Rosemon] or [X Antibody] is in this Digimon's digivolution cards, you
//!     may suspend 1 of their Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2538 — the [When Digivolving] effect must suspend AS MANY AS POSSIBLE: with 1 Digimon and 1
//!   Tamer you must suspend both; you can't suspend just one.
//!
//! - traits: [Fairy] + the [X Antibody] TRAIT (canonical hyphen "X-Antibody").
//!
//! References: Q1827, Q1834, §2-3-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_054::REACT_GATE;
use crate::decision::prompt::catalog::bt15_054::REACT_PICK;
use crate::decision::prompt::catalog::bt15_054::SUSPEND_DIGI;
use crate::decision::prompt::catalog::bt15_054::SUSPEND_TAMER;

/// Tamer targets have no suspension-state condition (§1-3-3).
fn opponent_tamers(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    ctx.game
        .battle(opp)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect()
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let mut targets = Vec::new();
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_DIGI)? {
        targets.push(iid);
    }
    let tamers = opponent_tamers(ctx);
    if let Some(iid) = ctx
        .pick_from_iids_prompt(tamers, 1, 1, &SUSPEND_TAMER)?
        .first()
        .cloned()
    {
        targets.push(iid);
    }
    let mut ops: Vec<Op> = Simultaneous::Suspend {
        targets: targets.clone(),
    }
    .into_ops();
    ops.extend(
        Simultaneous::Restrict {
            targets,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        }
        .into_ops(),
    );
    Ok(ops_or_nothing(ops))
}

/// The shared "you may suspend 1 of their Digimon" for both `[Opponent's Turn]` reactors.
fn may_suspend_opponent(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&REACT_GATE, |ctx| {
        let Some(t) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &REACT_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid: t }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// effect[1] `[Opponent's Turn][OPT]`: when an OPPONENT's Digimon is played → may suspend 1.
fn on_opponent_digimon_played(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        // [Opponent's Turn] + "an OPPONENT's Digimon is played".
        if player == ctx.controller || ctx.game.turn() == ctx.controller {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    may_suspend_opponent(ctx)
}

/// Whether a digivolution UNDER-card of `me` is NAMED [Rosemon] or NAMED [X Antibody]. Both brackets
/// are §2-3-1-2 exact name references: Q1827/Q1834 answer this exact idiom with "having a card with
/// [X Antibody] in its traits doesn't count", so the [X-Antibody] TRAIT is NOT a match — while
/// BT9-109, the Option literally named [X Antibody] (which carries no such trait), is.
fn x_antibody_or_rosemon_under(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::bt15_054::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt15_054::NAME_EXACT_2)
}

/// effect[2] `[Opponent's Turn][OPT]`: when an OPPONENT's Digimon moves breeding→battle, if the
/// X/Rosemon stack condition holds → may suspend 1.
fn on_opponent_moves_to_battle(ctx: &ActivationCtx) -> RunResult {
    let Event::MovedToBattle { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if owner == ctx.controller || ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if !ctx
        .self_iid
        .clone()
        .is_some_and(|me| x_antibody_or_rosemon_under(ctx, me))
    {
        return Ok(Outcome::Nothing);
    }
    may_suspend_opponent(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT15-054",
    name: "ロゼモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ロゼモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend 1 of your opponent's Digimon and 1 of their Tamers. They can't unsuspend until the end of their turn.",
                "【進化時】相手のデジモンとテイマー1体ずつをレストさせる。相手のターン終了まで、そのデジモンとテイマーはアクティブにならない。",
                "【進化時】使對方的數碼寶貝和馴獸師各1隻休息。在對方回合結束前，該數碼寶貝和馴獸師無法為活動狀態。",
                "【进化时】将对方的1只数码宝贝和1张驯兽师转换为休息状态。直到对方的回合结束为止，该数码宝贝和该驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】［ターンに1回］",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When an opponent's Digimon is played, you may suspend 1 of their Digimon.",
                "【相手のターン】［ターンに1回］相手のデジモンが登場したとき、相手のデジモン1体をレストできる。",
                "【對方回合】［每回合1次］對方數碼寶貝登場時，對方1隻數碼寶貝可以休息。",
                "【对方的回合】[每回合1次]当对方的数码宝贝登场时，可以将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】［ターンに1回］",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When an opponent's Digimon moves from the breeding area to the battle area, if [Rosemon] or [X Antibody] is in this Digimon's digivolution cards, you may suspend 1 of their Digimon.",
                "【相手のターン】［ターンに1回］相手のデジモンが育成エリアからバトルエリアに移動したとき、このデジモンの進化元に「ロゼモン」/「X抗体」があるなら、相手のデジモン1体をレストできる。",
                "【對方回合】［每回合1次］對方的數碼寶貝從育成區移動到戰鬥區時，若此數碼寶貝的進化元中有「薔薇獸」/「X抗體」，對方1隻數碼寶貝可以休息。",
                "【对方的回合】[每回合1次]当对方的数码宝贝从养成区中移动至战斗区时，若此数码宝贝的进化源中存在“蔷薇兽”/“X抗体”，则可以将对方的1只数码宝贝转换为休息状态。",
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
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_digimon_played(ctx),
            },
        ),
        Effect::new(
            When::WhenDigimonMovesToBattle,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_moves_to_battle(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTMR",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: suspend 1 opp Digimon AND 1 opp Tamer; BOTH get can't-unsuspend (the Tamer
    // target is itself suspended + restricted — the trap-note assertion).
    #[test]
    fn digivolving_suspends_and_restricts_digimon_and_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false)); // Green Lv.5 source
        g.players[0].hand = vec!["BT15-054".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // opp Digimon target
        g.players[1].battle.push(inst(11, &["T-OTMR"], false)); // opp Tamer target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let label = e.decision().expect("d").prompt.label.clone();
            r = match label {
                l if l.as_ref() == Some(&SUSPEND_DIGI) => e.answer_choice(Answer::Iids(vec![10])),
                l if l.as_ref() == Some(&SUSPEND_TAMER) => e.answer_choice(Answer::Iids(vec![11])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The Digimon: suspended + can't unsuspend.
        let d = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(d.suspended, "opp Digimon suspended");
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend))
        );
        // The Tamer: suspended + can't unsuspend (trap note — Tamers ARE valid Suspend/Restrict targets).
        let t = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert!(t.suspended, "opp Tamer suspended");
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the opp Tamer can't unsuspend"
        );
    }

    // [Opponent's Turn][OPT]: when the opponent plays a Digimon, may suspend 1 of their Digimon.
    #[test]
    fn opponent_turn_play_reactor_suspends() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -5; // p1 side
        g.next_iid = 30;
        // Rosemon X is the ACTIVE TOP (the [Opponent's Turn] reactor is a Top effect, not inherited).
        g.players[0]
            .battle
            .push(inst(1, &["T-SRC5", "BT15-054"], false)); // Rosemon X (p0)
        g.players[1].hand = vec!["T-FOE".into()]; // p1 will play a Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Rosemon's "you may suspend 1?" gate → yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Suspend the sole opponent Digimon (the just-played T-FOE, iid 30).
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(30);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // p1's just-played Digimon is suspended by Rosemon's reactor.
        assert!(
            c.players[1].battle.iter().any(|i| i.suspended),
            "the opponent's played Digimon was suspended"
        );
    }

    // The [X-Antibody] TRAIT under a name matching NEITHER bracket — what the trait reading would
    // wrongly accept.
    static SRC_XANTI: CardDef = CardDef {
        number: "T-SRCXA",
        name: "SourceXAnti",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // BT9-109's shape: an Option NAMED [X Antibody] with no [X-Antibody] trait (Q1827).
    static XAB_OPTION: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A p1 `[Main]` card that performs the breeding→battle move (the BT1-089 `Op` choke).
    static MOVE_TRIGGER: CardDef = CardDef {
        number: "T-MOVTRIG",
        name: "MoveTrigger",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveBreedingToBattle {
                            player: ctx.controller,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static MOVER: CardDef = CardDef {
        number: "T-MOVER",
        name: "Movermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // effect[2] [Opponent's Turn][OPT]: an opponent's Digimon moves breeding→battle, with a card
    // NAMED [X Antibody] under Rosemon(X) → may suspend 1 of their Digimon (§2-3-1-2, Q1827).
    #[test]
    fn opponent_moves_to_battle_reactor_suspends() {
        let reg = Registry::new(vec![&CARD, &XAB_OPTION, &MOVE_TRIGGER, &MOVER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // p1 side
        g.next_iid = 30;
        // Rosemon X on top with the [X Antibody] Option as its digivolution card (the stack condition).
        g.players[0]
            .battle
            .push(inst(1, &["T-XAB", "BT15-054"], false));
        g.players[1].battle.push(inst(2, &["T-MOVTRIG"], false));
        g.players[1].breeding.push(inst(50, &["T-MOVER"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![50])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 50)
                .is_some_and(|i| i.suspended),
            "the moved Digimon was suspended by Rosemon(X)'s reactor"
        );
    }

    // Q1827/Q1834: an under-card carrying only the [X-Antibody] TRAIT does NOT satisfy
    // "[X Antibody] is in this Digimon's digivolution cards" → effect[2] never offers the suspend.
    #[test]
    fn opponent_moves_to_battle_trait_only_under_does_not_suspend() {
        let reg = Registry::new(vec![&CARD, &SRC_XANTI, &MOVE_TRIGGER, &MOVER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 30;
        // Rosemon X over a source whose only claim is the [X-Antibody] TRAIT (name "SourceXAnti").
        g.players[0]
            .battle
            .push(inst(1, &["T-SRCXA", "BT15-054"], false));
        g.players[1].battle.push(inst(2, &["T-MOVTRIG"], false));
        g.players[1].breeding.push(inst(50, &["T-MOVER"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![50])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The move itself proves the trigger fired — only the gated suspend is missing.
        let moved = c.players[1].battle.iter().find(|i| i.iid == 50);
        assert!(moved.is_some(), "the breeding Digimon did move to battle");
        assert!(
            moved.is_some_and(|i| !i.suspended),
            "the [X-Antibody] TRAIT is not the NAME [X Antibody] → no suspend"
        );
    }

    // The special digivolve line accepts a [Rosemon]-named source for cost 1; X-Antibody trait set.
    #[test]
    fn special_digivolve_rosemon_line() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ロゼモン") && r.cost == 1)
        );
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
    }

    fn real_rosemon_game(controller: Pid, digimon_suspended: bool, tamer_suspended: bool) -> Game {
        let mut g = Game::new();
        g.turn = controller;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = if controller == 0 { 8 } else { -8 };
        g.next_iid = 30;
        for p in &mut g.players {
            p.deck = vec!["ST1-02".into(); 8];
        }
        g.players[controller]
            .battle
            .push(inst(1, &["BT14-052"], false));
        g.players[controller].hand = vec!["BT15-054".into()];
        g.players[1 - controller]
            .battle
            .push(inst(10, &["ST1-03"], digimon_suspended));
        g.players[1 - controller]
            .battle
            .push(inst(11, &["BT1-085"], tamer_suspended));
        g
    }

    fn evolve_real_rosemon(engine: &mut Engine<'_>) {
        let player = engine.committed().turn;
        let mut result = engine.act(Action::Digivolve {
            player,
            hand_idx: 0,
            target: 1,
        });
        for _ in 0..10 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let question = engine.decision().expect("evolution decision");
            let answer = match question.prompt.label.as_ref() {
                Some(label) if label == &*SUSPEND_DIGI => Answer::Iids(vec![10]),
                Some(label) if label == &*SUSPEND_TAMER => Answer::Iids(vec![11]),
                label => panic!("unexpected evolution decision: {label:?}"),
            };
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
    }

    #[test]
    fn already_suspended_real_targets_stay_locked_through_their_turn() {
        let reg = crate::card_registry();
        for controller in 0..2 {
            let mut engine = Engine::new(real_rosemon_game(controller, true, true), &reg);
            evolve_real_rosemon(&mut engine);
            assert_eq!(
                engine.committed().memory.abs(),
                4,
                "normal evolution costs four"
            );
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            let opponent = 1 - controller;
            assert_eq!(engine.committed().turn, opponent);
            for iid in [10, 11] {
                let target = engine.committed().players[opponent]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid)
                    .unwrap();
                assert!(
                    target.suspended,
                    "seat {controller}: already-suspended target {iid} must skip its unsuspend phase"
                );
            }
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert_eq!(engine.committed().turn, controller);
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert_eq!(engine.committed().turn, opponent);
            assert!(
                engine.committed().players[opponent]
                    .battle
                    .iter()
                    .all(|i| !i.suspended),
                "the restriction expires after the affected opponent turn"
            );
        }
    }

    #[test]
    fn real_evolution_selects_resting_targets_even_with_active_alternatives() {
        let reg = crate::card_registry();
        for controller in 0..2 {
            let mut g = real_rosemon_game(controller, true, true);
            g.players[1 - controller]
                .battle
                .push(inst(12, &["ST1-03"], false));
            g.players[1 - controller]
                .battle
                .push(inst(13, &["BT1-085"], false));
            let mut engine = Engine::new(g, &reg);
            evolve_real_rosemon(&mut engine);
            let opponent = &engine.committed().players[1 - controller];
            assert!(
                opponent
                    .battle
                    .iter()
                    .filter(|i| [10, 11].contains(&i.iid))
                    .all(|i| i.suspended)
            );
            assert!(
                opponent
                    .battle
                    .iter()
                    .filter(|i| [12, 13].contains(&i.iid))
                    .all(|i| !i.suspended)
            );
        }
    }

    #[test]
    fn real_evolution_suspends_mixed_states_without_repeating_transitions() {
        let reg = crate::card_registry();
        for controller in 0..2 {
            for (digimon, tamer) in [(false, false), (false, true), (true, false), (true, true)] {
                let mut engine = Engine::new(real_rosemon_game(controller, digimon, tamer), &reg);
                evolve_real_rosemon(&mut engine);
                assert!(
                    engine.committed().players[1 - controller]
                        .battle
                        .iter()
                        .all(|i| i.suspended)
                );
                let rotated = engine
                    .events()
                    .iter()
                    .filter(|event| {
                        matches!(
                            event,
                            crate::ClientEvent::SuspendChanged {
                                suspended: true,
                                ..
                            }
                        )
                    })
                    .count();
                assert_eq!(rotated, usize::from(!digimon) + usize::from(!tamer));
            }
        }
    }

    #[test]
    fn real_immune_targets_ignore_the_lock_before_and_after_suspension() {
        let reg = crate::card_registry();
        for controller in 0..2 {
            for initially_suspended in [false, true] {
                let mut g = real_rosemon_game(controller, initially_suspended, true);
                g.players[1 - controller].battle[0] = inst(10, &["BT15-049"], initially_suspended);
                let mut engine = Engine::new(g, &reg);
                evolve_real_rosemon(&mut engine);
                assert!(engine.committed().players[1 - controller].battle[0].suspended);
                assert_eq!(engine.act(Action::Pass), StepResult::Idle);
                let opponent = &engine.committed().players[1 - controller];
                assert!(
                    !opponent.battle[0].suspended,
                    "suspended immunity rejects the independent lock"
                );
                assert!(
                    opponent.battle[1].suspended,
                    "the Tamer still receives its own restriction"
                );
            }
        }
    }

    #[test]
    fn real_evolution_processes_the_remaining_kind_when_one_is_missing() {
        let reg = crate::card_registry();
        for controller in 0..2 {
            for missing in [10, 11] {
                let mut g = real_rosemon_game(controller, true, true);
                g.players[1 - controller]
                    .battle
                    .retain(|i| i.iid != missing);
                let mut engine = Engine::new(g, &reg);
                evolve_real_rosemon(&mut engine);
                assert_eq!(engine.act(Action::Pass), StepResult::Idle);
                assert!(engine.committed().players[1 - controller].battle[0].suspended);
            }
        }
    }

    #[test]
    fn real_optional_reactor_can_choose_a_resting_target_and_uses_its_quota() {
        use crate::card_deadline_test_support::{act, answer};
        let registry = crate::card_registry();
        for controller in 0..2 {
            let opponent = 1 - controller;
            let mut game = real_rosemon_game(controller, true, true);
            game.turn = opponent;
            game.memory = if opponent == 0 { 8 } else { -8 };
            game.players[controller].battle[0] = inst(1, &["BT14-052", "BT15-054"], false);
            game.players[controller].hand.clear();
            game.players[opponent].hand = vec!["ST1-03".into(); 2];
            let mut engine = Engine::new(game, &registry);
            let play = Action::PlayFromHand {
                player: opponent,
                idx: 0,
            };
            assert_eq!(
                act(&mut engine, &registry, play.clone()),
                StepResult::AwaitDecision
            );
            assert_eq!(
                answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(engine.events().iter().all(|event| !matches!(
                event,
                crate::ClientEvent::SuspendChanged {
                    suspended: true,
                    ..
                }
            )));
            assert_eq!(
                act(&mut engine, &registry, play),
                StepResult::Idle,
                "accepting a no-op target still uses that printed once-per-turn effect"
            );
        }
    }
}
