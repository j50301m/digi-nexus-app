//! Decision cause attribution:
//! * an INHERITED ＜Decode＞ spec's gate/pick names its CARRIER (the digivolution card
//!   whose inherited box grants the keyword) via `prompt.inherited_from`, so the UI quotes
//!   that card's inherited box — the top card's printed effect never mentions Decode;
//! * a top-card printed spec keeps `inherited_from` empty (nothing to attribute).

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

/// ＜Decode ≪Lv.4 or lower≫＞ — matched by the Lv.3 fillers, not the Lv.5 carrier.
static DEC: DecodeSpec = DecodeSpec {
    level: Some(4),
    level_or_lower: true,
    ..DecodeSpec::EMPTY
};

/// A vanilla filler (Lv.3 — a qualifying Decode target).
static UND: CardDef = dgm("T-UND", 3, 2000);

/// The digivolution-source CARRIER: grants ＜Decode＞ through its inherited box only.
static DCC: CardDef = CardDef {
    inherited_decode: &[&DEC],
    ..dgm("T-DCC", 5, 7000)
};

/// A plain top with no Decode of its own — the keyword in play is entirely inherited.
static TOP: CardDef = dgm("T-TOP", 6, 11000);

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
    Registry::new(vec![&UND, &DCC, &TOP, &KILL])
}

fn game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].hand = vec!["T-KIL".into()];
    // Stack tail = top: carrier + two qualifying Lv.3s under a Decode-less top.
    g.players[1].battle = vec![inst(20, &["T-DCC", "T-UND", "T-UND", "T-TOP"])];
    g.players[1].deck = vec!["T-UND".into(), "T-UND".into()];
    g
}

// The inherited ＜Decode＞ gate names its carrier — and so does the follow-up pick.
// Revert the carrier threading (pass None) → `inherited_from` is empty → fails.
#[test]
fn inherited_decode_gate_and_pick_name_their_carrier() {
    let r = reg();
    let mut e = Engine::new(game(), &r);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("decision");
    assert!(
        matches!(
            d.kind,
            DecisionKind::ChooseCards {
                allow_none: true,
                ..
            }
        ),
        "the single-spec Decode gate (got {:?})",
        d.kind
    );
    assert_eq!(d.prompt.source.as_deref(), Some("T-TOP"));
    assert_eq!(
        d.prompt.inherited_from.as_deref(),
        Some("T-DCC"),
        "an inherited spec's gate must name the carrier whose box grants it"
    );
    // Accept: two qualifying Lv.3s → a real pick, attributed the same way.
    let d = e.decision().expect("pick");
    assert!(matches!(d.kind, DecisionKind::ChooseCards { .. }));
    assert_eq!(d.prompt.inherited_from.as_deref(), Some("T-DCC"));
    // Land the play: the chosen under-card enters as its own Digimon.
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    assert_eq!(
        e.committed().players[1].battle.len(),
        1,
        "the leaver died; the decoded Lv.3 was played in its place"
    );
}
