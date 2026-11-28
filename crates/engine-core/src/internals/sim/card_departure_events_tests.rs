//! Every `Moved { from: BattleArea }` names the instance the cards left.
//!
//! The battle area is the one zone with no single position, so a client that is only told
//! "player 0 moved a card off the battle area" has nothing to animate from — the card vanishes.
//! `from_iid` is the take-off point. Each test drives the REAL op through `Sim` and reads the
//! emitted event; a DECOY Digimon shares the board in every case, so an id that is merely
//! plausible (the first instance, a hardcoded one) fails rather than passing by luck.

use crate::*;

const DECOY: Iid = 1; // always on the board, never the one acted on
const ACTOR: Iid = 2; // the instance the cards actually leave

const fn dgm(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    }
}

static TOP: CardDef = dgm("T363TOP");
static UNDER: CardDef = dgm("T363UND");
static TOKEN_TOP: CardDef = CardDef {
    token: true,
    ..dgm("T363TOK")
};

fn inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards
            .iter()
            .map(|c| StackCard::up((c.to_string()).into()))
            .collect(),
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

/// A board with the decoy and `ACTOR`, both two-card stacks (every op under test needs an
/// under-card), plus a registry that knows the two faces so nothing routes as a token.
fn board() -> (Game, Registry) {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.players[0]
        .battle
        .push(inst(DECOY, &["T363UND", "T363TOP"]));
    g.players[0]
        .battle
        .push(inst(ACTOR, &["T363UND", "T363TOP"]));
    (g, Registry::new(vec![&TOP, &UNDER]))
}

fn events_of(g: &mut Game, reg: &Registry, ops: Vec<Op>) -> Vec<ClientEvent> {
    let mut sim = crate::sim::Sim::new(g, reg, &[]);
    sim.apply_sequence(ops, None, 0, 0).expect("no pause");
    sim.take_events().to_vec()
}

/// The one `Moved` that left the battle area, or `None` if the op emitted no such fact.
fn shed(evs: &[ClientEvent]) -> Option<(Zone, Option<Iid>)> {
    evs.iter().find_map(|e| match e {
        ClientEvent::Moved {
            from: Zone::BattleArea,
            to,
            from_iid,
            ..
        } => Some((*to, *from_iid)),
        _ => None,
    })
}

/// Every op that sheds a card off a battle-area instance, and where the card goes. Revert any one
/// `from_iid: Some(…)` to `None` in `ops.rs` and the matching row fails.
#[test]
fn every_op_that_sheds_a_card_names_the_instance_it_left() {
    let cases: Vec<(&str, Op, Zone)> = vec![
        (
            "top card placed face down on security (BT9-044 prevent cost)",
            crate::OpData::PlaceTopOfThisOnSecurityFacedown { iid: ACTOR },
            Zone::Security,
        ),
        (
            "top card onto the security stack (BT17-098 ＜Delay＞)",
            crate::OpData::TopCardToSecurity { iid: ACTOR },
            Zone::Security,
        ),
        (
            "top card returned to hand (BT13-107)",
            crate::OpData::ReturnTopOfStackToHand { iid: ACTOR },
            Zone::Hand,
        ),
        (
            "digivolution card returned to hand (chosen card)",
            crate::OpData::ReturnDigivolutionCardToHand {
                card: crate::SelectedUnderCardData::test_selected(ACTOR, 0),
                to_deck_bottom: false,
            },
            Zone::Hand,
        ),
        (
            "digivolution card returned to the deck bottom (BT8-112)",
            crate::OpData::ReturnDigivolutionCardToHand {
                card: crate::SelectedUnderCardData::test_selected(ACTOR, 0),
                to_deck_bottom: true,
            },
            Zone::DeckBottom,
        ),
        (
            "digivolution card placed on security (BT18-042/102)",
            {
                let card = crate::SelectedUnderCardData::test_selected(ACTOR, 0);
                crate::OpData::Simultaneous(
                    crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                        order: PlacementOrder::Choose,
                        host: card.host(),
                        cards: vec![card],
                        bottom: true,
                    },
                )
            },
            Zone::Security,
        ),
        (
            "digivolution cards returned to the deck bottom in bulk (BT9-111)",
            crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                order: PlacementOrder::Choose,
                host: ACTOR,
                cards: crate::UnderCardSetData::Chosen(
                    vec![0]
                        .into_iter()
                        .map(|position| {
                            crate::SelectedUnderCardData::test_selected(ACTOR, position)
                        })
                        .collect(),
                ),
            },
            Zone::DeckBottom,
        ),
    ];
    // Collected rather than asserted per row: a row that stops the loop hides whether the rows
    // after it are load-bearing, and the whole point of the table is that each one is.
    let mut wrong = Vec::new();
    for (name, op, to) in cases {
        let (mut g, reg) = board();
        let evs = events_of(&mut g, &reg, vec![op]);
        let got = shed(&evs);
        if got != Some((to, Some(ACTOR))) {
            wrong.push(format!("{name}: expected {to:?} from {ACTOR}, got {got:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "a shed card must fly from the instance it left, not from nowhere:\n{}",
        wrong.join("\n")
    );
}

/// §4-7-8: the face-down cards under a LEAVING instance are trashed with it. That instance is off
/// the board by the time the fact is emitted, but the client's board is held a push behind, so the
/// id still names the tile the player is looking at.
#[test]
fn face_down_cards_under_a_leaving_digimon_leave_with_its_pile() {
    let (mut g, reg) = board();
    g.players[0].battle[1].set_stored_facedown(vec!["T363UND".to_string()]);
    let evs = events_of(&mut g, &reg, vec![crate::OpData::Delete { iid: ACTOR }]);
    // A face-down card is a slot of the same pile (§4-7-8): it goes to the trash with the
    // instance's own leave, so no separate "moved from nowhere" is ever emitted for it.
    assert_eq!(
        shed(&evs),
        None,
        "nothing flies from the battle area on its own: {evs:?}"
    );
    assert_eq!(
        g.players[0].trash,
        vec![
            "T363UND".to_string(),
            "T363UND".to_string(),
            "T363TOP".to_string()
        ],
        "the whole pile is in the trash, face-down card included, bottom first"
    );
}

/// §4-21: a token top leaves the GAME rather than reaching the hand — so there is no arrival to
/// report. The `Moved { to: Hand }` used to be pushed for it anyway, which was invisible only
/// because the event drew nothing; now that it animates, it would fly a card into a hand it never
/// entered. `Op::PlaceTopOfThisOnSecurityFacedown`, this op's documented twin, already routed the
/// token past its event — this is the same routing.
#[test]
fn a_token_top_that_leaves_the_game_reports_no_arrival_in_hand() {
    let mut g = Game::new();
    g.players[0]
        .battle
        .push(inst(ACTOR, &["T363UND", "T363TOK"]));
    let reg = Registry::new(vec![&TOKEN_TOP, &UNDER]);
    let evs = events_of(
        &mut g,
        &reg,
        vec![crate::OpData::ReturnTopOfStackToHand { iid: ACTOR }],
    );
    assert!(
        g.players[0].hand.is_empty(),
        "the token left the game, so nothing reached the hand: {:?}",
        g.players[0].hand
    );
    assert_eq!(
        g.players[0].battle[0].stack(),
        vec!["T363UND".to_string()],
        "the Digimon still de-forms to the card beneath"
    );
    assert_eq!(shed(&evs), None, "no arrival to report: {evs:?}");
}

/// The other direction, and the reason the field is an `Option`: a move that never touched the
/// field says nothing about an instance, and its serialization is unchanged from.
#[test]
fn a_move_that_never_touched_the_field_names_no_instance() {
    let (mut g, reg) = board();
    g.players[0].deck = vec![
        ("T363TOP".to_string()).into(),
        ("T363UND".to_string()).into(),
    ];
    let evs = events_of(
        &mut g,
        &reg,
        vec![crate::OpData::TrashTopDeck { player: 0, n: 1 }],
    );
    let moved = evs
        .iter()
        .find(|e| matches!(e, ClientEvent::Moved { .. }))
        .expect("a trash-top-deck emits a Moved fact");
    assert!(
        matches!(moved, ClientEvent::Moved { from_iid: None, .. }),
        "{moved:?}"
    );
    assert!(
        !serde_json::to_string(moved).unwrap().contains("from_iid"),
        "an unnamed move must serialize exactly as it did before the field existed"
    );
}
