//! EX3-053 Metallicdramon（メタリックドラモン） — Digimon / Black / Lv.6 / DP 12000 / play 12 / Mega / Data / [Sky Dragon].
//! Digivolve: Black/Red Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Effect]
//!   [On Play] ＜De-Digivolve 1＞ all of your opponent's Digimon. Then, delete 1 of your opponent's
//!     Digimon with a play cost of 5 or less. If no Digimon is deleted by this effect, none of your
//!     opponent's unsuspended Digimon can digivolve until the end of your opponent's turn.
//!   [Opponent's Turn] While you have a Tamer in play, this Digimon gains ＜Blocker＞ and ＜Reboot＞.
//! [Inherited] (none)
//! [Security] (none)
//! Whole-side period restrictions re-read recipients (§15-11-2-2/3).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_053::DELETE_PICK;

fn is_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer()
}

fn on_play(ctx: &Ctx) -> RunResult {
    // (1) ＜De-Digivolve 1＞ all of your opponent's Digimon.
    let peel = Simultaneous::DeDigivolve {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        max: 1,
    }
    .into_ops();
    if peel.is_empty() {
        return lock_unsuspended(ctx);
    }
    // The delete pool is read on the POST-peel board (§15-8-3-7): a ＜De-Digivolve＞-immune Digimon
    // still shows its old top and its old play cost.
    Ok(Outcome::then_sequence(peel, |ctx, _applied| {
        then_delete(ctx)
    }))
}

/// Step 2: delete 1 opponent Digimon whose top NOW has a play cost of 5 or less (mandatory pick
/// when a target exists); step 3 follows from whether that deletion really happened.
fn then_delete(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(5));
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        // No target ⇒ "no Digimon is deleted by this effect".
        return lock_unsuspended(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete {
            iid: target.clone(),
        }],
        move |ctx, applied| {
            // "If no Digimon is deleted by this effect" — the ACTUAL leave (Q1814 family): a target
            // that was immune / evaded / redirected still satisfies it.
            if applied.deleted(target) {
                Ok(Outcome::Nothing)
            } else {
                lock_unsuspended(ctx)
            }
        },
    ))
}

/// Step 3 — "If no Digimon is deleted by this effect": none of the opponent's UNSUSPENDED Digimon
/// can digivolve until the end of their turn. The recipients are read live.
fn lock_unsuspended(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: 0,
        restriction: Some(Restriction::Digivolve),
        max_digivolution_cards: None,
        max_level: None,
        suspended: Some(false),
        side: AuraSide::Opponent,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

/// Printed `[Opponent's Turn]`: ＜Blocker＞ + ＜Reboot＞ while the controller has a Tamer in play.
fn opp_turn_blocker_reboot_condition(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, is_tamer)
}

pub static CARD: CardDef = CardDef {
    number: "EX3-053",
    name: "メタリックドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SKY_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] ＜De-Digivolve 1＞ all of your opponent's Digimon. Then, delete 1 of your opponent's Digimon with a play cost of 5 or less. If no Digimon is deleted by this effect, none of your opponent's unsuspended Digimon can digivolve until the end of your opponent's turn.",
            "【登場時】相手のデジモン全てを≪退化1≫。その後、登場コスト5以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、次の相手のターン終了まで、アクティブ状態の相手のデジモン全ては進化できない。",
            "【登場時】將對方全體數碼寶貝《退化1》。之後，消滅對方1隻登場消耗值5以下的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，在下一個對方回合結束前，對方活動狀態的數碼寶貝全數無法進化。",
            "【登场时】将对方的所有数码宝贝《退化1》。此后，消灭对方1只登场费用不高于5的数码宝贝。当通过此效果没有消灭对方的数码宝贝时，直到下个对方的回合结束为止，对方所有处于活跃状态的数码宝贝无法进化。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: opp_turn_blocker_reboot_condition,
            grants: &[
                Modifier::Keyword(Property::Blocker),
                Modifier::Keyword(Property::Reboot),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An opponent Ultimate (cost 6) over a Champion (cost 4): pre-＜De-Digivolve＞ cost 6 (>5), but
    // post-＜De-Digivolve＞ the top is the Champion (cost 4, ≤5) → deletable.
    static ULT6: CardDef = CardDef {
        number: "T-ULT6",
        name: "Ult6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static CH4: CardDef = CardDef {
        number: "T-CH4",
        name: "Champ4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A single-card Mega (cost 12): ＜De-Digivolve＞ can't peel it (no under-card) → stays >5.
    static MEGA: CardDef = CardDef {
        number: "T-MEGA",
        name: "Megamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: ＜De-Digivolve 1＞ all opp, then delete the one whose post-peel cost ≤5 (the
    // Ult6-over-Champ4 stack becomes a cost-4 Champion → deleted).
    #[test]
    fn on_play_dedigivolves_all_then_deletes_le5() {
        let reg = Registry::new(vec![&CARD, &ULT6, &CH4, &MEGA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-053".into()];
        g.players[1]
            .battle
            .push(inst(9, &["T-CH4", "T-ULT6"], false)); // peels to cost-4 Champion
        g.players[1].battle.push(inst(10, &["T-MEGA"], false)); // single Mega, stays cost 12
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&9) && !options.contains(&10),
                        "only the post-peel ≤5 is offered"
                    );
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // iid 9 de-digivolved to the Champion, THEN was deleted.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the post-peel ≤5 Digimon was deleted"
        );
        // iid 10 de-digivolved (no-op, single card) and survives (cost 12 > 5).
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the single Mega survives"
        );
        // A deletion happened → no digivolve lock.
        assert!(
            !crate::state::restriction_active(c, &reg, 10, Restriction::Digivolve),
            "a deletion occurred → no digivolve lock"
        );
    }

    // [On Play] with NO ≤5 target → "no Digimon is deleted" → each currently-unsuspended opp Digimon
    // is locked from digivolving; a suspended one is NOT locked (Q3420).
    #[test]
    fn on_play_no_target_locks_unsuspended_digivolve() {
        let reg = Registry::new(vec![&CARD, &MEGA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-053".into()];
        g.players[1].battle.push(inst(9, &["T-MEGA"], false)); // unsuspended, cost 12 → not deletable
        g.players[1].battle.push(inst(10, &["T-MEGA"], true)); // suspended → not locked
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            crate::state::restriction_active(c, &reg, 9, Restriction::Digivolve),
            "the unsuspended opp Digimon can't digivolve"
        );
        assert!(
            !crate::state::restriction_active(c, &reg, 10, Restriction::Digivolve),
            "the suspended opp Digimon is NOT locked"
        );
    }

    // §B-3a: the Ult6-over-Champ4 stack "isn't affected by ＜De-Digivolve＞ effects", so
    // the peel is BLOCKED and its top is still the cost-6 Ultimate when the delete resolves — the
    // continuation reads the real post-peel board, so it is NOT offered; no target ⇒ "no Digimon
    // is deleted" ⇒ the digivolve lock lands on it (it is unsuspended).
    #[test]
    fn dedigivolve_immune_target_keeps_its_cost_and_is_not_deletable() {
        let reg = Registry::new(vec![&CARD, &ULT6, &CH4, &MEGA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-053".into()];
        let mut immune = inst(9, &["T-CH4", "T-ULT6"], false);
        immune.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeDigivolve),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(immune);
        g.players[1].battle.push(inst(10, &["T-MEGA"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut asked_delete = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    asked_delete = true;
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !asked_delete,
            "no ≤5 target on the real post-peel board ⇒ no delete pick"
        );
        let c = e.committed();
        let kept = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("survives");
        assert_eq!(kept.stack().len(), 2, "the peel was blocked (immune)");
        assert!(
            crate::state::restriction_active(c, &reg, 9, Restriction::Digivolve),
            "no deletion ⇒ the unsuspended immune stack is locked from digivolving"
        );
        assert!(crate::state::restriction_active(
            c,
            &reg,
            10,
            Restriction::Digivolve
        ));
    }

    // §B-1a: the only ≤5 target "can't be deleted by effects" — it is chosen (the pick is
    // mandatory, Q1813) but survives, so `deleted(target)` is false ⇒ "no Digimon is deleted by
    // this effect" ⇒ the digivolve lock fires (Q1814 family).
    #[test]
    fn immune_delete_target_means_the_lock_fires() {
        static IMMUNE4: CardDef = CardDef {
            number: "T-IMM4",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IMMUNE4, &MEGA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-053".into()];
        g.players[1].battle.push(inst(9, &["T-IMM4"], false)); // cost 4, deletion-immune
        g.players[1].battle.push(inst(10, &["T-MEGA"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut picked = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    picked = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(picked, Some(vec![9]), "the immune ≤5 is the mandatory pick");
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the immune target survived"
        );
        assert!(
            crate::state::restriction_active(c, &reg, 9, Restriction::Digivolve),
            "not deleted ⇒ the lock fires on the unsuspended Digimon"
        );
        assert!(crate::state::restriction_active(
            c,
            &reg,
            10,
            Restriction::Digivolve
        ));
    }

    // [Opponent's Turn]: ＜Blocker＞ + ＜Reboot＞ only while the controller has a Tamer in play.
    #[test]
    fn opponents_turn_blocker_reboot_gated_on_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (for p0)
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-053"], false));
        // No Tamer yet → no grant.
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Blocker));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Reboot));
        // Add a Tamer → both keywords.
        g.players[0].battle.push(inst(2, &["T-TAM"], false));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Reboot, true);
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
        // On the controller's own turn the [Opponent's Turn] grant is off.
        g.turn = 0;
        g.memory = 3;
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
    #[test]
    fn security_played_metallicdramon_aura_lasts_until_next_opponent_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::kaiser_game(owner, "EX3-053", "BT5-087");
            game.players[1 - owner].battle = vec![
                witness::instance(10, &["BT2-065"]),
                witness::instance(11, &["BT14-062"]),
            ];
            game.players[1 - owner].hand = vec!["ST1-03".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::Idle
            );
            assert!(crate::restriction_active(
                engine.game(),
                &registry,
                11,
                Restriction::Digivolve
            ));
            assert!(
                !crate::restriction_active(engine.game(), &registry, 10, Restriction::Digivolve),
                "the attacking recipient is suspended"
            );
            for _ in 0..2 {
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert!(
                    crate::restriction_active(engine.game(), &registry, 11, Restriction::Digivolve),
                    "the next opponent end has not occurred"
                );
            }
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: 1 - owner,
                        idx: 0
                    }
                ),
                StepResult::Idle
            );
            assert!(
                crate::restriction_active(engine.game(), &registry, 101, Restriction::Digivolve),
                "a new unsuspended recipient is covered live"
            );
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(!crate::restriction_active(
                engine.game(),
                &registry,
                11,
                Restriction::Digivolve
            ));
        }
    }
}
