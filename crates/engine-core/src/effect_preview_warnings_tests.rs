//! Trap-choice warnings — `Engine::probe_choice_warnings` predicts the display-only
//! consequences of answering the open decision each way on a throwaway clone: a legal
//! but self-destructive choice (self-delete, plays-straight-into-the-trash) must carry
//! a warning, and a prediction that would leak hidden information must be suppressed.

use crate::*;

static PICK_PROMPT: PromptRef = PromptRef::new("pick", "pick", "pick", "pick");
static GATE_PROMPT: PromptRef = PromptRef::new("gate", "gate", "gate", "gate");

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g
}

// ── the real-card self-delete trap (the user's HiAndromon report) ────────────

// The user-reported trap: HiAndromon over Megadramon, ALONE on the field — Megadramon's
// inherited [End of Attack] "by unsuspending this Digimon, delete 1 of your Digimon with
// the lowest play cost" can only delete the stack ITSELF. The activation gate must warn.
// Revert the probe (return no warnings) → this fails.
#[test]
fn lone_hiandromon_end_of_attack_gate_warns_source_leaves() {
    let reg = card_registry();
    let mut g = main_game();
    let mut host = on_field(1, "EX12-064");
    host.stack_mut()
        .push(StackCard::up(("EX12-058".to_string()).into())); // HiAndromon top, Megadramon underneath
    g.players[0].battle.push(host);
    // Empty own deck: the top card's [When Attacking] reveal has no candidates and its
    // dead run is gate-suppressed, so the attack glides to the inherited end-of-attack gate.
    g.players[0].deck.clear();
    // One vanilla security card so the attack has a §13 check but the game doesn't end.
    g.players[1].security = vec![SecCard::down(("ST1-03".to_string()).into())];
    g.ensure_next_iid(2);
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the end-of-attack gate must pause"
    );
    for _ in 0..8 {
        if !matches!(
            e.decision().map(|d| &d.kind),
            Some(DecisionKind::ChoosePendingEffect { .. })
        ) {
            break;
        }
        r = e.answer_choice(Answer::Number(0));
    }
    assert_eq!(r, StepResult::AwaitDecision);
    let d = e.decision().expect("gate decision");
    assert!(
        matches!(d.kind.selection_kind(), DecisionKind::Confirm),
        "got {:?}",
        d.kind
    );
    let warns = e.probe_choice_warnings();
    assert!(
        warns.iter().any(|w| w.kind == WarningKind::SourceLeaves
            && w.option.is_none()
            && w.card.as_deref() == Some("EX12-058")),
        "the lone HiAndromon's gate must warn it deletes itself; got {warns:?}"
    );
}

// ── the plays-straight-into-the-trash trap (the user's Kapurimon report shape) ──

// A Digimon with NO DP dies to the §17 rule check the moment it enters the battle area.
static NODP: CardDef = CardDef {
    number: "NODP",
    name: "NODP",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};

static VANILLA: CardDef = CardDef {
    number: "VAN",
    name: "VAN",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};

// [Main] pick 1 card from your hand and play it for free — the option pointing at the
// DP-less card must warn EnteredDies, the healthy one must not.
static HAND_PLAYER: CardDef = CardDef {
    number: "HPL",
    name: "HPL",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let hand = ctx.game.own_hand().to_vec();
                let pick = ctx.pick_from_cards_prompt(hand, 1, 1, &PICK_PROMPT)?;
                let Some(&index) = pick.first() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayCardFromZone {
                        payment: Payment::WithoutPaying,
                        player: ctx.controller,
                        zone: Zone::Hand,
                        index,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn dp_less_play_option_warns_entered_dies() {
    let reg = Registry::new(vec![&HAND_PLAYER, &NODP, &VANILLA]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "HPL"));
    g.players[0].hand = vec![("VAN".to_string()).into(), ("NODP".to_string()).into()];
    g.ensure_next_iid(2);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(r, StepResult::AwaitDecision, "the hand pick must pause");
    let d = e.decision().expect("pick decision");
    let options = match d.kind.selection_kind() {
        DecisionKind::ChooseCards { options, .. } => options.clone(),
        other => panic!("expected ChooseCards, got {other:?}"),
    };
    assert_eq!(options, vec!["VAN".to_string(), "NODP".to_string()]);
    let warns = e.probe_choice_warnings();
    assert!(
        warns.iter().any(|w| w.kind == WarningKind::EnteredDies
            && w.option == Some(1)
            && w.card.as_deref() == Some("NODP")),
        "picking the DP-less card must warn it dies on entry; got {warns:?}"
    );
    assert!(
        !warns.iter().any(|w| w.option == Some(0)),
        "the healthy play must NOT warn; got {warns:?}"
    );
}

// ── hidden-information suppression ───────────────────────────────────────────

// [Main] gate: yes ⇒ reveal the top deck card (to the bottom) AND delete this Digimon.
// Without suppression the gate would warn SourceLeaves — but the probe's run REVEALS a
// hidden card, so showing/withholding the warning would leak deck contents. It must stay
// silent. Revert the Revealed/SecurityChecked suppression in the probe → this fails.
static REVEAL_SELFDEL: CardDef = CardDef {
    number: "RSD",
    name: "RSD",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.pick_yesno_prompt(&GATE_PROMPT)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::reveal(
                    ctx.controller,
                    1,
                    RevealRemainder::DeckBottom,
                    move |_ctx, batch| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::RouteRevealed {
                                batch,
                                routes: vec![],
                                rest: RevealRemainder::DeckBottom,
                            },
                            crate::OpData::Delete { iid: me },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn reveal_dependent_probe_suppresses_all_warnings() {
    let reg = Registry::new(vec![&REVEAL_SELFDEL, &VANILLA]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "RSD"));
    g.players[0].deck = vec![("VAN".to_string()).into()];
    g.ensure_next_iid(2);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(r, StepResult::AwaitDecision, "the gate must pause");
    let warns = e.probe_choice_warnings();
    assert!(
        warns.is_empty(),
        "a reveal-dependent prediction must be suppressed entirely; got {warns:?}"
    );
}
