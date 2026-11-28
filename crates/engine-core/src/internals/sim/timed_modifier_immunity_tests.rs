//! §15-15-5, second clause: a TIMED modifier applied by an effect its target is
//! unaffected by LANDS anyway, contributes nothing while the immunity holds, and starts applying
//! the instant the immunity lapses. Official rulings (BT25-019/059, May 2026):
//!
//! * Q6274 — "Can a card that has an 'effects don't affect' effect be given an effect?"
//!   "Yes, it can. It won't be affected by it, but it can be given an effect."
//! * Q6275 — "If a card is affected by an effect, then it later gains an 'effects don't affect'
//!   effect …?" "As soon as it gains it, it will no longer be affected."
//! * Q6276 — "… then it later loses the 'effects don't affect' effect …?" "It will be affected by
//!   the effect as soon as it can be affected by effects."
//!
//! Q6275 is the ruling that fixes the SHAPE of the fix: the answer changes without anything being
//! applied, so dormancy cannot be a flag stamped when the buff lands. It has to be a question the
//! board read asks every time — which is why the buff carries its effect's provenance and
//! `collect_modifiers` re-asks the §15-1-3 criterion with it.
//!
//! The boundary is tested in both directions, because it is a rule and not a taste: §15-15-5's
//! FIRST clause ("not affected by processing caused by effects") means a deletion or a bounce
//! simply does not happen — there is no later moment for it to happen in, so the one-shot ops must
//! NOT catch up when the immunity lapses.

use super::{EffectSource, Sim};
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
static PLAIN: CardDef = dgm("T369-PLAIN");

fn immune_to_opponent_digimon(_pctx: &PersistentCtx) -> Vec<Modifier> {
    vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
}

/// BT15-047's shape: "[Opponent's Turn] this Digimon isn't affected by the effects of your
/// opponent's Digimon". The `TurnScope` is what makes the immunity LAPSE inside a test without
/// anyone touching the buff — exactly the Q6276 transition.
static IMMUNE_OPP_TURN: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::DpAndKeyword(immune_to_opponent_digimon),
    }],
    ..dgm("T369-IMMD")
};

fn immune_to_opponent_options(_pctx: &PersistentCtx) -> Vec<Modifier> {
    vec![Modifier::Immune(Immunity::OpponentOptionEffects)]
}

/// BT11-093's shape: immune to the opponent's OPTION cards only — a Digimon-sourced modifier must
/// still apply, which is what proves the recorded `source_type` is read and not merely stored.
static IMMUNE_OPTION: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(immune_to_opponent_options),
    }],
    ..dgm("T369-IMMO")
};

// ── p0's aggressor: one `[Main]` box per modifier family, all aimed at every opponent Digimon ──

fn debuff_dp(ctx: &crate::ActivationCtx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(
        ctx.all_digimons(crate::FilterData::opponent_digimon())
            .into_iter()
            .map(|iid| crate::OpData::ModifyDp {
                iid,
                delta: -3000,
                duration: crate::DurationData::Permanent,
            })
            .collect(),
    ))
}

fn grant_blocker(ctx: &crate::ActivationCtx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::GrantKeyword {
            targets: ctx.all_digimons(crate::FilterData::opponent_digimon()),
            keyword: Kw::Blocker,
            duration: crate::DurationData::Permanent,
        },
    ]))
}

fn add_blue(ctx: &crate::ActivationCtx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::AddColor {
            targets: ctx.all_digimons(crate::FilterData::opponent_digimon()),
            colors: vec![Color::Blue],
            duration: crate::DurationData::Permanent,
        },
    ]))
}

fn restrict_attack(ctx: &crate::ActivationCtx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(
        ctx.all_digimons(crate::FilterData::opponent_digimon())
            .into_iter()
            .map(|iid| crate::OpData::Restrict {
                iid,
                restriction: Restriction::Attack,
                duration: crate::DurationData::Permanent,
            })
            .collect(),
    ))
}

fn delete_them(ctx: &crate::ActivationCtx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(
        ctx.all_digimons(crate::FilterData::opponent_digimon())
            .into_iter()
            .map(|iid| crate::OpData::Delete { iid })
            .collect(),
    ))
}

fn bounce_them(ctx: &crate::ActivationCtx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(
        ctx.all_digimons(crate::FilterData::opponent_digimon())
            .into_iter()
            .map(|iid| crate::OpData::ReturnToHand { iid })
            .collect(),
    ))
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

static DP_DIGIMON: CardDef = CardDef {
    effects: &[main_box(debuff_dp)],
    ..dgm("T369-DPD")
};
static KEYWORD_DIGIMON: CardDef = CardDef {
    effects: &[main_box(grant_blocker)],
    ..dgm("T369-KWD")
};
static COLOR_DIGIMON: CardDef = CardDef {
    effects: &[main_box(add_blue)],
    ..dgm("T369-CLR")
};
static RESTRICT_DIGIMON: CardDef = CardDef {
    effects: &[main_box(restrict_attack)],
    ..dgm("T369-RST")
};
static DELETE_DIGIMON: CardDef = CardDef {
    effects: &[main_box(delete_them)],
    ..dgm("T369-DEL")
};
static BOUNCE_DIGIMON: CardDef = CardDef {
    effects: &[main_box(bounce_them)],
    ..dgm("T369-BNC")
};

/// The same −3000 DP, printed on an OPTION card (used from hand, §9-1) — the source-type half of
/// the criterion needs a second card type to have anything to discriminate.
static DP_OPTION: CardDef = CardDef {
    number: "T369-DPO",
    name: "T369-DPO",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| debuff_dp(ctx),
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
    g.players[0].deck = vec!["T369-PLAIN".into(); 5];
    g.players[1].deck = vec!["T369-PLAIN".into(); 5];
    g
}

fn all_cards() -> Vec<&'static CardDef> {
    vec![
        &PLAIN,
        &IMMUNE_OPP_TURN,
        &IMMUNE_OPTION,
        &DP_DIGIMON,
        &KEYWORD_DIGIMON,
        &COLOR_DIGIMON,
        &RESTRICT_DIGIMON,
        &DELETE_DIGIMON,
        &BOUNCE_DIGIMON,
        &DP_OPTION,
    ]
}

fn target(g: &Game) -> &Instance {
    &g.players[1].battle[0]
}

/// The board as it would be read on p1's OWN turn — where a `TurnScope::OpponentTurn` immunity is
/// no longer live. Nothing about the buff changes; only the question's answer does (Q6276).
fn after_immunity_lapses(g: &Game) -> Game {
    let mut g = g.clone();
    g.turn = 1;
    g
}

// ── Q6274 / Q6276: the three continuous families land dormant and wake up on the lapse ──

#[test]
fn dp_debuff_lands_dormant_and_applies_the_moment_the_immunity_lapses() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-DPD", "T369-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    assert_eq!(
        target(g).buffs.len(),
        1,
        "Q6274: the buff still LANDS on an immune Digimon — it is given, just not felt"
    );
    assert_eq!(
        crate::effective_dp(g, &reg, 2),
        9000,
        "and while the immunity holds it contributes nothing"
    );
    assert_eq!(
        crate::effective_dp(&after_immunity_lapses(g), &reg, 2),
        6000,
        "Q6276: the instant the immunity lapses the −3000 applies, with no new processing"
    );
}

#[test]
fn dp_debuff_applies_immediately_with_no_immunity() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-DPD", "T369-PLAIN"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert_eq!(
        crate::effective_dp(e.committed(), &reg, 2),
        6000,
        "the other half of the pair: without immunity the same effect just applies"
    );
}

#[test]
fn granted_keyword_is_not_had_while_immune_and_is_had_after() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-KWD", "T369-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    assert_eq!(target(g).buffs.len(), 1, "the grant lands (Q6274)");
    assert!(
        !crate::has_keyword(g, &reg, 2, Property::Blocker),
        "§15-15-5: 'even if it gains an effect, it isn't considered to HAVE that effect'"
    );
    assert!(
        crate::has_keyword(&after_immunity_lapses(g), &reg, 2, Property::Blocker),
        "Q6276: once affectable again, the Digimon has ＜Blocker＞ without re-granting"
    );
}

#[test]
fn granted_keyword_is_had_immediately_with_no_immunity() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-KWD", "T369-PLAIN"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert!(crate::has_keyword(
        e.committed(),
        &reg,
        2,
        Property::Blocker
    ));
}

// A dormant grant must not be ANNOUNCED either: the log would otherwise claim a keyword every
// board read denies. Same question, one answer.
#[test]
fn a_dormant_keyword_grant_logs_no_keyword_change() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-KWD", "T369-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert!(
        !e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::KeywordChanged { .. })),
        "a keyword the card is not considered to have must not be reported as gained"
    );
}

#[test]
fn added_colour_is_dormant_while_immune_and_live_after() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-CLR", "T369-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    assert!(
        !crate::effective_colors(g, &reg, 2).contains(&Color::Blue),
        "a colour added by an effect it is unaffected by is not one of its colours"
    );
    assert!(
        crate::effective_colors(&after_immunity_lapses(g), &reg, 2).contains(&Color::Blue),
        "Q6276: the same landed buff colours it the moment the immunity lapses"
    );
}

#[test]
fn added_colour_is_live_immediately_with_no_immunity() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-CLR", "T369-PLAIN"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert!(crate::effective_colors(e.committed(), &reg, 2).contains(&Color::Blue));
}

#[test]
fn a_restriction_binds_only_once_the_immunity_lapses() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-RST", "T369-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    assert!(
        !crate::restriction_active(g, &reg, 2, Restriction::Attack),
        "a 'can't attack' from an effect it is unaffected by does not bind"
    );
    assert!(
        crate::restriction_active(&after_immunity_lapses(g), &reg, 2, Restriction::Attack),
        "and binds the moment it becomes affectable — the buff was there all along"
    );
}

#[test]
fn a_restriction_binds_immediately_with_no_immunity() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-RST", "T369-PLAIN"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert!(crate::restriction_active(
        e.committed(),
        &reg,
        2,
        Restriction::Attack
    ));
}

// ── The boundary: §15-15-5's FIRST clause. One-shot processing does not happen, and does not
// happen later either. A dormancy model that treated every op alike would invent a rule. ──

#[test]
fn a_deletion_barred_by_immunity_does_not_happen_later() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-DEL", "T369-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    assert_eq!(g.players[1].battle.len(), 1, "the deletion did not happen");
    assert!(
        target(g).buffs.is_empty(),
        "and nothing was stored to make it happen later — a deletion is a PROCESSING (first \
         clause), not a modifier waiting for its moment"
    );
    let after = after_immunity_lapses(g);
    assert_eq!(
        after.players[1].battle.len(),
        1,
        "§15-15-5 first clause: the processing was not deferred, it never occurred"
    );
}

#[test]
fn a_bounce_barred_by_immunity_does_not_happen_later() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-BNC", "T369-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    assert_eq!(g.players[1].battle.len(), 1, "the bounce did not happen");
    assert!(
        target(g).buffs.is_empty(),
        "nothing was stored to replay it"
    );
    assert!(
        g.players[1].hand.is_empty(),
        "and it is not in hand after the immunity lapses either"
    );
}

#[test]
fn the_same_deletion_lands_with_no_immunity() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-DEL", "T369-PLAIN"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert!(
        e.committed().players[1].battle.is_empty(),
        "the fixture really can delete — the pair above measures immunity, not a broken board"
    );
}

// ── Source-type discrimination: the provenance carries a card TYPE, and it is read ──

#[test]
fn an_option_sourced_debuff_is_dormant_under_option_immunity() {
    let reg = Registry::new(all_cards());
    let mut g = board("T369-PLAIN", "T369-IMMO");
    g.players[0].hand = vec!["T369-DPO".into()];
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
    assert_eq!(target(g).buffs.len(), 1, "the Option's buff landed");
    assert_eq!(
        crate::effective_dp(g, &reg, 2),
        9000,
        "immune to the opponent's OPTION cards: the Option-sourced −3000 is dormant"
    );
}

#[test]
fn a_digimon_sourced_debuff_is_live_under_option_immunity() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-DPD", "T369-IMMO"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert_eq!(
        crate::effective_dp(e.committed(), &reg, 2),
        6000,
        "immunity to OPTION cards must not swallow a DIGIMON's effect — the recorded source type \
         is the only thing that can tell them apart"
    );
}

// ── §15-1-3 side scoping: your own effects still reach a Digimon immune to your OPPONENT's ──

#[test]
fn an_own_side_debuff_is_never_dormant() {
    let reg = Registry::new(all_cards());
    let mut game = board("T369-PLAIN", "T369-IMMD");
    // p1's own aggressor, and p1's own immune Digimon as its (own-side) victim. It is p0's turn,
    // so reaching this through `Action::ActivateMain` would need a turn pass first; the op is
    // applied directly with p1 as the effect's CONTROLLER, which is the only input that matters.
    game.players[1].battle.push(inst(3, &["T369-DPD"]));
    let mut sim = Sim::new(&mut game, &reg, &[]);
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 2,
            delta: -3000,
            duration: crate::DurationData::Permanent,
        },
        Some(EffectSource::effect(
            "T369-DPD",
            crate::sim::BoxIdx::Effect(0),
        )),
        1,
        0,
    )
    .expect("no decision");
    assert_eq!(
        crate::effective_dp(&game, &reg, 2),
        6000,
        "the immunity is to the OPPONENT's effects — its owner's own debuff applies at once"
    );
}

// ── Q6275: the buff landed first, the immunity arrived after ──

#[test]
fn immunity_acquired_after_the_buff_silences_it() {
    let reg = Registry::new(all_cards());
    // p1's turn: the `TurnScope::OpponentTurn` immunity is NOT live, so the debuff applies.
    let mut g = board("T369-DPD", "T369-IMMD");
    g.turn = 1;
    let mut game = g;
    let mut sim = Sim::new(&mut game, &reg, &[]);
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 2,
            delta: -3000,
            duration: crate::DurationData::Permanent,
        },
        Some(EffectSource::effect(
            "T369-DPD",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no decision");
    assert_eq!(
        crate::effective_dp(&game, &reg, 2),
        6000,
        "no immunity when it landed: it applies"
    );
    game.turn = 0; // the opponent's turn begins — the immunity turns on
    assert_eq!(
        crate::effective_dp(&game, &reg, 2),
        9000,
        "Q6275: 'as soon as it gains the effect, it will no longer be affected' — the answer is a \
         live read, so a buff that already applied stops applying"
    );
}

// ── death-cause display: a dormant reduction is not a cause of death ──

/// The reduction landed but is dormant, so it is not why anything died. Naming it would accuse a
/// card over an effect §15-15-5 says the Digimon "isn't considered to have" (Q6274) — and the
/// player would read a dialog blaming a card whose effect the board is visibly ignoring.
#[test]
fn a_dormant_reduction_is_not_named_as_a_cause_of_death() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-DPD", "T369-IMMD"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let g = e.committed();
    assert_eq!(
        g.dp_attribution.len(),
        1,
        "the attribution is still recorded — it becomes the right answer the moment the immunity \
         lapses, so it must not be dropped at apply time either"
    );
    assert!(
        crate::state::dp_reducers(g, &reg, 2).is_empty(),
        "but while the reduction is dormant it is not a cause of anything"
    );
    assert_eq!(
        crate::state::dp_reducers(&after_immunity_lapses(g), &reg, 2),
        vec!["T369-DPD".to_string()],
        "and it becomes the cause the instant it starts applying (Q6276)"
    );
}

#[test]
fn a_live_reduction_is_named_as_a_cause_of_death() {
    let reg = Registry::new(all_cards());
    let mut e = Engine::new(board("T369-DPD", "T369-PLAIN"), &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert_eq!(
        crate::state::dp_reducers(e.committed(), &reg, 2),
        vec!["T369-DPD".to_string()],
        "the other half of the pair: without immunity the reducer is named"
    );
}

/// Q6275 for the display side: the reduction was live when it landed and the dialog would have
/// named it; the immunity arrives later, and it must stop being an answer with nothing applied.
#[test]
fn a_reduction_silenced_by_later_immunity_stops_being_a_cause() {
    let reg = Registry::new(all_cards());
    let mut game = board("T369-DPD", "T369-IMMD");
    game.turn = 1; // p1's turn: the `[Opponent's Turn]` immunity is not live yet
    let mut sim = Sim::new(&mut game, &reg, &[]);
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 2,
            delta: -3000,
            duration: crate::DurationData::Permanent,
        },
        Some(EffectSource::effect(
            "T369-DPD",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no decision");
    assert_eq!(
        crate::state::dp_reducers(&game, &reg, 2).len(),
        1,
        "live: a cause"
    );
    game.turn = 0; // the opponent's turn begins — the immunity turns on
    assert!(
        crate::state::dp_reducers(&game, &reg, 2).is_empty(),
        "Q6275: it stopped affecting the Digimon, so it stopped being why the Digimon could die"
    );
}

// ── ＜Progress＞: the one immunity that is a keyword, and the one whose window closes by itself ──

/// BT21-025/029 ＜Progress＞: "while attacking, your opponent's effects don't affect this Digimon."
static PROGRESS: CardDef = CardDef {
    properties: &[Property::Progress],
    ..dgm("T369-PRG")
};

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

/// The apply sites used to enforce ＜Progress＞ themselves; now that they land the buff instead,
/// the READ has to enforce it — or converting them would have quietly deleted this immunity.
/// The window closes on its own (the attack ends), which is the Q6276 transition with no card
/// leaving and no duration expiring.
#[test]
fn a_debuff_during_a_progress_attack_is_dormant_until_the_attack_ends() {
    let mut cards = all_cards();
    cards.push(&PROGRESS);
    let reg = Registry::new(cards);
    let mut game = board("T369-PRG", "T369-PLAIN");
    game.current_attack = Some(attack_window(1));
    let mut sim = Sim::new(&mut game, &reg, &[]);
    // p1's Digimon effect debuffs the ＜Progress＞ attacker mid-attack.
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 1,
            delta: -3000,
            duration: crate::DurationData::Permanent,
        },
        Some(EffectSource::effect(
            "T369-DPD",
            crate::sim::BoxIdx::Effect(0),
        )),
        1,
        0,
    )
    .expect("no decision");
    assert_eq!(
        game.players[0].battle[0].buffs.len(),
        1,
        "the buff lands during the attack window like any other (Q6274)"
    );
    assert_eq!(
        crate::effective_dp(&game, &reg, 1),
        9000,
        "while attacking, the opponent's effect does not affect a ＜Progress＞ Digimon"
    );
    game.current_attack = None; // the attack ends — nothing else about the board changes
    assert_eq!(
        crate::effective_dp(&game, &reg, 1),
        6000,
        "and the moment the window closes the landed −3000 applies (Q6276)"
    );
}

#[test]
fn the_same_debuff_applies_at_once_to_a_non_progress_attacker() {
    let mut cards = all_cards();
    cards.push(&PROGRESS);
    let reg = Registry::new(cards);
    let mut game = board("T369-PLAIN", "T369-PLAIN");
    game.current_attack = Some(attack_window(1));
    let mut sim = Sim::new(&mut game, &reg, &[]);
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 1,
            delta: -3000,
            duration: crate::DurationData::Permanent,
        },
        Some(EffectSource::effect(
            "T369-DPD",
            crate::sim::BoxIdx::Effect(0),
        )),
        1,
        0,
    )
    .expect("no decision");
    assert_eq!(
        crate::effective_dp(&game, &reg, 1),
        6000,
        "no ＜Progress＞: an attack window confers no immunity at all"
    );
}

/// ＜Progress＞ on a Digimon that is NOT the attacker confers nothing — the gate reads the attack
/// window, not merely the keyword. Without this, `current_attack.is_some()` would pass every test
/// above while handing every ＜Progress＞ card blanket immunity during anyone's attack.
#[test]
fn progress_on_a_digimon_that_is_not_attacking_is_no_immunity() {
    let mut cards = all_cards();
    cards.push(&PROGRESS);
    let reg = Registry::new(cards);
    let mut game = board("T369-PLAIN", "T369-PRG");
    game.current_attack = Some(attack_window(1)); // p0's OTHER Digimon is the attacker
    let mut sim = Sim::new(&mut game, &reg, &[]);
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 2,
            delta: -3000,
            duration: crate::DurationData::Permanent,
        },
        Some(EffectSource::effect(
            "T369-DPD",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no decision");
    assert_eq!(crate::effective_dp(&game, &reg, 2), 6000);
}

// ── Aging: dormant is not paused ──

#[test]
fn a_dormant_buff_ages_and_can_expire_without_ever_applying() {
    let reg = Registry::new(all_cards());
    let mut game = board("T369-DPD", "T369-IMMD");
    let mut sim = Sim::new(&mut game, &reg, &[]);
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 2,
            delta: -3000,
            duration: crate::DurationData::ThisTurn,
        },
        Some(EffectSource::effect(
            "T369-DPD",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no decision");
    assert_eq!(crate::effective_dp(&game, &reg, 2), 9000, "dormant now");
    // p0 passes: the turn ends, `ThisTurn` buffs age out, and p1's turn (where the immunity is
    // not live) begins with nothing left to apply.
    let mut e = Engine::new(game, &reg);
    crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
    let g = e.committed();
    assert_eq!(g.turn, 1, "it is now p1's turn — the immunity has lapsed");
    assert!(
        target(g).buffs.is_empty(),
        "Q6276 is 'starts applying immediately', not 'the clock was paused': a dormant buff ages \
         normally and simply misses its chance"
    );
    assert_eq!(crate::effective_dp(g, &reg, 2), 9000);
}

// Friendly protection does not suppress its own grant.
#[test]
fn friendly_immunity_suppresses_opposing_modifiers_on_both_sides() {
    let reg = Registry::new(all_cards());
    let mut g = board("T369-DPD", "T369-PLAIN");
    for (owner, opponent) in [(0usize, 1usize), (1, 0)] {
        let inst = &mut g.players[owner].battle[0];
        inst.buffs.push(Buff::from_effect(
            BuffKind::Immune(Immunity::OpponentAllEffects),
            crate::DurationData::Permanent,
            Some(EffectProvenance {
                source_iid: Some(inst.iid),
                granter: owner,
                source_types: EffectTypeSet::of(EffectType::Digimon),
            }),
        ));
        for kind in [BuffKind::Keyword(Kw::Blocker), BuffKind::Dp(-1000)] {
            inst.buffs.push(Buff::from_effect(
                kind,
                crate::DurationData::Permanent,
                Some(EffectProvenance {
                    source_iid: None,
                    granter: opponent,
                    source_types: EffectTypeSet::of(EffectType::Digimon),
                }),
            ));
        }
    }
    for iid in [1, 2] {
        assert_eq!(crate::effective_dp(&g, &reg, iid), 9000);
        assert!(!crate::has_keyword(&g, &reg, iid, Property::Blocker));
    }
}

// ── Provenance plumbing: what the ops record, and what an old save carries ──

/// A save written before the provenance field existed must load and FAIL OPEN. `None` means both
/// "the rules made this buff" and "we cannot know", and both must apply normally — fail-closed
/// would silence every rule buff sitting on an immune card.
#[test]
fn a_buff_without_provenance_deserialises_and_applies() {
    let old = r#"{"keyword_id":0,"kind":{"Dp":-3000},"duration":"Permanent"}"#;
    let buff: Buff = serde_json::from_str(old).expect("old-shape Buff still loads");
    assert!(buff.effect_provenance().is_none(), "fail-open provenance");
    let reg = Registry::new(all_cards());
    let mut g = board("T369-DPD", "T369-IMMD");
    g.players[1].battle[0].buffs.push(buff);
    assert_eq!(
        crate::effective_dp(&g, &reg, 2),
        6000,
        "an unattributable buff is not evidence of an opponent's effect — do not swallow it"
    );
}

/// The apply path must record the provenance the gate needs; a site that forgot would fail open
/// and every dormancy test above would go green for the wrong reason on the NEXT op added. This
/// asserts the recorded pair directly, at the one funnel.
#[test]
fn an_op_applied_buff_records_the_resolving_effects_side_and_type() {
    let reg = Registry::new(all_cards());
    let mut game = board("T369-DPD", "T369-PLAIN");
    let mut sim = Sim::new(&mut game, &reg, &[]);
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 2,
            delta: -3000,
            duration: crate::DurationData::Permanent,
        },
        Some(EffectSource::effect(
            "T369-DPD",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no decision");
    assert_eq!(
        game.players[1].battle[0].buffs[0].effect_provenance(),
        Some(EffectProvenance {
            source_iid: None,
            granter: 0,
            source_types: EffectTypeSet::of(EffectType::Digimon),
        }),
    );
}

/// An op applied with NO resolving effect (`source: None`) records nothing — the same answer
/// `immune_to_current_effect` gives such a call.
#[test]
fn a_rule_driven_op_records_no_provenance() {
    let reg = Registry::new(all_cards());
    let mut game = board("T369-DPD", "T369-PLAIN");
    let mut sim = Sim::new(&mut game, &reg, &[]);
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 2,
            delta: -3000,
            duration: crate::DurationData::Permanent,
        },
        None,
        0,
        0,
    )
    .expect("no decision");
    assert!(
        game.players[1].battle[0].buffs[0]
            .effect_provenance()
            .is_none()
    );
}
