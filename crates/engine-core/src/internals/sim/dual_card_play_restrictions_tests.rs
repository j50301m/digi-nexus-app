//! (continuation) — §4-6-2: a DUAL card is never PLAYED to the field.
//!
//! §4-6-2 names the two ways to use a DUAL card: "digivolving with the Digimon information" or
//! "using the Option information". Playing it to the field is neither, and every printed DUAL card
//! says so in its own top-left line — `Can't play to the field.` — with a `D` badge where a Digimon
//! prints its cost number (read off BT25-043, EX12-018 and ST24-07). The engine used to offer the
//! play anyway, because a DUAL card's `card_type` IS `Digimon` and both play chokes stopped there.

use crate::*;

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g
}

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance {
        iid,
        stack: vec![StackCard::up((card.to_string()).into())],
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

/// An EX12-018-shape DUAL card: a Digimon-typed card carrying Option information.
static DUAL: CardDef = CardDef {
    number: "T-441DUAL",
    name: "T-441DUAL",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(5),
    dual: Some(DualSide {
        name: "Test Option",
        colors: &[Color::Red],
        use_cost: CardNumber::new(5),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        })],
    }),
    ..CardDef::EMPTY
};

/// The control: identical in every field the play path reads, minus the DUAL half. If the gate
/// ever widens past `dual`, this card stops being offered too and the test says so.
static PLAIN: CardDef = CardDef {
    number: "T-441PLAIN",
    name: "T-441PLAIN",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(5),
    ..CardDef::EMPTY
};

/// A red Digimon on the field, so the DUAL card's §4-22 colour requirement is met and its
/// Option-side use is otherwise legal — the point being that the USE stays offered.
static RED: CardDef = CardDef {
    number: "T-441RED",
    name: "T-441RED",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

fn game_with_both_in_hand() -> (Registry, Game) {
    let reg = Registry::new(vec![&DUAL, &PLAIN, &RED]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-441RED"));
    g.players[0].hand = vec!["T-441DUAL".into(), "T-441PLAIN".into()];
    (reg, g)
}

#[test]
fn a_dual_card_is_not_offered_as_a_play_to_the_field() {
    let (reg, g) = game_with_both_in_hand();
    let legal = crate::legal_actions(&g, &reg).expect("board query settles");
    // Revert the `cant_be_played_to_the_field` gate in `can_play_from_hand` → hand index 0 is
    // offered again and this assertion fails.
    assert!(
        !legal
            .iter()
            .any(|a| matches!(a, Action::PlayFromHand { player: 0, idx: 0 })),
        "§4-6-2: the DUAL card in hand index 0 must not be offered as a play: {legal:?}"
    );
    assert!(
        legal
            .iter()
            .any(|a| matches!(a, Action::PlayFromHand { player: 0, idx: 1 })),
        "the identical NON-dual Digimon is still playable — the gate reads `dual`, not the \
         card type: {legal:?}"
    );
    assert!(
        legal.iter().any(|a| matches!(
            a,
            Action::UseOption {
                player: 0,
                hand_idx: 0
            }
        )),
        "§4-6-2's other half: the DUAL card's Option-side USE stays offered: {legal:?}"
    );
}

#[test]
fn a_submitted_dual_play_is_a_no_op() {
    let (reg, g) = game_with_both_in_hand();
    let before = g.memory;
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(
        c.players[0].hand,
        vec!["T-441DUAL".to_string(), "T-441PLAIN".to_string()],
        "the DUAL card stayed in hand"
    );
    assert_eq!(c.memory, before, "no play cost was paid");
    assert_eq!(
        c.players[0].battle.len(),
        1,
        "nothing new reached the battle area"
    );
}

/// §7-2 / §7-3: a DigiXros and an Assembly both PLAY the hand card to the field, so §4-6-2 refuses
/// a DUAL card there too. No shipped card declares both a `dual` and a `digixros`/`assembly` line,
/// so this holds the invariant architecturally rather than by accident of the current pool — the
/// two sites build their own `Instance` and never route through `cant_effect_play_card`, which is
/// why the "one shared choke" reading of the fix was not quite true.
#[test]
fn a_dual_card_is_offered_neither_a_digixros_nor_an_assembly() {
    static DUAL_XROS: CardDef = CardDef {
        number: "T-441DX",
        name: "T-441DX",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(5),
        dual: Some(DualSide {
            name: "Test Option",
            colors: &[Color::Red],
            use_cost: CardNumber::new(5),
            option_effect: &[],
        }),
        digixros: &[XrosReq {
            materials: &[XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["T-441RED"]),
                ..XrosMaterialSpec::EMPTY
            }],
            cost_reduction: 1,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };
    /// The Assembly twin. It needs its own fixture and its own assertion: a review lens reverted
    /// `can_initiate_assembly`'s half of the gate and the WHOLE 15k-test suite stayed green,
    /// because the DigiXros assertion below cannot see it.
    static DUAL_ASM: CardDef = CardDef {
        number: "T-441DA",
        name: "T-441DA",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(9),
        dual: Some(DualSide {
            name: "Test Option",
            colors: &[Color::Red],
            use_cost: CardNumber::new(9),
            option_effect: &[],
        }),
        assembly: Some(AssemblyReq {
            discount: 2,
            materials: AssemblyMaterials::Slots(&[AssemblySlot {
                level: None,
                is: |d| d.definition().number == "T-441RED",
                count: 1,
            }]),
            distinct_names: false,
        }),
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&DUAL_XROS, &DUAL_ASM, &RED]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-441RED"));
    g.players[0].trash = vec!["T-441RED".into()]; // the Assembly fill (§7-3: from the trash)
    g.players[0].hand = vec!["T-441DX".into(), "T-441DA".into()];
    let legal = crate::legal_actions(&g, &reg).expect("board query settles");
    // Revert the `cant_be_played_to_the_field()` check in `can_initiate_digixros` → the DigiXros is
    // offered again and this fails.
    assert!(
        !legal.iter().any(|a| matches!(a, Action::DigiXros { .. })),
        "§4-6-2: a DigiXros plays the card to the field, so a DUAL card cannot start one: {legal:?}"
    );
    // Revert the `.filter(|d| !d.cant_be_played_to_the_field())` in `can_initiate_assembly` → the
    // Assembly is offered again and this fails.
    assert!(
        !legal.iter().any(|a| matches!(a, Action::Assembly { .. })),
        "§4-6-2: an Assembly plays the card to the field too: {legal:?}"
    );
}

#[test]
fn an_effect_cannot_play_a_dual_card_either() {
    let (reg, mut g) = game_with_both_in_hand();
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // "Play 1 Digimon card from your hand without paying the cost" aimed at the DUAL card. The
    // refusal is the printed card's, not a lock's, so it holds with no lock on the board.
    sim.apply_op(
        crate::OpData::PlayCardFromZone {
            player: 0,
            zone: Zone::Hand,
            index: 0,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        },
        None,
        0,
        0,
    )
    .expect("the op runs; it just does nothing");
    assert_eq!(
        g.players[0].hand,
        vec!["T-441DUAL".to_string(), "T-441PLAIN".to_string()],
        "the effect-driven play left the DUAL card in hand"
    );
    assert_eq!(g.players[0].battle.len(), 1);

    // The control: the same op on the NON-dual card does play it, so the assertion above is
    // about `dual` and not about the op being inert in this fixture.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::PlayCardFromZone {
            player: 0,
            zone: Zone::Hand,
            index: 1,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        },
        None,
        0,
        0,
    )
    .expect("play");
    assert_eq!(g.players[0].hand, vec!["T-441DUAL".to_string()]);
    assert_eq!(g.players[0].battle.len(), 2);
}
