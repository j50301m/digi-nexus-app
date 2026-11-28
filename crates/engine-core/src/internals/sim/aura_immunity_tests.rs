//! §15-15-5 for the SOURCELESS timed auras (`Game::timed_auras`, the l3 H2 gap): an
//! aura's continuous payloads (DP / keyword / restriction / attack-unsuspended) applied by an
//! effect its recipient is unaffected by contribute NOTHING to that recipient while the immunity
//! holds, and start applying the instant it lapses — exactly the dormancy the per-instance buffs
//! got (Q6274/Q6275/Q6276, BT25-019/059 rulings).
//!
//! The aura records the SAME `EffectProvenance` a `Buff` does (the resolving effect's controller
//! and its source card's type), at the one apply site (`Sim::op_add_timed_aura`), and the ONE
//! read-time gate (`drop_dormant_modifiers`) judges both families with one yardstick. The gate is
//! PER-RECIPIENT (an aura is board-scoped: the same aura can be live for one opponent Digimon and
//! dormant for its immune neighbour), which is why the question cannot be asked at apply time.
//!
//! Fail-open contract: an aura with no provenance (no effect was resolving, or a save written
//! before the field existed) is never dormant — the legacy behaviour, pinned by the serde
//! tests at the bottom.

use super::{EffectSource, Reader, Sim};
use crate::*;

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

const fn dgm(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    }
}

/// p1's target when nothing protects it.
static PLAIN: CardDef = dgm("T388-PLAIN");

fn immune_to_opponent_digimon(_pctx: &PersistentCtx) -> Vec<Modifier> {
    vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
}

/// BT15-047's shape: "[Opponent's Turn] this Digimon isn't affected by the effects of your
/// opponent's Digimon". The `TurnScope` makes the immunity LAPSE inside a test without anyone
/// touching the aura — the Q6276 transition.
static IMMUNE_OPP_TURN: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::DpAndKeyword(immune_to_opponent_digimon),
    }],
    ..dgm("T388-IMMD")
};

fn immune_to_opponent_options(_pctx: &PersistentCtx) -> Vec<Modifier> {
    vec![Modifier::Immune(Immunity::OpponentOptionEffects)]
}

/// BT11-093's shape: immune to the opponent's OPTION cards only — a Digimon-sourced aura must
/// still apply, which is what proves the recorded `source_type` is read and not merely stored.
static IMMUNE_OPTION: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(immune_to_opponent_options),
    }],
    ..dgm("T388-IMMO")
};

fn immune_to_opponent_all(_pctx: &PersistentCtx) -> Vec<Modifier> {
    vec![Modifier::Immune(Immunity::OpponentAllEffects)]
}

/// BT13-088's shape: "isn't affected by your opponent's effects" — ANY opponent source. Its OWN
/// side's effects are outside §15-1-3's scope entirely.
static IMMUNE_ALL: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(immune_to_opponent_all),
    }],
    ..dgm("T388-IMMA")
};

/// One `Op::AddTimedAura` with only the payloads under test set; everything else empty.
fn raw_aura_op<I: crate::IdentityFamily>(
    controller: Pid,
    dp: i32,
    keyword: Option<Kw>,
    restriction: Option<Restriction>,
    attack_unsuspended: Option<AttackUnsuspendedScope>,
    side: AuraSide,
) -> crate::OpData<I> {
    crate::OpData::AddTimedAura {
        suspended: None,
        recipient: None,
        controller,
        dp,
        keyword,
        requires_keyword: None,
        attack_unsuspended_scope: attack_unsuspended,
        restriction,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side,
        duration: crate::DurationData::UntilEndOfOpponentsNextTurn,
    }
}

fn aura_op<I: crate::IdentityFamily>(
    ctx: &Ctx,
    dp: i32,
    keyword: Option<Kw>,
    restriction: Option<Restriction>,
    side: AuraSide,
) -> crate::OpData<I> {
    raw_aura_op(ctx.controller, dp, keyword, restriction, None, side)
}

const fn main_box(run: fn(&crate::ActivationCtx) -> RunResult) -> Effect {
    Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run,
        },
    )
}

// ── p0's aggressors: one `[Main]` box per aura payload family, all opponent-side ──

fn dp_aura(ctx: &crate::ActivationCtx) -> RunResult {
    // EX4-074 / BT23-035 / AD1-017's shape: "all of your opponent's Digimon get -5000 DP".
    Ok(crate::OutcomeData::Sequence(vec![aura_op(
        ctx,
        -5000,
        None,
        None,
        AuraSide::Opponent,
    )]))
}

fn keyword_aura(ctx: &crate::ActivationCtx) -> RunResult {
    // BT17-040's shape (a keyword landed on the whole opponent board for the window).
    Ok(crate::OutcomeData::Sequence(vec![aura_op(
        ctx,
        0,
        Some(Kw::Blocker),
        None,
        AuraSide::Opponent,
    )]))
}

fn restriction_aura(ctx: &crate::ActivationCtx) -> RunResult {
    // EX5-025 / BT25-028's shape: "none of your opponent's Digimon can suspend".
    Ok(crate::OutcomeData::Sequence(vec![aura_op(
        ctx,
        0,
        None,
        Some(Restriction::Suspend),
        AuraSide::Opponent,
    )]))
}

fn own_dp_aura(ctx: &crate::ActivationCtx) -> RunResult {
    // BT4-098's side: the controller's OWN board.
    Ok(crate::OutcomeData::Sequence(vec![aura_op(
        ctx,
        1000,
        None,
        None,
        AuraSide::Own,
    )]))
}

fn attack_unsuspended_aura(ctx: &crate::ActivationCtx) -> RunResult {
    // BT10-016's payload (a "may attack unsuspended Digimon" permission for the window), landed
    // opponent-side so an immunity has something to bar.
    Ok(crate::OutcomeData::Sequence(vec![raw_aura_op(
        ctx.controller,
        0,
        None,
        None,
        Some(AttackUnsuspendedScope::Any),
        AuraSide::Opponent,
    )]))
}

fn small_dp_aura(ctx: &crate::ActivationCtx) -> RunResult {
    // A second, DIFFERENT-magnitude Digimon-sourced aura for the stacking test.
    Ok(crate::OutcomeData::Sequence(vec![aura_op(
        ctx,
        -2000,
        None,
        None,
        AuraSide::Opponent,
    )]))
}

static DP_DIGIMON: CardDef = CardDef {
    effects: &[main_box(dp_aura)],
    ..dgm("T388-DPA")
};
static KEYWORD_DIGIMON: CardDef = CardDef {
    effects: &[main_box(keyword_aura)],
    ..dgm("T388-KWA")
};
static RESTRICT_DIGIMON: CardDef = CardDef {
    effects: &[main_box(restriction_aura)],
    ..dgm("T388-RSA")
};
static OWN_DIGIMON: CardDef = CardDef {
    effects: &[main_box(own_dp_aura)],
    ..dgm("T388-OWN")
};
static AU_DIGIMON: CardDef = CardDef {
    effects: &[main_box(attack_unsuspended_aura)],
    ..dgm("T388-AUA")
};
static DP2_DIGIMON: CardDef = CardDef {
    effects: &[main_box(small_dp_aura)],
    ..dgm("T388-DP2")
};

/// BT21-025/029 ＜Progress＞: "while attacking, your opponent's effects don't affect this Digimon"
/// — the one §15-1-3 immunity carried by a keyword, folded into the gate by
/// `progress_attack_immunity`.
static PROGRESS: CardDef = CardDef {
    properties: &[Property::Progress],
    ..dgm("T388-PRG")
};

/// The same -5000 opponent-side aura, printed on an OPTION card (used from hand, §9-1) — the
/// source-type half of the criterion needs a second card type to discriminate.
static DP_OPTION: CardDef = CardDef {
    number: "T388-DPO",
    name: "T388-DPO",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| dp_aura(ctx),
    })],
    ..CardDef::EMPTY
};

/// p0's aggressor (iid 1) and p1's target (iid 2). p0's turn, so a `TurnScope::OpponentTurn`
/// immunity on p1's card is LIVE — and stops being live the moment the turn passes to p1.
fn board(aggressor: &str, target_top: &str) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 3;
    g.next_iid = 100;
    g.players[0].battle.push(inst(1, &[aggressor]));
    g.players[1].battle.push(inst(2, &[target_top]));
    g.players[0].deck = vec!["T388-PLAIN".into(); 5];
    g.players[1].deck = vec!["T388-PLAIN".into(); 5];
    g
}

fn all_cards() -> Vec<&'static CardDef> {
    vec![
        &PLAIN,
        &IMMUNE_OPP_TURN,
        &IMMUNE_OPTION,
        &IMMUNE_ALL,
        &DP_DIGIMON,
        &KEYWORD_DIGIMON,
        &RESTRICT_DIGIMON,
        &OWN_DIGIMON,
        &AU_DIGIMON,
        &DP2_DIGIMON,
        &PROGRESS,
        &DP_OPTION,
    ]
}

fn attack_window(iid: Iid) -> crate::AttackState {
    crate::AttackStateData {
        attack_id: 1,
        attacker: iid,
        attacker_card: None,
        target_card: None,
        target: crate::AttackTargetData::Player,
        declared_target: None,
        declared_target_card: None,
        ended: false,
        piercing_pending: false,
        by_execute: false,
    }
}

/// The board as it would be read on p1's OWN turn — where a `TurnScope::OpponentTurn` immunity is
/// no longer live. Nothing about the aura changes; only the question's answer does (Q6276).
fn after_immunity_lapses(g: &Game) -> Game {
    let mut g = g.clone();
    g.turn = 1;
    g
}

// ── Q6274 / Q6276: the aura lands, sleeps for the immune recipient, wakes on the lapse ──

#[test]
fn dp_aura_lands_dormant_and_applies_the_moment_the_immunity_lapses() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T388-DPA", "T388-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    assert_eq!(
        g.timed_auras.len(),
        1,
        "Q6274: the aura still LANDS — it is board-scoped and given, just not felt here"
    );
    assert_eq!(
        crate::effective_dp(g, &reg, 2),
        9000,
        "while the immunity holds the aura's -5000 contributes nothing to this recipient"
    );
    assert_eq!(
        crate::effective_dp(&after_immunity_lapses(g), &reg, 2),
        4000,
        "Q6276: the instant the immunity lapses the -5000 applies, with no new processing"
    );
}

#[test]
fn dp_aura_applies_immediately_with_no_immunity() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T388-DPA", "T388-PLAIN"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert_eq!(
        crate::effective_dp(e.committed(), &reg, 2),
        4000,
        "the other half of the pair: without immunity the same aura just applies"
    );
}

// The gate is PER-RECIPIENT: the same aura, in the same read, is dormant for the immune Digimon
// and live for its plain neighbour. An apply-time verdict could not express this.
#[test]
fn one_aura_is_dormant_for_the_immune_recipient_and_live_for_its_neighbour() {
    let reg = Registry::new(all_cards());
    let mut g = board("T388-DPA", "T388-IMMD");
    g.players[1].battle.push(inst(3, &["T388-PLAIN"]));
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    assert_eq!(crate::effective_dp(g, &reg, 2), 9000, "immune: dormant");
    assert_eq!(crate::effective_dp(g, &reg, 3), 4000, "plain: live");
}

#[test]
fn keyword_aura_is_not_had_while_immune_and_is_had_after() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T388-KWA", "T388-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    assert!(
        !crate::has_keyword(g, &reg, 2, Property::Blocker),
        "§15-15-5: 'even if it gains an effect, it isn't considered to HAVE that effect'"
    );
    assert!(
        crate::has_keyword(&after_immunity_lapses(g), &reg, 2, Property::Blocker),
        "Q6276: once affectable again, the Digimon has the keyword without re-granting"
    );
}

#[test]
fn keyword_aura_is_had_immediately_with_no_immunity() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T388-KWA", "T388-PLAIN"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert!(crate::has_keyword(
        e.committed(),
        &reg,
        2,
        Property::Blocker
    ));
}

#[test]
fn restriction_aura_binds_only_once_the_immunity_lapses() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T388-RSA", "T388-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    assert!(
        !crate::restriction_active(g, &reg, 2, Restriction::Suspend),
        "a 'can't suspend' from an effect it is unaffected by does not bind"
    );
    assert!(
        crate::restriction_active(&after_immunity_lapses(g), &reg, 2, Restriction::Suspend),
        "and binds the moment it becomes affectable — the aura was there all along"
    );
}

#[test]
fn restriction_aura_binds_immediately_with_no_immunity() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T388-RSA", "T388-PLAIN"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert!(crate::restriction_active(
        e.committed(),
        &reg,
        2,
        Restriction::Suspend
    ));
}

// ── Source-type discrimination: the provenance carries a card TYPE, and it is read ──

#[test]
fn an_option_sourced_aura_is_dormant_under_option_immunity() {
    let reg = Registry::new(all_cards());
    let mut g = board("T388-PLAIN", "T388-IMMO");
    g.players[0].hand = vec!["T388-DPO".into()];
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
        &[],
    );
    let g = e.committed();
    assert_eq!(g.timed_auras.len(), 1, "the Option's aura landed");
    assert_eq!(
        crate::effective_dp(g, &reg, 2),
        9000,
        "immune to the opponent's OPTION cards: the Option-sourced -5000 is dormant"
    );
}

#[test]
fn a_digimon_sourced_aura_is_live_under_option_immunity() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T388-DPA", "T388-IMMO"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert_eq!(
        crate::effective_dp(e.committed(), &reg, 2),
        4000,
        "immunity to OPTION cards must not swallow a DIGIMON's aura — the recorded source type \
         is the only thing that can tell them apart"
    );
}

// ── §15-1-3 side scoping: your own aura still reaches a Digimon immune to your OPPONENT's ──

#[test]
fn an_own_side_aura_is_never_dormant_for_its_own_side() {
    let reg = Registry::new(all_cards());
    let mut g = board("T388-OWN", "T388-PLAIN");
    // p0's own immune Digimon beside the aggressor: "isn't affected by your opponent's effects"
    // does not bar p0's own aura from landing live on it.
    g.players[0].battle.push(inst(3, &["T388-IMMA"]));
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert_eq!(
        crate::effective_dp(e.committed(), &reg, 3),
        10000,
        "the immunity is to the OPPONENT's effects — its owner's own +1000 aura applies at once"
    );
}

// ── The fail-open contract: no provenance ⇒ never dormant (rule auras and old saves) ──

#[test]
fn an_aura_without_the_provenance_field_deserializes_fail_open() {
    // A save written has no `provenance` key — it must load, resume with
    // `None`, and (below) keep the pre-fix behaviour. Removing the default would break every
    // in-flight aura saved before this change shipped.
    let json = r#"{"id":1,"controller":0,"dp":-5000,"kw":null,"requires_keyword":null,
        "side":"Opponent","until":"ThisTurn"}"#;
    let aura: TimedAura = serde_json::from_str(json).expect("old-shape aura loads");
    assert!(
        aura.provenance.is_none(),
        "absent field must default to no provenance (fail-open)"
    );
    assert_eq!(aura.dp, -5000);
}

#[test]
fn a_provenance_stripped_save_keeps_the_pre_fix_behaviour() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T388-DPA", "T388-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    let prov = g.timed_auras[0]
        .provenance
        .expect("the apply site recorded provenance");
    assert_eq!(prov.granter, 0, "the resolving effect's controller");
    assert_eq!(prov.source_types, EffectTypeSet::of(EffectType::Digimon));
    assert_eq!(
        crate::effective_dp(g, &reg, 2),
        9000,
        "gated with provenance"
    );
    // Round-trip the game through serde, DELETING the new key — the old-save shape.
    let mut v = serde_json::to_value(g).expect("game serializes");
    let auras = v
        .get_mut("timed_auras")
        .and_then(|a| a.as_array_mut())
        .expect("timed_auras serialized");
    for aura in auras {
        assert!(
            aura.as_object_mut()
                .expect("aura is an object")
                .remove("provenance")
                .is_some(),
            "the field was present before stripping"
        );
    }
    let old: Game = serde_json::from_value(v).expect("stripped save loads");
    assert!(old.timed_auras[0].provenance.is_none());
    assert_eq!(
        crate::effective_dp(&old, &reg, 2),
        4000,
        "no provenance ⇒ the gate cannot judge the aura ⇒ the OLD behaviour (it applies even \
         to the immune recipient) — resuming an old save must not change what the board reads"
    );
}

// ── The fourth gateable payload family: the attack-unsuspended permission ──

#[test]
fn attack_unsuspended_aura_permission_is_dormant_while_immune_and_wakes_on_the_lapse() {
    let reg = Registry::new(all_cards());
    // p0's aggressor (iid 1, itself an unsuspended attack target for p1) grants p1's board the
    // permission; p1's iid 2 is immune on p0's turn, iid 3 is plain.
    let mut g = board("T388-AUA", "T388-IMMD");
    g.players[1].battle.push(inst(3, &["T388-PLAIN"]));
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    let live = Reader::new(g, &reg);
    assert!(
        !live.may_attack_unsuspended(2, 1),
        "the permission granted by an effect it is unaffected by is not held (§15-15-5)"
    );
    assert!(
        live.may_attack_unsuspended(3, 1),
        "the plain neighbour holds the same aura's permission in the same read"
    );
    let lapsed = after_immunity_lapses(g);
    assert!(
        Reader::new(&lapsed, &reg).may_attack_unsuspended(2, 1),
        "Q6276: the instant the immunity lapses the landed permission is held, with no re-grant"
    );
}

// ── ＜Progress＞ through the aura path: the keyword-carried immunity gates auras too ──

#[test]
fn an_opponent_aura_is_dormant_for_a_progress_attacker_until_the_attack_ends() {
    let reg = Registry::new(all_cards());
    // p0's ＜Progress＞ Digimon (iid 1) is mid-attack; p1's effect pushes an opponent-side DP
    // aura DURING that window.
    let mut game = board("T388-PRG", "T388-PLAIN");
    game.current_attack = Some(attack_window(1));
    let mut sim = Sim::new(&mut game, &reg, &[]);
    sim.apply_op(
        raw_aura_op(1, -5000, None, None, None, AuraSide::Opponent),
        Some(EffectSource::effect(
            "T388-DPA",
            crate::sim::BoxIdx::Effect(0),
        )),
        1,
        0,
    )
    .expect("no decision");
    assert_eq!(
        game.timed_auras.len(),
        1,
        "the aura lands during the attack window like any other (Q6274)"
    );
    assert_eq!(
        crate::effective_dp(&game, &reg, 1),
        9000,
        "while attacking, the opponent's aura does not affect a ＜Progress＞ Digimon"
    );
    game.current_attack = None; // the attack ends — nothing else about the board changes
    assert_eq!(
        crate::effective_dp(&game, &reg, 1),
        4000,
        "and the moment the window closes the landed -5000 applies (Q6276)"
    );
}

// ── Two auras on one recipient: dormancy is judged per aura, in one read ──

#[test]
fn two_auras_one_dormant_one_live_read_only_the_live_one() {
    let reg = Registry::new(all_cards());
    // Target immune to the opponent's OPTION cards; a Digimon-sourced -2000 aura and an
    // Option-sourced -5000 aura land in the same window.
    let mut g = board("T388-DP2", "T388-IMMO");
    g.players[0].hand = vec!["T388-DPO".into()];
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    crate::cards::common::act_scripted(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
        &[],
    );
    let g = e.committed();
    assert_eq!(g.timed_auras.len(), 2, "both auras landed (Q6274)");
    assert_eq!(
        crate::effective_dp(g, &reg, 2),
        7000,
        "one read: the Option-sourced -5000 is dormant AND the Digimon-sourced -2000 is live — \
         each aura is judged on its own provenance, not on the recipient as a whole"
    );
}
