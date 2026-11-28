//! EX7-022 ShogunGekomon（トノサマゲコモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Virus,
//!   [Amphibian]/[NSp].
//! Digivolve: Blue Lv.4: Cost 3.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.4 w/[NSp] trait: Cost 3.
//! [Effect]
//!   [On Play] 1 of your opponent's Digimon or Tamers can't suspend until the end of their turn.
//!   [Your Turn] None of your [NSp] trait Digimon's attack targets can change.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3843 — the `[Your Turn]` effect affects all of YOUR [NSp] Digimon (not the opponent's), so it
//!           also stops a target switch by an opponent Blocker that isn't affected by Digimon
//!           effects — the lock is a property of the ATTACKER, never of the switcher.
//!
//! Q&A references: Q3849, Q2280, Q6081.

use crate::card_query::catalog::ex7_022 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_022::NO_SUSPEND_PICK;

/// The opponent's battle-area "Digimon or Tamer" instances (Q3849: NOT gated on suspend state — a
/// "can't suspend" lock is gained even if the target currently can't suspend).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[On Play]`: 1 opponent Digimon or Tamer can't suspend until their turn ends.
fn on_play(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &NO_SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: target,
        restriction: Restriction::Suspend,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[Your Turn]` recipient filter: "your Digimon with the [NSp] trait" — every friendly FIELD
/// DIGIMON whose live top carries [NSp], ShogunGekomon included (it prints the trait itself).
///
/// The `is_field_digimon` gate is load-bearing, not boilerplate: `Scope::YourMatching` offers
/// EVERY friendly battle-area instance, Tamers included, and EX12-068 Ruli Tsukiyono is a [NSp]
/// TAMER. The print says 「デジモン」/"Digimon" in all four languages, so a Tamer must not carry
/// the lock — a Tamer never attacks, but the modifier is player-visible, so an ungated recipient
/// set shows a prohibition the card never printed. `is_field_digimon` rather than
/// `card_type == Digimon` because §4-3-1 makes a battle-area Digi-Egg a Digimon, and two [NSp]
/// Digi-Eggs exist (EX8-004 Motimon, P-148 Wanyamon).
fn nsp_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_trait(&query::PRINTED_1)
}
pub static CARD: CardDef = CardDef {
    number: "EX7-022",
    name: "トノサマゲコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[NSp] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AMPHIBIAN, crate::TypeTrait::NSP],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] 1 of your opponent's Digimon or Tamers can't suspend until the end of their turn.",
            "【登場時】相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
            "【登場時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
            "【登场时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    // `[Your Turn]` "None of your [NSp] trait Digimon's attack targets can change" — a continuous
    // board-scoped prohibition, not a trigger (§11-2-7-2/3, Q3843/Q2280/Q6081).
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(nsp_digimon),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::AttackTargetChange)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NSP_ATK: CardDef = CardDef {
        number: "T-NSP",
        name: "Nspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static PLAIN_ATK: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Oppmentor",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// The EX12-068 Ruli Tsukiyono shape: a FRIENDLY Tamer that prints [NSp].
    static NSP_TAMER: CardDef = CardDef {
        number: "T-NSPTAM",
        name: "Nspmentor",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    /// The EX8-004 Motimon / P-148 Wanyamon shape: a Digi-Egg card that prints [NSp]. In the
    /// BATTLE area §4-3-1 makes it a Digimon, so the printed 「デジモン」 does reach it.
    static NSP_EGG: CardDef = CardDef {
        number: "T-NSPEGG",
        name: "Nspegg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g
    }

    // [On Play]: a Tamer is a legal target for the can't-suspend lock (Digimon OR Tamer). The
    // locked Tamer then stays unsuspended through the opponent's own unsuspend phase.
    #[test]
    fn on_play_locks_opp_tamer_suspend() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER, &NSP_ATK]);
        let mut g = base_game();
        g.memory = 10; // above the play cost 7
        g.players[0].hand = vec!["EX7-022".into()];
        g.players[1].battle.push(inst(20, &["T-TAMER"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        let tamer = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("the Tamer is still there");
        assert!(
            tamer
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "the can't-suspend lock landed on the opponent's Tamer, buffs: {:?}",
            tamer.buffs()
        );
    }

    // (continuous, not declaration-sampled): the printed line has NO trigger word, so the
    // lock is a live board fact — readable with no attack in flight at all. The legacy shape
    // could only mark an attack already in progress, so this modifier simply did not exist outside
    // one, and a [NSp] trait gained or lost mid-attack was invisible to it.
    #[test]
    fn the_lock_is_a_continuous_board_fact() {
        let reg = Registry::new(vec![&CARD, &NSP_ATK, &PLAIN_ATK]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-022"])); // the source (prints [NSp] itself)
        g.players[0].battle.push(inst(2, &["T-NSP"])); // a [NSp] friendly
        g.players[0].battle.push(inst(3, &["T-PLAIN"])); // a friendly WITHOUT [NSp]
        g.players[1].battle.push(inst(20, &["T-NSP"])); // the OPPONENT's [NSp] Digimon
        let locked = |g: &Game, iid: crate::Iid| {
            crate::collect_modifiers(g, &reg, iid)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange))
        };
        assert!(
            locked(&g, 2),
            "your [NSp] Digimon is locked, no attack needed"
        );
        assert!(
            locked(&g, 1),
            "「全て」includes the source — it prints [NSp]"
        );
        assert!(!locked(&g, 3), "a friendly without [NSp] is untouched");
        assert!(
            !locked(&g, 20),
            "「自分の」— the opponent's [NSp] Digimon is untouched"
        );
        g.turn = 1; // [Your Turn] only
        assert!(!locked(&g, 2), "inactive on the opponent's turn");
    }

    // (end to end): a ShogunGekomon that reaches the field DURING an attack protects the
    // [NSp] attacker already in flight — the block offer is barred at the moment it is raised, not
    // decided at declaration. The legacy `When::WhenYouAttack` reactor never fired for a
    // watcher that was not on the field when the attack was declared, so the ＜Blocker＞ redirected;
    // `act_scripted(&[])` fails on exactly that unscripted block pause.
    #[test]
    fn a_shogungekomon_arriving_mid_attack_protects_the_attacker() {
        // A [NSp] attacker whose `[When Attacking]` puts EX7-022 onto the field from the trash.
        // `trigger_on_play: false` deliberately: EX7-022's own `[On Play]` would lock the
        // ＜Blocker＞'s SUSPEND, which is the very fact this test reads.
        static NSP_SUMMONER: CardDef = CardDef {
            number: "T-NSPSUM",
            name: "Summonmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::NSP],
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(index) = ctx
                            .game
                            .trash(ctx.controller)
                            .iter()
                            .position(|c| c == "EX7-022")
                        else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                payment: Payment::WithoutPaying,
                                player: ctx.controller,
                                zone: Zone::Trash,
                                index,
                                trigger_on_play: false,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NSP_SUMMONER, &BLOCKER, &OPP_TAMER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-NSPSUM"]));
        g.players[0].trash = vec!["EX7-022".into()]; // not on the field when the attack is declared
        g.players[1].battle.push(inst(20, &["T-BLK"]));
        g.players[1].security = vec!["T-TAMER".into(), "T-TAMER".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "EX7-022")),
            "ShogunGekomon reached the field mid-attack"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| !i.suspended),
            "the ＜Blocker＞ was never offered the §12-1-1 switch, so it never paid the suspend cost"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the attack reached the player and checked security"
        );
    }

    // A ＜Blocker＞ the opponent could otherwise use to switch the attack onto itself (§12-1-1).
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    // [Your Turn]: one of YOUR [NSp] Digimon attacks → the target can't change, and a §12-1-1
    // block IS a target switch — so the opponent's ＜Blocker＞ is never even offered the choice.
    // `act_scripted` proves it: an unscripted block pause would abort the test.
    #[test]
    fn your_nsp_attacker_is_locked() {
        let reg = Registry::new(vec![&CARD, &NSP_ATK, &BLOCKER, &OPP_TAMER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-022"])); // the watcher
        g.players[0].battle.push(inst(2, &["T-NSP"])); // the [NSp] attacker
        g.players[1].battle.push(inst(20, &["T-BLK"])); // unsuspended ＜Blocker＞
        g.players[1].security = vec!["T-TAMER".into(), "T-TAMER".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ＜Blocker＞ never entered a battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the attack reached the player and checked security"
        );
    }

    // REVERT-PROOF: swap the attacker for a NON-[NSp] one on the same board and the block offer
    // comes back — the pause below is the very question the [NSp] case suppresses.
    #[test]
    fn non_nsp_attacker_is_not_locked() {
        let reg = Registry::new(vec![&CARD, &PLAIN_ATK, &BLOCKER, &OPP_TAMER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-022"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN"])); // no [NSp]
        g.players[1].battle.push(inst(20, &["T-BLK"]));
        g.players[1].security = vec!["T-TAMER".into(), "T-TAMER".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![20])], // the block offer the [NSp] case never raises
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the block switched the attack off the player — no security check"
        );
    }

    // The recipient set is「自分の**デジモン**全て」, not "everything you control". `Scope::YourMatching`
    // offers every friendly battle-area instance, so without the `is_field_digimon` gate in
    // `nsp_digimon` the [NSp] TAMER (EX12-068 Ruli Tsukiyono in the real pool) collects a
    // `Restriction::AttackTargetChange` the card never printed — invisible to the rules (a Tamer
    // cannot attack) but shown to the player as a lock chip. The Digi-Egg half is the other edge:
    // §4-3-1 makes a battle-area Digi-Egg a Digimon, so it MUST stay in (EX8-004, P-148 print
    // [NSp]) — which is why the gate is `is_field_digimon`, not `card_type == Digimon`.
    #[test]
    fn the_lock_reaches_digimon_only_not_your_nsp_tamer() {
        let reg = Registry::new(vec![&CARD, &NSP_ATK, &NSP_TAMER, &NSP_EGG]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-022"])); // the source
        g.players[0].battle.push(inst(2, &["T-NSP"])); // a [NSp] Digimon
        g.players[0].battle.push(inst(3, &["T-NSPTAM"])); // a [NSp] TAMER
        g.players[0].battle.push(inst(4, &["T-NSPEGG"])); // a [NSp] Digi-Egg IN THE BATTLE AREA
        let locked = |iid: crate::Iid| {
            crate::collect_modifiers(&g, &reg, iid)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange))
        };
        assert!(locked(2), "the [NSp] Digimon is the printed recipient");
        assert!(
            !locked(3),
            "「デジモン」 — a [NSp] Tamer is NOT a recipient; the lock chip would be a prohibition \
             this card never printed"
        );
        assert!(
            locked(4),
            "§4-3-1 — a battle-area Digi-Egg IS a Digimon, so the gate must be is_field_digimon"
        );
    }
}
