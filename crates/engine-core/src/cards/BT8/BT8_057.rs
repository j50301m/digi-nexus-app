//! BT8-057 Shivamon（シーヴァモン） — Green Digimon, Lv.6, DP 12000, play cost 12, Mega, [Insectoid], Data.
//! Digivolve: Green Lv.5: Cost 4.
//! Effect: [Opponent's Turn] While all of your Digimon are suspended, your opponent can't use Option
//!         cards.
//!         [Your Turn] When this Digimon becomes unsuspended during your unsuspend phase, trash the
//!         top card of your opponent's security stack.
//! Inherited: (none)
//! Security: (none)
//!
//! Q1737: the restriction does not stop Delay or Security effects of Option cards.

use crate::cards::prelude::*;

/// "While all of your Digimon are suspended" — over the holder's (`controller`) battle-area FIELD
/// Digimon: there must be ≥1 and every one is suspended. (A board with no Digimon does NOT satisfy
/// "all your Digimon are suspended": the printed condition needs ≥1 — Shivamon itself is one of them.)
fn all_your_digimon_suspended(pctx: &PersistentCtx) -> bool {
    let digimon: Vec<CardInstanceRead> = pctx
        .game
        .battle(pctx.controller)
        .filter(|inst| {
            top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
        })
        .collect();
    !digimon.is_empty() && digimon.iter().all(|inst| inst.suspended())
}

fn on_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[Your Turn] … during your unsuspend phase" — your turn AND the unsuspend phase.
    if ctx.game.turn() != ctx.controller || ctx.game.phase() != Phase::Unsuspend {
        return Ok(Outcome::Nothing);
    }
    // "When THIS Digimon becomes unsuspended" — the broadcast event must be this carrier.
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    // "trash the top card of your opponent's security stack."
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-057",
    name: "シーヴァモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::OpponentTurn,
        lock: RuleLock::OpponentUseOption,
        condition: Some(all_your_digimon_suspended),
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this Digimon becomes unsuspended during your unsuspend phase, trash the top card of your opponent's security stack.",
            "【自分のターン】このデジモンがアクティブフェイズでアクティブになったとき、相手のセキュリティを上から1枚破棄する。",
            "【我方回合】此數碼寶貝在活動階段為活動狀態時，從對方安全區最上面廢除1張卡片。",
            "【我方的回合】当此数码宝贝在激活阶段中转换为活跃状态时，丢弃对方安防区最上方的1张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnsuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_unsuspend(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A simple red Option whose `[Main]` gains 2 memory (the use canary).
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A red Digimon to satisfy the §4-22 colour requirement of OPT (so the use is otherwise legal).
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Opponent's Turn] + all of Shivamon's controller's Digimon suspended → the turn player can't
    // USE an Option (it isn't offered AND a direct submit no-ops).
    #[test]
    fn use_option_locked_when_all_suspended_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &OPT, &RED]);
        let mut g = Game::new();
        g.turn = 0; // p0 is the turn player (the one trying to use the Option)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-RED"], false)); // p0's §4-22 red source
        g.players[0].hand = vec!["T-OPT".into()];
        // p1 (the NON-turn player) controls Shivamon, suspended (and it is p1's ONLY Digimon).
        g.players[1].battle.push(inst(2, &["BT8-057"], true));
        // legal_actions must NOT offer p0's UseOption.
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal.iter().any(|a| matches!(a, Action::UseOption { .. })),
            "the lock removes the turn player's UseOption: {legal:?}"
        );
        // A directly-submitted UseOption is a no-op (defense-in-depth).
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, before, "the locked use gained no memory");
        assert_eq!(
            c.players[0].hand,
            vec!["T-OPT".to_string()],
            "the Option stayed"
        );
    }

    // Same board but Shivamon is UNSUSPENDED → "all your Digimon are suspended" fails, so the lock is
    // off and the turn player can use the Option normally.
    #[test]
    fn use_option_allowed_when_shivamon_unsuspended() {
        let reg = Registry::new(vec![&CARD, &OPT, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-RED"], false));
        g.players[0].hand = vec!["T-OPT".into()];
        g.players[1].battle.push(inst(2, &["BT8-057"], false)); // Shivamon UNSUSPENDED → condition off
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.iter().any(|a| matches!(a, Action::UseOption { .. })),
            "lock off (not all suspended) → the use is offered"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 5 - 1 + 2, "paid 1, gained 2");
    }

    // The lock is [Opponent's Turn]: on Shivamon's CONTROLLER's own turn it is dormant even with all
    // their Digimon suspended, so that controller can use Options.
    #[test]
    fn lock_dormant_on_controllers_own_turn() {
        let reg = Registry::new(vec![&CARD, &OPT, &RED]);
        let mut g = Game::new();
        g.turn = 1; // p1 (Shivamon's controller) is the turn player → [Opponent's Turn] dormant
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // p0-signed: 5 on p1's side
        g.players[1].battle.push(inst(2, &["BT8-057"], true)); // suspended, but it's p1's own turn
        g.players[1].battle.push(inst(3, &["T-RED"], true)); // p1's §4-22 red source (also suspended)
        g.players[1].hand = vec!["T-OPT".into()];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal
                .iter()
                .any(|a| matches!(a, Action::UseOption { player: 1, .. })),
            "on the controller's own turn the [Opponent's Turn] lock is dormant"
        );
    }

    // [Your Turn] box2: Shivamon (suspended) unsuspends at its controller's turn start → trash the top
    // of the opponent's security stack.
    #[test]
    fn unsuspend_at_turn_start_trashes_opponent_security_top() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn ending; Pass hands over to p0 whose unsuspend phase runs
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT8-057"], true)); // suspended → unsuspends at p0 turn start
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(2, &["T-FILL"], false));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()]; // opponent (p1) security: 2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // end p1's turn → p0's unsuspend phase
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // decline any breeding/other prompt
        }
        let c = e.committed();
        assert_eq!(c.turn, 0, "it is now p0's turn");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's (p1) security top was trashed on Shivamon's unsuspend"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "Shivamon controller's own security untouched"
        );
    }

    // The box2 trigger does NOT fire from an arbitrary (non-unsuspend-phase) `Op::Unsuspend`: a
    // mid-Main re-unsuspend isn't "during your unsuspend phase".
    #[test]
    fn no_trash_when_unsuspended_outside_unsuspend_phase() {
        // An Option whose [Main] unsuspends a chosen Digimon (mid-Main, not the unsuspend phase).
        static UNSUSPENDER: CardDef = CardDef {
            number: "T-UNS",
            name: "Unsmon",
            card_type: CardType::Option,
            colors: &[Color::Green],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let t = ctx.pick_digimon(crate::FilterData::any_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &UNSUSPENDER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main; // NOT the unsuspend phase
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT8-057"], true)); // suspended Shivamon
        g.players[0].hand = vec!["T-UNS".into()];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // unsuspend Shivamon mid-Main
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "a mid-Main unsuspend is NOT 'during your unsuspend phase' → no security trash"
        );
    }
}
