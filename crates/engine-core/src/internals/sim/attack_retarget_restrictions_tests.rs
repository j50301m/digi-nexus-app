//! "this Digimon's attack target can't change" as a PERSISTENT restriction
//! (`Restriction::AttackTargetChange`, §11-2-7-2/3, Q6081/Q2280), read at the one switch choke.
//!
//! Every test drives the real `Engine` and fails if the choke stops consulting the restriction:
//!
//! * the ＜Raid＞ §16-23 re-target is refused;
//! * an `Op::SwitchAttackTarget` effect switch is refused — including one by the attacker's OWN
//!   side, which is the half ＜Unblockable＞ never covered (Q6081);
//! * the §12-1-1 blocker offer disappears entirely (a block IS a target switch, and its §12-1-7
//!   suspend cost is paid BEFORE the switch, so the offer cannot merely be refused afterwards);
//! * a refused switch announces nothing (`When::TargetSwitched` documents "only on an ACTUAL
//!   switch");
//! * ＜Unblockable＞ keeps its own, weaker meaning — it still allows a ＜Raid＞ retarget and still
//!   suppresses the block offer, so the two concepts were not merged;
//! * the restriction is read from the ATTACKER: the same lock on the Digimon being attacked
//!   changes nothing.

use crate::*;

const fn dgm(number: &'static str, level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(level as i32),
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

/// The printed `[Your Turn] This Digimon's attack target can't change` box, in the shape the six
/// real cards use (top-card variant — the inherited variant is exercised in the card files).
const LOCK_YOUR_TURN: Persistent = Persistent {
    active_at: ActiveAt::Top,
    scope: Scope::This,
    turn: TurnScope::YourTurn,
    apply: PersistentApply::DpAndKeyword(|_| {
        vec![Modifier::Restrict(Restriction::AttackTargetChange)]
    }),
};
/// The same lock with no turn scope — used on a DEFENDER, where a `[Your Turn]` box would be
/// dormant anyway and so could not tell "read from the attacker" from "read from nobody".
const LOCK_ALWAYS: Persistent = Persistent {
    active_at: ActiveAt::Top,
    scope: Scope::This,
    turn: TurnScope::Always,
    apply: PersistentApply::DpAndKeyword(|_| {
        vec![Modifier::Restrict(Restriction::AttackTargetChange)]
    }),
};
/// ＜Unblockable＞ (ST8-09) — the weaker, block-only bar this spec must NOT absorb.
const UNBLOCKABLE_YOUR_TURN: Persistent = Persistent {
    active_at: ActiveAt::Top,
    scope: Scope::This,
    turn: TurnScope::YourTurn,
    apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Restrict(Restriction::Unblockable)]),
};

/// Locked attacker carrying ＜Raid＞ (§16-23 offers the retarget; the lock must refuse it).
static LOCKED_RAIDER: CardDef = CardDef {
    properties: &[Property::Raid],
    persistent: &[LOCK_YOUR_TURN],
    ..dgm("T419-LRAID", 6, 10000)
};
/// Locked attacker with NO way to switch of its own — for the §12-1-1 blocker-offer test.
static LOCKED: CardDef = CardDef {
    persistent: &[LOCK_YOUR_TURN],
    ..dgm("T419-LOCK", 6, 10000)
};
/// Locked attacker whose OWN `[When Attacking]` effect tries to redirect the attack onto the
/// opponent's Digimon 10 — the Q6081 half ＜Unblockable＞ never covered.
static LOCKED_SWITCHER: CardDef = CardDef {
    persistent: &[LOCK_YOUR_TURN],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::SwitchAttackTarget {
                        target: crate::AttackTargetData::Digimon(ctx.game.test_reference(10)),
                    },
                ]))
            },
        },
    )],
    ..dgm("T419-LSW", 6, 10000)
};
/// AD1-011's route: the lock arrives as a `Duration`-scoped GRANT from a resolving effect
/// (`common::attack_target_lock_for`), not as a printed persistent. `[When Attacking]` resolves
/// before the §16-23 ＜Raid＞ step, so the grant is live when the retarget is offered.
static GRANTS_LOCK_RAIDER: CardDef = CardDef {
    properties: &[Property::Raid],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| match ctx.self_iid.clone() {
                Some(me) => Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Restrict {
                        iid: me,
                        restriction: Restriction::AttackTargetChange,
                        duration: crate::DurationData::ThisTurn,
                    },
                ])),
                None => Ok(crate::OutcomeData::Nothing),
            },
        },
    )],
    ..dgm("T419-GRANT", 6, 10000)
};
/// ＜Raid＞ + ＜Unblockable＞ and NO lock — proves the two restrictions stayed distinct.
static UNBLOCKABLE_RAIDER: CardDef = CardDef {
    properties: &[Property::Raid],
    persistent: &[UNBLOCKABLE_YOUR_TURN],
    ..dgm("T419-URAID", 6, 10000)
};
/// ＜Unblockable＞ only — the existing §12-1-1 suppression must survive this spec.
static UNBLOCKABLE: CardDef = CardDef {
    persistent: &[UNBLOCKABLE_YOUR_TURN],
    ..dgm("T419-UNBL", 6, 10000)
};
/// A plain ＜Raid＞ attacker (no restriction at all) — the control for the "read from the
/// attacker" test.
static PLAIN_RAIDER: CardDef = CardDef {
    properties: &[Property::Raid],
    ..dgm("T419-PRAID", 6, 10000)
};
/// The opponent's small unsuspended Digimon: the ＜Raid＞ candidate and the switch target.
static SMALL: CardDef = dgm("T419-SMALL", 4, 3000);
/// The same Digimon, but carrying the lock ITSELF — being attacked by a locked Digimon is not
/// the printed subject, so nothing changes.
static LOCKED_SMALL: CardDef = CardDef {
    persistent: &[LOCK_ALWAYS],
    ..dgm("T419-LSMALL", 4, 3000)
};
/// An unsuspended ＜Blocker＞.
static BLOCKER: CardDef = CardDef {
    properties: &[Property::Blocker],
    ..dgm("T419-BLK", 4, 3000)
};
/// A vanilla Tamer used as the defender's single security card: §13-1-8-2 trashes it with no
/// battle and no decision, so "the attack reached the player" reads as an empty security stack.
static SEC: CardDef = CardDef {
    number: "T419-SEC",
    name: "T419-SEC",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
/// A p0 Tamer that reacts to `When::TargetSwitched` by gaining memory — the observable proof
/// that a REFUSED switch announces nothing.
static SWITCH_WATCHER: CardDef = CardDef {
    number: "T419-WATCH",
    name: "T419-WATCH",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::TargetSwitched,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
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
        },
    )],
    ..CardDef::EMPTY
};

/// p0's main phase, one security card for p1 so a player attack has something to check.
fn board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 100;
    g.players[1].security = vec!["T419-SEC".into()];
    g
}

/// Resume every decision the attack raises, answering `iids` to a Digimon pick (the ＜Raid＞ /
/// switch offers) and declining everything else, until the engine goes idle.
fn drive(e: &mut Engine, mut r: StepResult, iids: Vec<Iid>) -> StepResult {
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
            Some(DecisionKind::ChooseDigimon { .. }) => e.answer_choice(Answer::Iids(iids.clone())),
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    r
}

/// The attack reached the PLAYER: p1's one security card was checked away and its Digimon 10 is
/// still standing (a switch would have battled it against a 10000-DP attacker instead).
fn assert_hit_the_player(c: &Game) {
    assert!(
        c.players[1].security.is_empty(),
        "the attack resolved against the player (its security was checked)"
    );
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 10),
        "the opponent's Digimon was never battled — the target never moved"
    );
}

/// The attack was redirected onto Digimon 10: it lost the battle to the 10000-DP attacker and
/// p1's security is untouched.
fn assert_switched_onto_10(c: &Game) {
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the attack was redirected onto Digimon 10, which lost the battle"
    );
    assert_eq!(
        c.players[1].security.len(),
        1,
        "no security check — the attack hit a Digimon, not the player"
    );
}

// ── the lock refuses every §11-2-7-2/3 switch ──────────────────────────────────────────────

/// §16-23 ＜Raid＞ is a rule switch of an already-declared target, so the lock refuses it. Revert
/// `set_current_target`'s restriction read and the attack lands on Digimon 10 instead.
#[test]
fn the_lock_refuses_the_raid_retarget() {
    let reg = Registry::new(vec![&LOCKED_RAIDER, &SMALL, &SEC]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["T419-LRAID"]));
    g.players[1].battle.push(inst(10, &["T419-SMALL"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the §16-23 offer itself still stands"
    );
    assert_eq!(drive(&mut e, r, vec![10]), StepResult::Idle);
    assert_hit_the_player(e.committed());
}

/// Q6081's own half: the switch comes from the ATTACKER's side (its own `[When Attacking]`
/// effect) and is refused all the same. ＜Unblockable＞ never covered this.
#[test]
fn the_lock_refuses_an_effect_switch_by_its_own_side() {
    let reg = Registry::new(vec![&LOCKED_SWITCHER, &SMALL, &SEC]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["T419-LSW"]));
    g.players[1].battle.push(inst(10, &["T419-SMALL"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(drive(&mut e, r, vec![10]), StepResult::Idle);
    assert_hit_the_player(e.committed());
}

/// §12-1-1: a block IS a target switch, so a locked attack offers NO blocker at all. The offer
/// cannot merely be refused after the fact — `Sim::suspend` pays the §12-1-7 block cost before
/// the switch, so an offered-then-refused block would suspend the blocker for nothing. The
/// assertion is therefore that NO decision is raised.
#[test]
fn the_lock_suppresses_the_block_offer_entirely() {
    let reg = Registry::new(vec![&LOCKED, &BLOCKER, &SEC]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["T419-LOCK"]));
    g.players[1].battle.push(inst(10, &["T419-BLK"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle,
        "no block was offered — the whole attack resolved without a decision"
    );
    let c = e.committed();
    assert!(
        c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .is_some_and(|i| !i.suspended),
        "the ＜Blocker＞ never paid the §12-1-7 suspend cost"
    );
    assert_hit_the_player(c);
}

/// `When::TargetSwitched` documents "fires ONLY on an ACTUAL switch". A ＜Raid＞ pick refused by
/// the lock is not one, so the watcher must not gain its memory. Revert the announce guard in the
/// ＜Raid＞ branch and this reads +1.
#[test]
fn a_refused_switch_announces_nothing() {
    let reg = Registry::new(vec![&LOCKED_RAIDER, &SMALL, &SEC, &SWITCH_WATCHER]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["T419-LRAID"]));
    g.players[0].battle.push(inst(2, &["T419-WATCH"]));
    g.players[1].battle.push(inst(10, &["T419-SMALL"]));
    let before = g.memory;
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(drive(&mut e, r, vec![10]), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.memory, before,
        "no Event::TargetSwitched was broadcast for a switch that never happened"
    );
    assert_hit_the_player(c);
}

// ── ＜Unblockable＞ keeps its own, weaker meaning ────────────────────────────────────────────

/// ＜Unblockable＞ bars the §12-1-1 block ONLY. A ＜Raid＞ retarget on an unblockable attacker
/// still lands — merge the two restrictions and this test fails.
#[test]
fn unblockable_alone_still_allows_the_raid_retarget() {
    let reg = Registry::new(vec![&UNBLOCKABLE_RAIDER, &SMALL, &SEC]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["T419-URAID"]));
    g.players[1].battle.push(inst(10, &["T419-SMALL"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(drive(&mut e, r, vec![10]), StepResult::Idle);
    assert_switched_onto_10(e.committed());
}

/// …and ＜Unblockable＞'s own job is untouched: the blocker offer still disappears.
#[test]
fn unblockable_still_suppresses_the_block_offer() {
    let reg = Registry::new(vec![&UNBLOCKABLE, &BLOCKER, &SEC]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["T419-UNBL"]));
    g.players[1].battle.push(inst(10, &["T419-BLK"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle,
        "＜Unblockable＞ still admits no blockers"
    );
    assert_hit_the_player(e.committed());
}

// ── the subject is the ATTACKER ────────────────────────────────────────────────────────────

/// "**This Digimon's** attack target can't change" — the lock is a property of the attacker. The
/// same restriction sitting on the Digimon being attacked stops nothing.
#[test]
fn the_lock_on_the_attacked_digimon_changes_nothing() {
    let reg = Registry::new(vec![&PLAIN_RAIDER, &LOCKED_SMALL, &SEC]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["T419-PRAID"]));
    g.players[1].battle.push(inst(10, &["T419-LSMALL"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(drive(&mut e, r, vec![10]), StepResult::Idle);
    assert_switched_onto_10(e.committed());
}

/// The grant route (AD1-011): a `BuffKind::Restrict` landed by `Op::Restrict` reaches the same
/// choke as a printed persistent — the fold is shared, so neither form can work without the other.
#[test]
fn the_lock_granted_by_an_effect_also_refuses_the_raid_retarget() {
    let reg = Registry::new(vec![&GRANTS_LOCK_RAIDER, &SMALL, &SEC]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["T419-GRANT"]));
    g.players[1].battle.push(inst(10, &["T419-SMALL"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(drive(&mut e, r, vec![10]), StepResult::Idle);
    assert_hit_the_player(e.committed());
}

/// The control for the three refusal tests above: strip the lock and every one of those switches
/// lands. Without this the refusals could be passing because the switch never worked at all.
#[test]
fn without_the_lock_the_raid_retarget_lands() {
    let reg = Registry::new(vec![&PLAIN_RAIDER, &SMALL, &SEC]);
    let mut g = board();
    g.players[0].battle.push(inst(1, &["T419-PRAID"]));
    g.players[1].battle.push(inst(10, &["T419-SMALL"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(drive(&mut e, r, vec![10]), StepResult::Idle);
    assert_switched_onto_10(e.committed());
}
