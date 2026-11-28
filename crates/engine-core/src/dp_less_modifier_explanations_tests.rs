//! The inspector answered "which modifiers are on this card?" with the answer to "does
//! this card have a DP?", so a Tamer or Option showed none at all. Splitting the two conditions put
//! DP modifiers on DP-less cards in reach, so `not_in_force` judges those too.

use crate::*;

/// BT18-078's real target set includes Tamers, and a Tamer prints no DP.
static TAMER: CardDef = CardDef {
    number: "T417-T",
    name: "Tamermon",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

static DIGI: CardDef = CardDef {
    number: "T417-D",
    name: "Digimon A",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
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

// BT18-078 Velgrmon: "change the original color of 1 of your opponent's Digimon OR TAMERS to 1
// non-white color". On a Tamer the inspector used to show an EMPTY modifier list — the recolour had
// happened and the player had no way to see it, because the list was gated on the card having a DP.
// REVERT-PROOF: gate the `collect_modifiers` call on `base_dp_from(..).is_some()` again and the
// chips vanish.
#[test]
fn a_dp_less_card_still_lists_its_modifiers() {
    let mut g = board();
    let reg = Registry::new(vec![&TAMER]);
    g.players[0].battle.push(inst(1, "T417-T"));
    g.players[0].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::OverrideCardInfo {
            name: None,
            colors: vec![Color::White],
            base_dp: None,
        },
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::Restrict(Restriction::Attack),
        crate::DurationData::ThisTurn,
    ));

    let side = &player_view(&g, 0, &reg)
        .expect("board query settles")
        .players[0]
        .battle[0];
    assert_eq!(side.effective_dp, None, "a Tamer still reports no DP");
    assert!(
        side.modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::OverrideColors(c) if c == &["White"])),
        "the recolour is visible, got {:?}",
        side.modifiers
    );
    assert!(
        side.modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::Restrict(r) if r == "Attack")),
        "and so is the restriction, got {:?}",
        side.modifiers
    );
}

// The rule the widened path has to re-apply: `effective_dp_from` returns 0 before it reaches deltas
// or floors when there is no base, so a DP modifier on a DP-less card changes nothing. Listing it
// plainly would trade "invisible" for "a number that isn't true" — the defect /414/416 spent
// three passes removing.
// REVERT-PROOF: drop the `has_dp` clause from `not_in_force` and these read un-struck.
#[test]
fn dp_modifiers_on_a_dp_less_card_are_struck_out() {
    let mut g = board();
    let reg = Registry::new(vec![&TAMER]);
    g.players[0].battle.push(inst(1, "T417-T"));
    for kind in [
        BuffKind::Dp(2000),
        BuffKind::SetBaseDp(9000),
        BuffKind::Keyword(Kw::Blocker),
    ] {
        g.players[0].battle[0]
            .buffs_mut()
            .push(Buff::rule(kind, crate::DurationData::ThisTurn));
    }

    let side = &player_view(&g, 0, &reg)
        .expect("board query settles")
        .players[0]
        .battle[0];
    assert_eq!(side.effective_dp, None, "still no DP: nothing supplied one");
    let struck = |p: fn(&ModifierView) -> bool| {
        side.modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::Superseded(i) if p(i)))
    };
    assert!(
        struck(|m| matches!(m, ModifierView::Dp(2000))),
        "the delta applies to nothing, got {:?}",
        side.modifiers
    );
    assert!(
        struck(|m| matches!(m, ModifierView::BaseDp(9000))),
        "and so does the change (§2-5-3: no DP to change), got {:?}",
        side.modifiers
    );
    assert!(
        side.modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::Keyword { name, .. } if name == "Blocker")),
        "but a granted keyword needs no DP — untouched, got {:?}",
        side.modifiers
    );
}

// (`a_face_down_instance_lists_nothing` was deleted with `Instance::facedown` — round 5,
// user ruling U3. It pinned a view gate for a state no card could produce; the gate is gone with
// the state.)

// The same modifiers on a card that HAS a DP are in force, so the widening must not over-strike.
#[test]
fn the_same_dp_modifiers_are_in_force_once_the_card_has_a_dp() {
    let mut g = board();
    let reg = Registry::new(vec![&DIGI]);
    g.players[0].battle.push(inst(1, "T417-D"));
    g.players[0].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::Dp(2000),
        crate::DurationData::ThisTurn,
    ));

    let side = &player_view(&g, 0, &reg)
        .expect("board query settles")
        .players[0]
        .battle[0];
    assert_eq!(side.effective_dp, Some(7000));
    assert!(
        side.modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::Dp(2000))),
        "un-struck, got {:?}",
        side.modifiers
    );
}
