//! Why a §15-8-5 "would trash digivolution cards" REDIRECT does not chain.
//!
//! BT10-084 Tactimon answers "an effect would trash one of your other Digimon's digivolution
//! cards" by trashing its OWN instead. That payment is itself a trash of digivolution cards, so
//! for a while it re-opened the same window on the next responder and the nesting was native
//! recursion. With two Tactimon whose only digivolution card is a BT9-109 [X Antibody] — which
//! bars an effect from trashing it, so neither pile ever shrinks — the pair handed the trash back
//! and forth for as long as their controller kept saying yes.
//!
//! §18-2-4 says it never should have: "overwrite processing for immediate-type effects can't be
//! interrupted". Once the replacement is chosen it is carried out to the end, and no second
//! immediate-type window opens inside it. Q2002/Q2004 fix what that leaves: the replacement stands
//! even when the responder's own pile gives up nothing (requested = N, actual = 0), and the second
//! responder is never asked.
//!
//! So the board below is not a chain any more — it is one redirect that pays nothing — and
//! `MAX_REDIRECT_STEPS` is a fail-safe no board reaches.

use crate::*;

/// p1's `[Main]` source, and the victim whose digivolution card it reaches for.
const TRASHER: Iid = 20;
const VICTIM: Iid = 3;

/// p1's effect source: one `[Main]` box that trashes the bottom digivolution card of p0's third
/// Digimon — the op the redirect window opens on.
static TRASHER_CARD: CardDef = CardDef {
    number: "T-TRASH",
    name: "Trashmon",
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
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashBottomDigivolution {
                        iid: _ctx.game.test_reference(VICTIM),
                        count: Declared::Fixed(1),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// A plain Digimon — the victim's top card, and (buried) the one digivolution card a legitimate
/// redirect can actually take.
static PLAIN: CardDef = CardDef {
    number: "T-PLAIN",
    name: "Plainmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

fn registry() -> Registry {
    Registry::new(vec![
        &TRASHER_CARD,
        &PLAIN,
        crate::cards::card("BT10-084").expect("BT10-084 registered"),
        crate::cards::card("BT9-109").expect("BT9-109 registered"),
    ])
}

fn inst(iid: Iid, stack: &[&str]) -> Instance {
    Instance::new(iid, stack.iter().map(|c| c.to_string()).collect())
}

/// p1's main phase. p0 holds the Tactimon (their `[Opponent's Turn]` box is live) plus the third
/// Digimon whose digivolution card p1 reaches for; p1 holds the effect source.
fn board(tactimon: &[Instance]) -> Game {
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = -5;
    g.next_iid = 60;
    g.players[0].deck = vec!["T-PLAIN".into(); 6];
    g.players[1].deck = vec!["T-PLAIN".into(); 6];
    g.players[0].battle.extend(tactimon.iter().cloned());
    g.players[0]
        .battle
        .push(inst(VICTIM, &["T-PLAIN", "T-PLAIN"]));
    g.players[1].battle.push(inst(TRASHER, &["T-TRASH"]));
    g
}

/// Run p1's `[Main]`, saying yes to every redirect and taking the first option of every reaction
/// menu, until the engine settles or `cap` answers have been given. Returns the outcome and how
/// many answers it took.
fn say_yes_until_it_settles(e: &mut Engine, cap: usize) -> (StepResult, usize) {
    let mut answers = 0;
    let mut result = e.act(Action::ActivateMain { iid: TRASHER });
    while result == StepResult::AwaitDecision && answers < cap {
        let answer = match e.decision().map(|d| d.kind.selection_kind().clone()) {
            Some(DecisionKind::YesNo) => Answer::Bool(true),
            Some(DecisionKind::ChooseReaction { .. }) => Answer::Number(0),
            other => panic!("unexpected decision: {other:?}"),
        };
        result = e.answer_choice(answer);
        answers += 1;
    }
    (result, answers)
}

/// Two Tactimon whose only digivolution card is the [X Antibody] that bars its own trashing.
/// Every redirect trashes nothing, so neither pile ever shrinks and the pair can trade the
/// trash forever.
fn guarded_pair() -> Vec<Instance> {
    vec![
        inst(1, &["BT9-109", "BT10-084"]),
        inst(2, &["BT9-109", "BT10-084"]),
    ]
}

// §18-2-4: the replacement is carried out without another replacement window opening inside it.
// Both Tactimon are live responders, so the engine offers the menu once; the one that takes it
// pays nothing (its pile is wholly guarded, Q2002), the other is never asked, and the action
// settles at a single redirect.
//
// REVERT-PROOF: drop the `overwrite_processing` short-circuit in `Sim::settle_redirect` and this
// test stops settling — the two Tactimon trade the trash until `MAX_REDIRECT_STEPS` abandons the
// action, so `say_yes_until_it_settles` returns `Failed(RedirectChainTooLong { .. })`.
#[test]
fn an_overwrite_processing_opens_no_second_redirect_window() {
    let reg = registry();
    let before = board(&guarded_pair());
    let mut e = Engine::new(before.clone(), &reg);
    let (result, answers) = say_yes_until_it_settles(&mut e, 64);
    assert_eq!(result, StepResult::Idle, "took {answers} answers");
    assert_eq!(
        answers, 1,
        "one question — which responder replaces — and nothing after it"
    );
    // Nothing moved: the guard held the responder's only card, and the victim's card stayed
    // because the trash was replaced rather than performed.
    let after = e.committed();
    for want in &before.players[0].battle {
        assert_eq!(
            after.players[0]
                .battle
                .iter()
                .find(|x| x.iid == want.iid)
                .map(|x| x.stack()),
            Some(want.stack()),
            "instance {} kept every card",
            want.iid
        );
    }
    // The replacement was taken (§15-8-5 records it against the card the op named), and the
    // guard refused the payment on the responder's own stack.
    assert!(
        e.refusals()
            .contains(&Refusal::new(Some(VICTIM), FailReason::Prevented)),
        "the original trash was replaced: {:?}",
        e.refusals()
    );
}

// The control: one Tactimon with a pile that CAN pay resolves in a single redirect. Without it a
// redirect window that never opened at all would pass the test above.
#[test]
fn a_single_legitimate_redirect_still_resolves() {
    let reg = registry();
    let before = board(&[inst(1, &["T-PLAIN", "BT10-084"])]);
    let mut e = Engine::new(before, &reg);
    let (result, answers) = say_yes_until_it_settles(&mut e, 64);
    assert_eq!(result, StepResult::Idle, "took {answers} answers");
    let after = e.committed();
    let tactimon = after.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("the responder is still on the field");
    assert_eq!(
        tactimon.stack(),
        vec!["BT10-084".to_string()],
        "the redirect took the responder's own digivolution card"
    );
    let victim = after.players[0]
        .battle
        .iter()
        .find(|i| i.iid == VICTIM)
        .expect("the victim is still on the field");
    assert_eq!(
        victim.stack().len(),
        2,
        "the trash moved, so the named card stayed"
    );
}
