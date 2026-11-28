//! (l3 H3) — a card-info override obeys §15-15-5 at READ time, name half included.
//!
//! §15-15-5: "When the immunity ends, applicable effects **immediately** start affecting it."
//! Q4303: "isn't affected by [...] effects" prevents Digimon from being affected by effects.
//! Q4306: "**As soon as it gains** the 'isn't affected by [...] effects' effect, **it will no
//! longer be affected**."
//!
//! So a card-info override is not undone and not re-applied — it keeps existing, and the Digimon
//! simply stops (and later resumes) being affected by it. `Op::OverrideCardInfo` changes THREE
//! things at once (name / original colour / original DP), including cases where two
//! could go dormant: the name was a `String` read straight off the buff, out of the read-time
//! gate's reach, so the whole buff had to be excluded from the gate. A renamed Digimon that then
//! gained immunity kept the new name forever.
//!
//! The fix puts the name on the same footing as the other two — `Modifier::NameOverride`, a `Copy`
//! handle into the buff's own slot — so all three fold into ONE range and the gate silences and
//! restores them together. `name_override_at` resolves the handle by restarting
//! budgeted [`crate::state::collect_modifiers_at`] iteration (the same family `effective_dp_at` /
//! `has_keyword_at` already ride), NOT a separate base/gated split — there is only ever one name
//! reader, parameterised by [`crate::state::ReadDepth`]. Every assertion below therefore checks all
//! three properties, never just the name: "together" is the point.
//!
//! Evidence cards, all real and all suspend-conditional so ONE board shows the whole round trip:
//! * BT16-048 TyrantKabuterimon — "[All Turns] While this Digimon is suspended, it isn't affected
//!   by the effects of your opponent's Digimon."
//! * BT15-049 MegaKabuterimon ACE — the same immunity, plus `also_named: ["アトラーカブテリモン"]`, so
//!   it also pins that a card's OWN (Rule) name is not an effect anyone can be immune to.
//! * BT11-043 KingSukamon — "change 1 of your opponent's Digimon into a white Digimon with 3000 DP
//!   and an original name of [Sukamon]" (all three halves).
//! * BT18-078 Duskmon — "change the original color of 1 of your opponent's Digimon or Tamers to 1
//!   non-white color" (the colour half alone, so the gate is not merely following the name).

use crate::*;

// ───────────────────────────── shared fixtures ─────────────────────────────

fn inst(iid: Iid, stack: &[&str]) -> Instance {
    Instance {
        iid,
        stack: stack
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

/// p0's main phase with room to pay a play cost (memory stays on p0's side, so §16-16 never turns
/// the action into a silent turn change).
fn p0_main() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g
}

/// A scripted run: every pause must match the next `(expected kind tag, answer)` in the script, and
/// the script must be exhausted at the end.
///
/// Scripted rather than "answer everything the same way" on purpose — a single blanket
/// `Answer::Iids(vec![2])` is absorbed by any number of picks, so a test that grew an extra
/// decision (or lost one) would keep passing. The `Idle` assert is the other half: `committed()`
/// still holds the PRE-action state while the engine is paused, so reading the board without it
/// asserts against the starting position.
fn run_script(e: &mut Engine, mut r: StepResult, script: &[(&str, Answer)]) {
    let mut i = 0usize;
    let mut guard = 0;
    while r == StepResult::AwaitDecision {
        guard += 1;
        assert!(guard < 40, "the engine never settled");
        let kind = e
            .decision()
            .expect("paused with no decision")
            .kind
            .selection_kind()
            .clone();
        let tag = match &kind {
            DecisionKind::ChooseDigimon { .. } => "digimon",
            DecisionKind::ChooseMode { .. } => "mode",
            DecisionKind::YesNo | DecisionKind::Confirm => "yesno",
            other => panic!("unscripted decision kind: {other:?}"),
        };
        let (want, answer) = script.get(i).unwrap_or_else(|| {
            panic!("decision #{i} ({tag}) is past the end of the script: {kind:?}")
        });
        assert_eq!(&tag, want, "decision #{i} kind: {kind:?}");
        i += 1;
        r = e.answer_choice(answer.clone());
    }
    assert_eq!(r, StepResult::Idle, "the action did not resolve");
    assert_eq!(i, script.len(), "the script was not consumed");
}

/// The three properties `Op::OverrideCardInfo` changes, read through the single-source projections.
fn card_info(g: &Game, reg: &Registry, iid: Iid) -> (bool, Vec<Color>, i32) {
    (
        crate::name_matches_is(g, reg, iid, "スカモン"),
        crate::effective_colors(g, reg, iid),
        crate::effective_dp(g, reg, iid),
    )
}

fn set_suspended(g: &mut Game, p: Pid, iid: Iid, to: bool) {
    let inst = g.players[p]
        .battle
        .iter_mut()
        .find(|i| i.iid == iid)
        .expect("the instance is on the board");
    inst.suspended = to;
}

/// p0 plays BT11-043 and renames p1's `target` — the shared opening of the round-trip tests.
/// Its §15-3 condition is "3 or more cards with [Sukamon] in their names in your trash"; KingSukamon
/// is itself such a card, so three copies in the trash satisfy it.
fn play_kingsukamon(g: &mut Game, reg: &Registry, target: Iid) -> Game {
    g.players[0].hand = vec!["BT11-043".into()];
    g.players[0].trash = vec!["BT11-043".into(), "BT11-043".into(), "BT11-043".into()];
    let mut e = Engine::new(g.clone(), reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    run_script(
        &mut e,
        r,
        &[("digimon", Answer::Iids(vec![target]))], // "change 1 of your opponent's Digimon"
    );
    e.committed().clone()
}

// ═══════════════════════ the round trip the rule describes ═══════════════════════

/// BT11-043 renames / recolours / re-DPs p1's BT16-048 while it is unsuspended (not immune). The
/// moment it suspends, its printed "[All Turns] While this Digimon is suspended, it isn't affected
/// by the effects of your opponent's Digimon" applies and ALL THREE halves stop applying (Q4306);
/// unsuspending brings all three back (§15-15-5 "when the immunity ends, applicable effects
/// immediately start affecting it").
#[test]
fn suspending_and_unsuspending_toggles_the_whole_card_info_override() {
    let reg = card_registry();
    let mut g = p0_main();
    g.players[1].battle.push(inst(2, &["BT16-048"]));
    let mut c = play_kingsukamon(&mut g, &reg, 2);

    // Applied: white [Sukamon] with 3000 DP (Q2080/Q2083).
    assert_eq!(
        card_info(&c, &reg, 2),
        (true, vec![Color::White], 3000),
        "the override landed on an unsuspended (non-immune) タイラントカブテリモン"
    );

    // Suspended ⇒ immune ⇒ all three halves dormant: back to TyrantKabuterimon, green, 14000 DP.
    set_suspended(&mut c, 1, 2, true);
    assert_eq!(
        card_info(&c, &reg, 2),
        (false, vec![Color::Green], 14000),
        "gaining the immunity stops the override affecting it — name, colour AND DP together"
    );
    assert!(
        crate::name_matches_is(&c, &reg, 2, "タイラントカブテリモン"),
        "its own printed name applies again while the override is dormant"
    );

    // Unsuspended ⇒ the immunity lapses ⇒ the still-live override applies again.
    set_suspended(&mut c, 1, 2, false);
    assert_eq!(
        card_info(&c, &reg, 2),
        (true, vec![Color::White], 3000),
        "losing the immunity brings the still-running override back"
    );
}

/// The same round trip driven by BT18-078 Duskmon, whose override carries ONLY a colour ("change
/// the original color of 1 of your opponent's Digimon or Tamers to 1 non-white color", Q3029-3032).
/// A second regression for the same fix, not a second rule: it pins that a range with no name half
/// is gated by the same one gate, and that the gate is not keyed on the name.
#[test]
fn a_colour_only_override_takes_the_same_round_trip() {
    let reg = card_registry();
    let mut g = p0_main();
    g.players[0].hand = vec!["BT18-078".into()];
    g.players[1].battle.push(inst(2, &["BT16-048"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    run_script(
        &mut e,
        r,
        &[
            ("digimon", Answer::Iids(vec![2])), // the target
            ("mode", Answer::Number(0)),        // the non-white colour: red
        ],
    );
    let mut c = e.committed().clone();

    assert_eq!(
        crate::effective_colors(&c, &reg, 2),
        vec![Color::Red],
        "the original colour changed while the target was unsuspended"
    );
    set_suspended(&mut c, 1, 2, true);
    assert_eq!(
        crate::effective_colors(&c, &reg, 2),
        vec![Color::Green],
        "suspended ⇒ immune to opponent Digimon effects ⇒ the colour change stops applying"
    );
    set_suspended(&mut c, 1, 2, false);
    assert_eq!(
        crate::effective_colors(&c, &reg, 2),
        vec![Color::Red],
        "unsuspended ⇒ the colour change applies again"
    );
}

// ═══════════════════════ the counter-examples (no over-reach) ═══════════════════════

/// A card's OWN names are not an effect. BT15-049 MegaKabuterimon ACE prints the §2-3-1-4 "ACE"
/// suffix alias, and while its suspended immunity holds the override off, BOTH its printed name and
/// its alias still match. The gate only ever drops `Modifier`s, and an `also_named` alias is a
/// printed `CardDef` field — this pins that the fix did not turn "unaffected by effects" into
/// "nameless".
#[test]
fn a_cards_own_rule_alias_is_never_silenced() {
    let reg = card_registry();
    let mut g = p0_main();
    g.players[1].battle.push(inst(2, &["BT15-049"]));
    let mut c = play_kingsukamon(&mut g, &reg, 2);
    assert_eq!(
        card_info(&c, &reg, 2),
        (true, vec![Color::White], 3000),
        "the override landed while it was unsuspended"
    );

    set_suspended(&mut c, 1, 2, true);
    assert!(
        !crate::name_matches_is(&c, &reg, 2, "スカモン"),
        "the override is dormant"
    );
    assert!(
        crate::name_matches_is(&c, &reg, 2, "アトラーカブテリモンACE"),
        "its printed name still matches while it is unaffected by the opponent's effect"
    );
    assert!(
        crate::name_matches_is(&c, &reg, 2, "アトラーカブテリモン"),
        "so does its own (Rule) ACE alias — a printed name source, not an effect"
    );
}

/// §15-15-5-2: an information change starts affecting the target when immunity ends.
#[test]
fn immunity_held_at_apply_time_keeps_the_override_dormant() {
    let reg = card_registry();
    let mut g = p0_main();
    let mut target = inst(2, &["BT16-048"]);
    target.suspended = true;
    g.players[1].battle.push(target);
    let mut c = play_kingsukamon(&mut g, &reg, 2);
    assert_eq!(card_info(&c, &reg, 2), (false, vec![Color::Green], 14000));
    assert_eq!(c.players[1].battle[0].buffs.len(), 1);
    set_suspended(&mut c, 1, 2, false);
    assert_eq!(card_info(&c, &reg, 2), (true, vec![Color::White], 3000));
}

/// §15-1-3 scopes each immunity to a SOURCE TYPE. A Digimon that "isn't affected by your opponent's
/// Option cards" is unaffected by nothing here: KingSukamon is a Digimon, so its override keeps
/// applying. Guards against a fix that gated on "any immunity" instead of the matching one.
///
/// The Option-only immunity is granted by a test-local `[Main]` source rather than a printed card:
/// every shipped grant of `Immunity::OpponentOptionEffects` is activation-driven on a turn the
/// override's own controller cannot act (BT13-108, BT11-093, BT25-019), so a real pairing would
/// need a turn flip whose end-of-turn expiry is what the test would then be measuring. The op, the
/// buff and the gate are all the production ones.
#[test]
fn an_option_only_immunity_does_not_bar_a_digimon_sourced_override() {
    static OPTION_WARD: CardDef = CardDef {
        number: "T-403OPT",
        name: "OptionWard",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GrantImmunity {
                            targets: vec![me.clone()],
                            immunity: Immunity::OpponentOptionEffects,
                            duration: crate::DurationData::UntilNextTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let mut cards = crate::cards::all_cards();
    cards.push(&OPTION_WARD);
    let reg = Registry::new(cards);

    // p1's ward grants ITSELF the Option-only immunity on its own turn.
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = -10; // 10 on p1's side: p1 acts without §16-16 handing the turn back
    g.next_iid = 50;
    g.players[1].battle.push(inst(2, &["T-403OPT"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    run_script(&mut e, r, &[]);
    let mut warded = e.committed().clone();
    assert!(
        crate::collect_modifiers(&warded, &reg, 2)
            .contains(&Modifier::Immune(Immunity::OpponentOptionEffects)),
        "the ward is immune to the opponent's Option cards"
    );

    // p0's turn: KingSukamon (a DIGIMON) renames it, and the Option immunity does not bar that.
    warded.turn = 0;
    warded.turn_count = 4;
    warded.memory = 10;
    let c = play_kingsukamon(&mut warded, &reg, 2);
    assert_eq!(
        card_info(&c, &reg, 2),
        (true, vec![Color::White], 3000),
        "an Option-scoped immunity says nothing about a Digimon's effect"
    );
}

/// The same source-type criterion from the other side, with no synthetic card at all: BT14-097
/// Suka's Curse is an OPTION whose `[Security]` runs the identical override ("change 1 of your
/// opponent's Digimon into being white and having 3000 DP and an original name of [Sukamon]"), and
/// BT16-048's immunity names your opponent's DIGIMON. So a BT16-048 that suspended by attacking —
/// immunity live at the very moment the security card resolves — is still changed.
#[test]
fn a_digimon_only_immunity_does_not_bar_an_option_sourced_override() {
    let reg = card_registry();
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["BT16-048"]));
    g.players[1].security = vec!["BT14-097".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    run_script(&mut e, r, &[("digimon", Answer::Iids(vec![1]))]);
    let c = e.committed();

    assert!(
        c.players[0].battle[0].suspended,
        "the attacker suspended, so its [All Turns] immunity is live"
    );
    assert!(
        crate::collect_modifiers(c, &reg, 1)
            .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
        "and the board agrees the immunity is on it"
    );
    assert_eq!(
        card_info(c, &reg, 1),
        (true, vec![Color::White], 3000),
        "an Option's effect is not a Digimon's effect — the override applies anyway"
    );
}

// ═══════════════════════ the recursion the fix had to not create ═══════════════════════

/// A shipped in-persistent name reader on a live board: the engine must survive a fold on an
/// instance whose own persistent asks for that instance's name. Without `PersistentCtx::name_contains`
/// spending the closure's own budget this overflows the stack (`name_override_at` →
/// `collect_modifiers_at` → the closure → `name_override_at` → … with no budget ever decreasing)
/// instead of failing an assertion, which is a panic the engine is never allowed to have.
///
/// EX1-005 Tyrannomon's inherited "[Your Turn] While this Digimon has [Tyrannomon] in its name, it
/// gets +2000 DP" is the reader; the +2000 both proves the closure actually ran (a `TurnScope`
/// mismatch would silently skip it and prove nothing) and tracks the budgeted read's answer.
#[test]
fn a_persistent_that_reads_its_own_name_does_not_recurse() {
    let reg = card_registry();
    let mut g = p0_main();
    // MetalTyrannomon (6000 DP) carrying EX1-005 as a digivolution card, on the turn player's side
    // so the `[Your Turn]` persistent is live.
    g.players[0].battle.push(inst(1, &["EX1-005", "BT2-046"]));
    assert!(
        crate::name_matches_contains(&g, &reg, 1, "ティラノモン"),
        "the gated read completes — no recursion through the name-reading persistent"
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        8000,
        "6000 printed + the inherited +2000, so the closure really ran"
    );

    // Rename the carrier: the persistent's BUDGETED read sees the card-info override too (it is the
    // gate it cannot ask for, not the override it cannot see), so the +2000 stops applying.
    g.players[0].battle[0].buffs.push(Buff::rule(
        BuffKind::OverrideCardInfo {
            name: Some("スカモン".to_string()),
            colors: Vec::new(),
            base_dp: None,
        },
        crate::DurationData::ThisTurn,
    ));
    assert!(
        !crate::name_matches_contains(&g, &reg, 1, "ティラノモン"),
        "the override replaced the name"
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        6000,
        "and the inherited [ティラノモン] grant follows it"
    );
}
