//! Effect-display coverage + serial-gate futility:
//! * the single-candidate §16 prevent gates carry the undone-immediately mark on their
//!   `DecisionPrompt` (a DpZero-caused prevent leaves DP ≤ 0 — the §17 re-check deletes
//!   right after), so the UI can warn outside the reaction menu too;
//! * the ops-only self observers and the turn/phase-boundary `When`s map to their own
//!   `EffectTiming`s (they used to resolve to `None` — no timing chip, no effect text).

use crate::*;

const fn dgm(number: &'static str, level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    }
}

fn inst(iid: Iid, cards: &[&str], buffs: Vec<Buff>) -> Instance {
    Instance {
        iid,
        stack: cards
            .iter()
            .map(|c| StackCard::up((c.to_string()).into()))
            .collect(),
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs,
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

/// A vanilla under-card / filler play.
static UND: CardDef = dgm("T-UND", 3, 2000);

/// The leaver: a ＜Fragment≪1≫＞ carrier (the Machinedramon-ACE shape from the field
/// report — the ONLY reaction on board, so the serial gate asks, not the menu).
static FRAG: CardDef = CardDef {
    properties: &[Property::Fragment { count: 1 }],
    ..dgm("T-FRAG", 4, 3000)
};

/// The opponent's removal: `[On Play]` delete the fixed instance 20.
static KILL: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(20),
                }]))
            },
        },
    )],
    ..dgm("T-KIL", 3, 2000)
};

fn reg() -> Registry {
    Registry::new(vec![&UND, &FRAG, &KILL])
}

/// p0 mid-Main about to play `hand`; p1 defends `p1_battle` with a 2-card deck.
fn game(hand: Vec<CardId>, p1_battle: Vec<Instance>) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].hand = (hand).into_iter().map(Into::into).collect();
    g.players[1].battle = p1_battle;
    g.players[1].deck = vec!["T-UND".into(), "T-UND".into()];
    g
}

// A §17 DpZero deletion with ＜Fragment＞ as the ONLY reaction takes the serial yes/no
// gate — and that gate's prompt is marked as one the next rule check undoes (preventing cannot
// lift DP above 0; the re-check deletes again). Revert the serial-path `keyword_futile`
// threading → the prompt carries no warning → fails.
//
// Changed only the carrier: `prompt.futile` became a `NoEffect(UndoneImmediately)`
// entry in `prompt.warnings`, with `option: None` because a yes/no has no option list to index.
// The single-candidate gate and the menu now say the same thing the same way.
#[test]
fn serial_fragment_gate_flags_futile_under_dpzero() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-UND".into()],
            vec![inst(
                20,
                &["T-UND", "T-UND", "T-FRAG"],
                vec![Buff::rule(
                    BuffKind::Dp(-3000),
                    crate::DurationData::Permanent,
                )],
            )],
        ),
        &r,
    );
    // Any play settles the board — the §17 sweep sees the 0-DP carrier.
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("decision");
    assert!(
        matches!(
            d.kind,
            DecisionKind::ChooseCards {
                min: 1,
                max: 1,
                allow_none: true,
                ..
            }
        ),
        "single candidate ⇒ the serial gate, not a menu (got {:?})",
        d.kind
    );
    assert!(
        d.prompt.warnings.iter().any(|w| w.option.is_none()
            && w.kind == WarningKind::NoEffect(NoEffectReason::UndoneImmediately)),
        "a DpZero-caused Fragment gate must warn it cannot save the Digimon"
    );
}

// The same single-candidate gate under a plain effect deletion is NOT futile —
// preventing an effect deletion actually saves the Digimon.
#[test]
fn serial_fragment_gate_not_futile_for_effect_deletion() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KIL".into()],
            vec![inst(20, &["T-UND", "T-FRAG"], vec![])],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("decision");
    assert!(matches!(
        d.kind,
        DecisionKind::ChooseCards {
            min: 1,
            max: 1,
            allow_none: true,
            ..
        }
    ));
    assert!(
        d.prompt.warnings.is_empty(),
        "an effect-deletion prevent is a real save — never marked"
    );
    // Paying it must actually prevent (the flag is display-only).
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 20));
}

// The observer / turn-boundary `When`s carry their own coarse timing (they used to map
// to `None`, leaving the log line without a chip and without an effect-text detail).
#[test]
fn observer_and_turn_boundary_whens_map_to_timings() {
    use EffectTiming as T;
    let cases = [
        (When::WouldLeaveSelf, T::AllTurns),
        (When::WouldBeDeletedSelf, T::AllTurns),
        (When::AnyLeftBattle, T::AllTurns),
        (When::StartOf(Phase::Unsuspend), T::StartOfYourTurn),
        (When::StartOf(Phase::Main), T::StartOfYourMain),
        (When::StartOfOpponentTurn, T::StartOfOpponentTurn),
        (When::StartOfOpponentMainPhase, T::StartOfOpponentMain),
        (When::EndOfTurn, T::EndOfYourTurn),
        (When::EndOfOpponentTurn, T::EndOfOpponentTurn),
        (When::EndOfAttack, T::EndOfAttack),
    ];
    for (when, want) in cases {
        assert_eq!(
            EffectTiming::from_when(when),
            Some(want),
            "{when:?} must map to {want:?}"
        );
    }
    // The prevent-capable family keeps its label — the observers must not have joined it.
    assert_eq!(
        EffectTiming::from_when(When::WouldBeDeleted),
        Some(T::Prevent)
    );
}
