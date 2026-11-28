//! The three card-info chips that said only that they had changed something. A colour
//! override, a rename and a treat-as-Digimon grant now carry WHAT they changed it to, so the
//! inspector answers "which colour / which name / how much DP" instead of "something happened".
//!
//! The name is the reason `modifier_view` needs the instance: keeps the string on the
//! recipient's own buff and the `Modifier` carries only a handle into it.

use crate::*;

static DIGI: CardDef = CardDef {
    number: "T414-D",
    name: "Digimon A",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

/// A DP-less top — what a "also treated as a Digimon with N DP" grant lands on (BT12-092).
static TAMER: CardDef = CardDef {
    number: "T414-T",
    name: "Tamermon",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

fn inst(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

fn board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.next_iid = 100;
    g
}

// BT11-043 KingSukamon changes an opponent Digimon's original colour to white and its name to
// [Sukamon] (Q2080/Q2081). Before this, both chips said only "colour changed" / "name changed" —
// the player could not see WHICH colour or WHICH name, which is exactly what decides whether the
// opponent's colour-conditional and [name]-naming effects reach it.
// REVERT-PROOF: project either half back to its bare `Restrict` tag and this test reads the tag.
#[test]
fn a_colour_override_and_a_rename_name_what_they_changed_it_to() {
    let mut g = board();
    let reg = Registry::new(vec![&DIGI]);
    g.players[1].battle.push(inst(1, "T414-D"));
    g.players[1].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::OverrideCardInfo {
            name: Some("スカモン".to_string()),
            colors: vec![Color::White],
            base_dp: None,
        },
        crate::DurationData::ThisTurn,
    ));

    let v = player_view(&g, 0, &reg).expect("board query settles");
    let mods = &v.players[1].battle[0].modifiers;
    assert!(
        mods.iter()
            .any(|m| matches!(m, ModifierView::OverrideColors(c) if c == &["White"])),
        "the chip names the colour it replaced the printed ones with, got {mods:?}"
    );
    assert!(
        mods.iter()
            .any(|m| matches!(m, ModifierView::NameOverride(n) if n == "スカモン")),
        "the chip names the name, got {mods:?}"
    );
    // The engine's own reads are untouched — this spec only widened the projection.
    assert_eq!(crate::effective_colors(&g, &reg, 1), vec![Color::White]);
    assert_eq!(crate::state::name_override(&g, &reg, 1), Some("スカモン"));
}

// BT12-092 Marcus: "this Tamer is also treated as a Digimon with 3000 DP for the turn". The number
// is the player's business on its own — §17-1-3-1 rule-deletes a Digimon whose DP reaches 0 (Q2230),
// so "treated as a Digimon" without the DP hides how much the Tamer can absorb.
#[test]
fn a_treat_as_grant_names_the_dp_it_supplies() {
    let mut g = board();
    let reg = Registry::new(vec![&TAMER]);
    g.players[0].battle.push(inst(1, "T414-T"));
    g.players[0].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::TreatTamerAsDigimon { dp: 3000 },
        crate::DurationData::ThisTurn,
    ));

    let v = player_view(&g, 0, &reg).expect("board query settles");
    let side = &v.players[0].battle[0];
    assert_eq!(
        side.effective_dp,
        Some(3000),
        "the engine's answer, unchanged"
    );
    assert!(
        side.modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::TreatedAsDigimon(3000))),
        "the chip carries the granted DP, got {:?}",
        side.modifiers
    );
}

// `resolve_name_slot` is the one handle→string resolution, shared with `name_override_at`. It is
// fallible by construction (handle indexes a list that can change), and the projection
// leans on it, so it must answer `None` rather than panic or guess.
#[test]
fn an_unresolvable_name_slot_is_none_not_a_panic() {
    let mut i = inst(1, "T414-D");
    assert_eq!(
        crate::state::resolve_name_slot(&i, NameSlot::new(0)),
        None,
        "no buffs at all"
    );
    i.buffs_mut().push(Buff::rule(
        BuffKind::SetBaseDp(1000),
        crate::DurationData::ThisTurn,
    ));
    assert_eq!(
        crate::state::resolve_name_slot(&i, NameSlot::new(0)),
        None,
        "a buff of another kind in the slot"
    );
    assert_eq!(
        crate::state::resolve_name_slot(&i, NameSlot::new(99)),
        None,
        "past the end of the list"
    );
}
