//! §15-15-5: "Even if it 'gains' an effect, it isn't considered to HAVE that effect."
//! A GRANTED triggered box must not ACTIVATE while its recipient is immune to the GRANTER's
//! effects. Official rulings: Q5014/Q5015 (EX10-008 MetalGreymon) and Q4587 (BT21-077 Regulusmon)
//! — "You can give that effect to such Digimon, but if the Digimon isn't affected by effects upon
//! the trigger timing, the gained effect won't trigger."
//!
//! Two halves of the rule, and both are tested here because they pull in opposite directions:
//! the grant still LANDS on an immune card (Q5014), and the box still does not FIRE (Q5015). So
//! the whole check lives at activation time — immunity acquired only AFTER the grant (Q5015:
//! BT16-048 TyrantKabuterimon becomes immune the moment it suspends) stops the box just the same.
//!
//! Three grant paths converge on `PendingEffect`; each gets an immune/not-immune pair:
//!   1. `Op::GrantEffect` → `Instance::installed`   (EX10-008's forced attack, real card)
//!   2. `CardDef::granted_board_effects`            (BT8-031 FrosVelgrmon, real card)
//!   3. `TimedAura.effect`                          (EX1-068 Ice Wall!, real card)
//!
//! Path 3's granted body is authored `ActiveAt::Top` (not `Granted`), so its pair is ALSO the
//! guard against writing the gate as `eff.active_at == ActiveAt::Granted`: that spelling would
//! let the aura path through silently, and only these two tests would notice.
//!
//! The pairs are what makes the granter SIDE load-bearing rather than merely stored: a path that
//! recorded `None` fails open, so the immune half of every pair goes red on a missing side.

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

/// The plain recipient / under-card: no immunity, no effects of its own.
static PLAIN: CardDef = dgm("T368-PLAIN");

/// "[All Turns] This Digimon isn't affected by the effects of your opponent's Digimon" with NO
/// gate — BT15-047/BT16-048's shape minus the suspend condition, so a test can hold the immunity
/// still while the trigger timing is the only thing that moves.
fn immune_to_opponent_digimon(_pctx: &PersistentCtx) -> Vec<Modifier> {
    vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
}
static IMMUNE_DIGIMON: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(immune_to_opponent_digimon),
    }],
    ..dgm("T368-IMMD")
};

/// The BT19-089 "Red Card" shape: immune to the opponent's OPTION cards only — the immunity that
/// matches path 3's donor (EX1-068 Ice Wall! is an Option), and that must NOT block a Digimon
/// donor.
fn immune_to_opponent_options(_pctx: &PersistentCtx) -> Vec<Modifier> {
    vec![Modifier::Immune(Immunity::OpponentOptionEffects)]
}
static IMMUNE_OPTION: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(immune_to_opponent_options),
    }],
    ..dgm("T368-IMMO")
};

/// An inert security card: a Tamer is trashed on a check (§13-1-8-2), so no security battle and
/// no pause to script.
static SEC_TAMER: CardDef = CardDef {
    number: "T368-SEC",
    name: "T368-SEC",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// The path-1 donor: its granted box is "[When Attacking] trash this Digimon's top digivolution
/// card" (BT8-031's body, delivered by an `Op::GrantEffect` install instead of a board grant).
/// The observable is the RECIPIENT's own stack, which the attack itself never touches.
fn granted_trash_own_digivolution(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(crate::OutcomeData::Nothing);
    };
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::TrashTopDigivolution {
            iid: me.clone(),
            count: 1,
        },
    ]))
}
static DONOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Granted,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| granted_trash_own_digivolution(ctx),
        },
    )],
    ..dgm("T368-DONOR")
};

/// The same body declared `[Once Per Turn]`, so §15-14-1 records a use when it activates — the
/// only way to see whether a box barred by immunity nonetheless spent its one use for the turn.
static DONOR_OPT: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Granted,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| granted_trash_own_digivolution(ctx),
        },
    )],
    ..dgm("T368-DONOROPT")
};

/// p0's attacker (iid 1) carries `donor`'s granted `[When Attacking]` box, installed by `granter`,
/// over one digivolution card. p1 holds three inert security cards for the attack to check.
fn installed_grant_board(recipient_top: &str, granter: Option<Pid>, donor: &str) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 3;
    g.next_iid = 100;
    let mut rec = inst(1, &["T368-PLAIN", recipient_top]);
    rec.installed.push(Installed {
        display_origin: None,
        id: 0,
        source: donor.into(),
        effect_idx: 0,
        expires: crate::DurationData::Permanent,
        granter,
        granted_source: None,
    });
    g.players[0].battle.push(rec);
    g.players[0].deck = vec!["T368-PLAIN".into(); 5];
    g.players[1].deck = vec!["T368-PLAIN".into(); 5];
    g.players[1].security = vec![SecCard::down("T368-SEC".into()); 3];
    g
}

/// The §15-14-1 tracker key for a granted box resolving on `iid` — `(acting instance, the card
/// the box is printed on, effect index)`.
fn opt_uses(g: &Game, iid: Iid, donor: &str) -> u8 {
    g.used_counts
        .iter()
        .find(|((origin, card, index), _)| matches!(origin, crate::state::EffectOrigin::Granted { host, .. } | crate::state::EffectOrigin::BoardGrant { host, .. } if *host == iid) && card == donor && *index == 0)
        .map(|(_, count)| count)
        .copied()
        .unwrap_or(0)
}

fn under_card_count(g: &Game, iid: Iid) -> usize {
    g.players
        .iter()
        .flat_map(|p| p.battle.iter())
        .find(|i| i.iid == iid)
        .map(|i| i.stack().len().saturating_sub(1))
        .unwrap_or(0)
}

fn any_granted_activation(e: &Engine) -> bool {
    e.events()
        .iter()
        .any(|ev| matches!(ev, ClientEvent::EffectActivated { granted: true, .. }))
}

// ── path 1: `Op::GrantEffect` → `Instance::installed` ──

// Q5015's exact shape: the box was installed while the recipient was NOT immune, and the
// recipient becomes immune only by suspending to declare the attack (§11-2 suspends before
// `[When Attacking]` fires). The gained box must not activate.
#[test]
fn installed_grant_does_not_activate_on_a_recipient_immune_to_the_granter() {
    let reg = Registry::new(vec![&PLAIN, &IMMUNE_DIGIMON, &DONOR, &SEC_TAMER]);
    let g = installed_grant_board("T368-IMMD", Some(1), "T368-DONOR");
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(
        under_card_count(e.committed(), 1),
        1,
        "the opponent-granted box must not activate on an immune recipient (Q5014/Q5015)"
    );
    assert!(
        !any_granted_activation(&e),
        "a box that does not activate must not log an EffectActivated either"
    );
    assert!(
        e.committed().players[0].battle[0]
            .installed
            .iter()
            .any(|i| i.source == "T368-DONOR"),
        "the grant itself still LANDS on an immune card (Q5014) — only its activation is barred"
    );
}

// The other half of the pair: the identical board with a non-immune recipient DOES fire, so the
// test above is measuring the immunity and not a broken fixture.
#[test]
fn installed_grant_activates_on_a_recipient_with_no_immunity() {
    let reg = Registry::new(vec![&PLAIN, &IMMUNE_DIGIMON, &DONOR, &SEC_TAMER]);
    let g = installed_grant_board("T368-PLAIN", Some(1), "T368-DONOR");
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(
        under_card_count(e.committed(), 1),
        0,
        "no immunity: the granted [When Attacking] trashes the recipient's digivolution card"
    );
    assert!(
        any_granted_activation(&e),
        "and it is logged as an activation"
    );
}

// §15-1-3: the immunity is to the OPPONENT's effects. The same immune recipient holding the same
// box granted by its OWN controller must still activate it — the gate reads the GRANTER's side,
// not the run's controller (which is the recipient either way).
#[test]
fn own_side_grant_is_not_blocked_by_immunity_to_opponent_effects() {
    let reg = Registry::new(vec![&PLAIN, &IMMUNE_DIGIMON, &DONOR, &SEC_TAMER]);
    let g = installed_grant_board("T368-IMMD", Some(0), "T368-DONOR");
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(
        under_card_count(e.committed(), 1),
        0,
        "your own effects still affect a Digimon immune to your OPPONENT's effects"
    );
}

// A record predating the granter field (`None`) must fail OPEN: an old paused save resumes with
// exactly the behaviour it had when it was written, rather than silently losing a trigger.
#[test]
fn unknown_granter_fails_open() {
    let reg = Registry::new(vec![&PLAIN, &IMMUNE_DIGIMON, &DONOR, &SEC_TAMER]);
    let g = installed_grant_board("T368-IMMD", None, "T368-DONOR");
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(
        under_card_count(e.committed(), 1),
        0,
        "an unknown granter side is not evidence of an opponent's effect — do not swallow the box"
    );
}

// §15-14-1 counts a USE when an effect activates — so a box that never activates must not spend
// one. Without this assertion the gate could sit one line too late (after `bump_use`) and every
// other test here would still pass: the ops would be skipped, nothing would be logged, and only
// the invisible per-turn tracker would have been charged for an effect that never happened.
#[test]
fn a_box_barred_by_immunity_spends_no_once_per_turn_use() {
    let reg = Registry::new(vec![&PLAIN, &IMMUNE_DIGIMON, &DONOR_OPT, &SEC_TAMER]);
    let g = installed_grant_board("T368-IMMD", Some(1), "T368-DONOROPT");
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(
        under_card_count(e.committed(), 1),
        1,
        "the box is barred (the pair above); this test is about what that costs"
    );
    assert_eq!(
        opt_uses(e.committed(), 1, "T368-DONOROPT"),
        0,
        "nothing activated, so §15-14-1 has nothing to count — the [Once Per Turn] use must still \
         be available if the immunity lapses later this turn"
    );
}

// The control: the same `[Once Per Turn]` box on a recipient with no immunity both fires AND
// records its use, so the assertion above is measuring the gate and not a tracker that never
// records anything for a granted box.
#[test]
fn a_box_that_activates_does_spend_its_once_per_turn_use() {
    let reg = Registry::new(vec![&PLAIN, &IMMUNE_DIGIMON, &DONOR_OPT, &SEC_TAMER]);
    let g = installed_grant_board("T368-PLAIN", Some(1), "T368-DONOROPT");
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(under_card_count(e.committed(), 1), 0, "it activated");
    assert_eq!(
        opt_uses(e.committed(), 1, "T368-DONOROPT"),
        1,
        "and an activation is exactly what §15-14-1 counts"
    );
}

// Path 1 end to end on the ruling's own card: EX10-008 grants "[Start of Your Main Phase] This
// Digimon attacks" to an opponent's Digimon that isn't affected by opponent Digimon effects. The
// grant lands (Q5014); the forced attack never happens (Q5015), so our security is untouched.
#[test]
fn ex10_008_forced_attack_never_fires_on_an_immune_grantee() {
    let reg = Registry::new(vec![
        &crate::cards::card_ex10_008::CARD,
        &PLAIN,
        &IMMUNE_DIGIMON,
        &SEC_TAMER,
    ]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 5;
    g.memory = 7; // EX10-008's play cost
    g.next_iid = 100;
    g.players[0].hand = vec!["EX10-008".into()];
    g.players[0].deck = vec!["T368-PLAIN".into(); 6];
    g.players[1].deck = vec!["T368-PLAIN".into(); 6];
    g.players[0].security = vec![SecCard::down("T368-SEC".into()); 3];
    g.players[1].battle.push(inst(2, &["T368-IMMD"]));
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::PlayFromHand { player: 0, idx: 0 },
        &[Answer::Iids(vec![2])],
    );
    assert!(
        e.committed().players[1].battle[0]
            .installed
            .iter()
            .any(|i| i.source == "EX10-008"),
        "Q5014: the box may be given to a Digimon that isn't affected by effects"
    );
    // Hand the turn over: the grantee's own Main phase starts, which is the box's timing.
    crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
    let c = e.committed();
    assert_eq!(
        c.players[0].security.len(),
        3,
        "the immune grantee was never forced to attack, so nothing checked our security"
    );
    assert!(
        !c.players[1].battle[0].suspended,
        "and it never suspended for an attack it must not make"
    );
    assert!(!any_granted_activation(&e));
}

// ── Q5015's timing: immunity acquired AFTER the grant ──

static GRANT_PICK: PromptRef = PromptRef::new(
    "Choose 1 of your opponent's Digimon to give \"[When Attacking] Trash the top digivolution card of this Digimon\"",
    "「アタック時、進化元を上から1枚破棄する」を与える相手のデジモンを1体選ぶ",
    "選擇要賦予「攻擊時 廢除此數碼寶貝進化元最上方的卡」的對方數碼寶貝 1 隻",
    "选择要赋予「攻击时 丢弃此数码宝贝进化源最上方的卡」的对方数码宝贝 1 只",
);

/// A `[Main]` that hands the opponent's Digimon this card's granted box through the REAL
/// `Op::GrantEffect` — so the granter side is recorded by the engine (`Installed.granter`),
/// not hand-placed by the fixture.
fn main_grant_to_opponent(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(crate::FilterData::opponent_digimon(), false, &GRANT_PICK)?
    else {
        return Ok(crate::OutcomeData::Nothing);
    };
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::GrantEffect {
            targets: vec![target],
            source: "T368-GIVER".into(),
            effect_idx: 0,
            expires: crate::cards::common::until_their_turn_end(ctx),
        },
    ]))
}
static GIVER: CardDef = CardDef {
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_trash_own_digivolution(ctx),
            },
        ),
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_grant_to_opponent(ctx),
            },
        ),
    ],
    ..dgm("T368-GIVER")
};

/// p0's GIVER faces `recipient_top` on p1's board. p0 grants during its own turn, then passes;
/// p1 attacks with the recipient, which suspends it.
fn dynamic_timing_board(recipient_top: &str) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 3;
    g.next_iid = 100;
    g.players[0].battle.push(inst(10, &["T368-GIVER"]));
    g.players[1]
        .battle
        .push(inst(1, &["T368-PLAIN", recipient_top]));
    g.players[0].deck = vec!["T368-PLAIN".into(); 6];
    g.players[1].deck = vec!["T368-PLAIN".into(); 6];
    g.players[0].security = vec![SecCard::down("T368-SEC".into()); 3];
    g
}

// Q5015 itself, on the card the ruling names: BT16-048 TyrantKabuterimon is immune to opponent
// Digimon effects ONLY while suspended. The grant is applied by the engine while it stands
// unsuspended — nothing bars it, and it is recorded with the granting side — and the immunity
// arrives later, when declaring an attack suspends it (§11-2 suspends before `[When Attacking]`).
// This is the line between "blocked at grant time" (wrong) and "blocked at trigger time" (right):
// a grant-time check would have let this box fire.
#[test]
fn immunity_acquired_after_the_grant_still_bars_the_box() {
    let reg = Registry::new(vec![
        &PLAIN,
        &GIVER,
        &SEC_TAMER,
        &crate::cards::card_bt16_048::CARD,
    ]);
    let mut e = Engine::new(dynamic_timing_board("BT16-048"), &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::ActivateMain { iid: 10 },
        &[Answer::Iids(vec![1])],
    );
    let c = e.committed();
    assert!(
        !c.players[1].battle[0].suspended
            && !crate::state::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
        "at grant time the recipient stands unsuspended and is NOT immune — otherwise this test \
         would only be repeating the static-immunity one"
    );
    assert!(
        c.players[1].battle[0]
            .installed
            .iter()
            .any(|i| i.source == "T368-GIVER" && i.granter == Some(0)),
        "the engine's own crate::OpData::GrantEffect landed the box and recorded who granted it"
    );
    // Hand the turn over and attack: the §11-2 declaration suspends the recipient, and only then
    // does BT16-048's [All Turns] immunity switch on.
    crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    let c = e.committed();
    assert!(
        c.players[1].battle[0].suspended,
        "it suspended to declare the attack — that is what makes it immune"
    );
    assert!(
        c.players[1].battle[0]
            .installed
            .iter()
            .any(|i| i.source == "T368-GIVER"),
        "the box is still HELD at the trigger — barred, not quietly expired over the handover \
         (a duration that lapsed at the turn flip made this test pass for the wrong reason once)"
    );
    assert_eq!(
        under_card_count(c, 1),
        1,
        "Q5015: immunity acquired AFTER the grant still bars the gained box"
    );
    assert!(!any_granted_activation(&e));
}

// The control on the same timeline: a recipient that never becomes immune runs the gained box at
// exactly the point the test above expects it to be barred.
#[test]
fn a_recipient_that_never_becomes_immune_runs_the_box_on_the_same_timeline() {
    let reg = Registry::new(vec![
        &PLAIN,
        &GIVER,
        &SEC_TAMER,
        &crate::cards::card_bt16_048::CARD,
    ]);
    let mut e = Engine::new(dynamic_timing_board("T368-PLAIN"), &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::ActivateMain { iid: 10 },
        &[Answer::Iids(vec![1])],
    );
    crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(
        under_card_count(e.committed(), 1),
        0,
        "same grant, same turn handover, same attack — only the immunity differs"
    );
}

// ── path 2: `CardDef::granted_board_effects` ──

/// p1's BT8-031 grants "[Opponent's Turn] all your opponent's Digimon gain '[When Attacking]
/// trash the bottom digivolution card of this Digimon'" — live on p0's turn, so p0's attacker
/// (iid 1) is the recipient.
fn board_grant_board(recipient_top: &str) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 3;
    g.next_iid = 100;
    g.players[0]
        .battle
        .push(inst(1, &["T368-PLAIN", recipient_top]));
    g.players[1].battle.push(inst(2, &["BT8-031"]));
    g.players[0].deck = vec!["T368-PLAIN".into(); 5];
    g.players[1].deck = vec!["T368-PLAIN".into(); 5];
    g.players[1].security = vec![SecCard::down("T368-SEC".into()); 3];
    g
}

#[test]
fn board_grant_does_not_activate_on_a_recipient_immune_to_the_granter() {
    let reg = Registry::new(vec![
        &crate::cards::card_bt8_031::CARD,
        &PLAIN,
        &IMMUNE_DIGIMON,
        &SEC_TAMER,
    ]);
    let mut e = Engine::new(board_grant_board("T368-IMMD"), &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(
        under_card_count(e.committed(), 1),
        1,
        "a BOARD-granted box is gained the same way — an immune recipient does not have it"
    );
    assert!(!any_granted_activation(&e));
}

#[test]
fn board_grant_activates_on_a_recipient_with_no_immunity() {
    let reg = Registry::new(vec![
        &crate::cards::card_bt8_031::CARD,
        &PLAIN,
        &IMMUNE_DIGIMON,
        &SEC_TAMER,
    ]);
    let mut e = Engine::new(board_grant_board("T368-PLAIN"), &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(
        under_card_count(e.committed(), 1),
        0,
        "no immunity: FrosVelgrmon's granted [When Attacking] trashes the attacker's under-card"
    );
}

// ── path 3: `TimedAura.effect` (the `ActiveAt::Top` granted body) ──

/// p1 plays EX1-068 Ice Wall!: every p0 Digimon gains "[When Attacking] Lose 2 memory" for the
/// window. The aura is built directly — the point under test is the granted body's ACTIVATION,
/// not the Option's own `[Main]`.
fn timed_aura_board(recipient_top: &str) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0]
        .battle
        .push(inst(1, &["T368-PLAIN", recipient_top]));
    g.players[0].deck = vec!["T368-PLAIN".into(); 5];
    g.players[1].deck = vec!["T368-PLAIN".into(); 5];
    g.players[1].security = vec![SecCard::down("T368-SEC".into()); 3];
    g.timed_auras.push(TimedAura {
        display_origin: None,
        recipient: None,
        suspended: None,
        dp_source: None,
        id: 0,
        controller: 1,
        dp: 0,
        play_cost: 0,
        digimon_only: false,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        max_play_cost: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: Some(("EX1-068".to_string(), 2)),
        side: AuraSide::Opponent,
        until: crate::DurationData::Permanent,
        immunity: None,
        provenance: None,
    });
    g
}

// The `active_at` guard: EX1-068's granted body is authored `ActiveAt::Top`, so a gate keyed on
// `ActiveAt::Granted` would let this through and only this pair would catch it.
#[test]
fn timed_aura_grant_does_not_activate_on_a_recipient_immune_to_the_granter() {
    let reg = Registry::new(vec![
        &crate::cards::card_ex1_068::CARD,
        &PLAIN,
        &IMMUNE_OPTION,
        &SEC_TAMER,
    ]);
    let mut e = Engine::new(timed_aura_board("T368-IMMO"), &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(
        e.committed().memory,
        5,
        "Ice Wall!'s granted body is an OPTION-card effect: a recipient immune to the opponent's \
         Option cards never has it"
    );
}

#[test]
fn timed_aura_grant_activates_on_a_recipient_with_no_immunity() {
    let reg = Registry::new(vec![
        &crate::cards::card_ex1_068::CARD,
        &PLAIN,
        &IMMUNE_OPTION,
        &SEC_TAMER,
    ]);
    let mut e = Engine::new(timed_aura_board("T368-PLAIN"), &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(
        e.committed().memory,
        3,
        "no immunity: the attacker loses 2 memory to Ice Wall!"
    );
}

// serde is additive: a pending queued by a build that had no `granter` field still loads, and
// loads as the fail-open `None` — an interrupted match resumes with the behaviour it paused with.
#[test]
fn a_pending_saved_before_the_granter_field_still_loads_and_fails_open() {
    let old = r#"{"iid":1,"source":"T368-DONOR","effect_idx":0,"controller":0,
                  "event":"TurnEnded","generation":0,"owned_scan":false}"#;
    let pe = crate::state::test_pending_from_save(serde_json::from_str(old).unwrap());
    assert_eq!(pe.granter, None, "and it resumes ungated (fail-open)");
    assert_eq!(pe.controller, 0, "the rest of the record is unchanged");
}

// The immunity is source-TYPED: Option immunity must not swallow a DIGIMON donor's granted box
// (and the pair above shows the converse). Same recipient, same timing, different donor type.
#[test]
fn option_immunity_does_not_block_a_digimon_granted_box() {
    let reg = Registry::new(vec![&PLAIN, &IMMUNE_OPTION, &DONOR, &SEC_TAMER]);
    let g = installed_grant_board("T368-IMMO", Some(1), "T368-DONOR");
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        &[],
    );
    assert_eq!(
        under_card_count(e.committed(), 1),
        0,
        "\"isn't affected by your opponent's Option cards\" says nothing about a Digimon's grant"
    );
}
