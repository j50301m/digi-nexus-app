//! EX8-023 PolarBearmon（ポーラーベアモン） — Digimon / Blue·Yellow / Lv.5 / DP 7000 / play cost 7 / Ultimate / Vaccine /
//!   [Ice-Snow]/[LIBERATOR].
//! Digivolve: Blue/Yellow Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Ice-Snow] trait: Cost 3.
//! [Effect]
//!   ＜Iceclad＞ (Other than against Security Digimon, compare the number of digivolution cards
//!     instead of DP in this Digimon's battles.)
//!   [On Play] [When Digivolving] Trash any 2 digivolution cards from your opponent's Digimon. Then,
//!     1 of your opponent's Digimon with no digivolution cards can't suspend or activate
//!     [When Digivolving] effects until the end of their turn.
//! [Inherited]
//!   [Your Turn] While your opponent has no Digimon with digivolution cards, this Digimon with the
//!     [Ice-Snow] trait gains ＜Piercing＞ and ＜Security A. +1＞.
//! [Security] (none)
//!
//! Q&A references: Q3882, Q3884, Q6042.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_023::LOCK_PICK;
use crate::decision::prompt::catalog::ex8_023::TRASH2;

/// Whether the opponent has any dv-card Digimon (§ EX7-021 helper).
fn opponent_has_evolved_digimon<'g>(
    game: impl ScopedBoardRead<'g>,
    registry: impl RegistryRead<'g>,
    controller: Pid,
) -> bool {
    let registry = registry.read_registry();

    let opp = 1 - controller;
    game.battle(opp).any(|inst| {
        top_card_def(game, registry, inst.iid()).is_some_and(|d| d.is_digimon())
            && digivolution_card_count(game, inst.iid()) >= 1
    })
}

/// `[On Play][When Digivolving]`: trash any 2 dv cards under the opponent's Digimon, then 1 opponent
/// Digimon with NO dv cards can't suspend or activate [When Digivolving] effects until their turn ends.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // Step 1: the flat cross-stack trash — the continuation reads the real post-op board.
    let ops = trash_any_n_dv_under_opponent(ctx, 2, &TRASH2)?;
    if ops.is_empty() {
        // Nothing to trash: the "then" clause still reads the live no-dv set.
        return lock_one_bare(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        lock_one_bare(ctx)
    }))
}

/// "Then, 1 of your opponent's Digimon with no digivolution cards can't suspend or activate [When
/// Digivolving] effects until the end of their turn" — the no-dv set is read on the board as it
/// stands when this step resolves (§15-8-3-7; face-down digivolution cards count, §4-3-2).
fn lock_one_bare(ctx: &Ctx) -> RunResult {
    let no_dv_targets: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| digivolution_card_count(ctx.game, iid) == 0)
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(no_dv_targets, 1, 1, &LOCK_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let duration = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::Suspend,
            duration: duration.clone(),
        },
        Op::Restrict {
            iid: target,
            restriction: Restriction::WhenDigivolvingEffects,
            duration,
        },
    ]))
}

/// Inherited `[Your Turn]`: while the opponent has no dv-card Digimon AND this Digimon carries
/// [Ice-Snow], grant ＜Piercing＞+＜Security A. +1＞.
fn ice_snow_grant_while_opp_has_no_dv_condition(pctx: &PersistentCtx) -> bool {
    // "this Digimon with the [Ice-Snow] trait" — the recipient (self_iid) must carry [Ice-Snow].
    let recipient_is_ice_snow = pctx
        .this_card()
        .is_some_and(|d| crate::card_query::catalog::ex8_023::TRAIT_EXACT_1.matches(&d));
    if !recipient_is_ice_snow {
        return false;
    }
    if opponent_has_evolved_digimon(pctx.game, pctx.registry, pctx.controller) {
        return false;
    }
    true
}

pub static CARD: CardDef = CardDef {
    number: "EX8-023",
    name: "ポーラーベアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Blue/Yellow Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Ice-Snow] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["氷雪型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ICE_SNOW, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Iceclad],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Trash any 2 digivolution cards from your opponent's Digimon. Then, 1 of your opponent's Digimon with no digivolution cards can't suspend or activate [When Digivolving] effects until the end of their turn.",
            "【登場時】【進化時】相手のデジモンの進化元を選んで2枚破棄する。その後、相手のターン終了まで、進化元を持たない相手のデジモン1体はレストできず、【進化時】効果は発揮しない。",
            "【登場時】【進化時】選擇並廢除2張對方數碼寶貝的進化元卡。之後，在對方回合結束前，對方1隻未持有進化元的數碼寶貝無法休息、不會發揮【進化時】效果。",
            "【登场时】【进化时】选择并丢弃对方数码宝贝的2张进化源。此后，直到对方的回合结束为止，对方1只没有进化源的数码宝贝无法转换为休息状态，不发动【进化时】效果。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: ice_snow_grant_while_opp_has_no_dv_condition,
            grants: &[
                Modifier::Keyword(Property::Piercing),
                Modifier::Keyword(Property::SecurityAttack(1)),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Ice-Snow]-carrying Lv.6 host for the inherited grant.
    static ICE_HOST: CardDef = CardDef {
        number: "T-ICEH",
        name: "Icehostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        rule_traits: &["氷雪型"],
        ..CardDef::EMPTY
    };
    // A host WITHOUT [Ice-Snow].
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PH",
        name: "Plainhostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    // A plain blue Lv.4 (no [Ice-Snow]) digivolve base: only ONE printed line fits, so the engine
    // never has to ask which cost to pay.
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Bluefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &OPP, &UNDER, &ICE_HOST, &PLAIN_HOST, &BLUE4])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].deck = vec!["T-B4".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash the opponent's 1 dv card (its Digimon now has 0 dv cards) → then lock that
    // no-dv-card Digimon out of suspending AND of [When Digivolving] effects. A Digimon reduced to 0
    // by THIS trash is a valid lock target.
    #[test]
    fn trashes_then_locks_reduced_to_zero_target() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // play cost 7
        g.players[0].hand = vec!["EX8-023".into()];
        g.players[1].battle.push(inst(2, &["T-U", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0]), Answer::Iids(vec![2])],
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("still on the field");
        assert_eq!(
            opp.stack(),
            ["T-OPP".to_string()],
            "the digivolution card was trashed"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-U".to_string()],
            "and it reached the trash"
        );
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "can't suspend"
        );
        assert!(
            opp.buffs().iter().any(|b| matches!(
                b.kind,
                BuffKind::Restrict(Restriction::WhenDigivolvingEffects)
            )),
            "can't activate [When Digivolving] effects"
        );
        assert_eq!(c.memory, 9 - 7);
    }

    // The trash takes BOTH digivolution cards off ONE host, emptying it — so that host is a legal
    // lock target: the continuation reads the host as bare on the post-trash board.
    // REVERT-PROOF: read the no-dv set before the trash instead and the lock pick is never raised,
    // leaving the `Answer::Iids(vec![2])` in this script unspent.
    #[test]
    fn locks_the_host_this_very_trash_emptied_of_two_dv_cards() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // play cost 7
        g.players[0].hand = vec!["EX8-023".into()];
        g.players[1].battle.push(inst(2, &["T-U", "T-U", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1]), Answer::Iids(vec![2])],
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("still on the field");
        assert_eq!(
            opp.stack(),
            ["T-OPP".to_string()],
            "both digivolution cards came off the same host"
        );
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "the host this trash emptied is a legal lock target"
        );
    }

    // The mirror of the test above: 2 of 4 digivolution cards come off the only opponent Digimon,
    // so nothing is left with none and no lock is offered at all.
    #[test]
    fn when_digivolving_no_lock_when_every_opponent_digimon_keeps_dv() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["EX8-023".into()];
        g.players[1]
            .battle
            .push(inst(2, &["T-U", "T-U", "T-U", "T-U", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("still on the field");
        assert_eq!(
            opp.stack().len(),
            3,
            "exactly 2 of the 4 digivolution cards were trashed"
        );
        assert!(
            !opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(_))),
            "no lock while every opponent Digimon keeps a digivolution card"
        );
        assert_eq!(c.memory, 9 - 4, "the blue Lv.4 line");
    }

    // The trash is BLOCKED (the host's stacked cards can't be trashed by the opponent's
    // effects — BT21-060 / Q4563), so the host still has its digivolution card when the "then"
    // clause resolves. The continuation reads the real board: the shielded host is NOT offered as
    // a no-dv lock target; only the genuinely bare Digimon is, and only it is locked.
    #[test]
    fn blocked_trash_leaves_the_host_out_of_the_lock_pool() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // play cost 7
        g.players[0].hand = vec!["EX8-023".into()];
        let mut shielded = inst(2, &["T-U", "T-OPP"]); // 1 dv card, immune to the trash
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(inst(3, &["T-OPP"])); // genuinely bare
        let mut e = Engine::new(g, &reg);
        let mut lock_options = None;
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]), // the shielded host's only dv card (the trash is blocked)
                Answer::Iids(vec![3]),    // the lock pick — offered over the bare Digimon alone
            ],
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                    lock_options = Some(options.clone());
                }
            },
        );
        let c = e.committed();
        let shielded = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("still on the field");
        assert_eq!(
            shielded.stack().len(),
            2,
            "the trash was blocked — the digivolution card is still there"
        );
        assert_eq!(
            lock_options,
            Some(vec![3]),
            "only the genuinely bare Digimon is offered as a lock target"
        );
        assert!(
            shielded
                .buffs()
                .iter()
                .all(|b| !matches!(b.kind, BuffKind::Restrict(_))),
            "the shielded host (still 1 dv card) was NOT locked"
        );
        let bare = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("still on the field");
        assert!(
            bare.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "the genuinely bare Digimon took the lock"
        );
    }

    // Inherited [Your Turn]: an [Ice-Snow] host gains ＜Piercing＞+＜Sec A. +1＞ while the opponent has
    // no dv-card Digimon; a non-[Ice-Snow] host does NOT (revert-proof for both gates).
    #[test]
    fn inherited_grants_only_ice_snow_host_when_opp_no_dv() {
        let reg = Registry::new(vec![&CARD, &ICE_HOST, &PLAIN_HOST, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-023", "T-ICEH"])); // [Ice-Snow] host
        g.players[0].battle.push(inst(2, &["EX8-023", "T-PH"])); // non-[Ice-Snow] host
        // Opponent has a Digimon with NO dv cards → condition met.
        g.players[1].battle.push(inst(3, &["T-OPP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Piercing),
            "non-[Ice-Snow] host does NOT gain ＜Piercing＞"
        );
    }

    // Inherited negative: while the opponent HAS a dv-card Digimon, even the [Ice-Snow] host gains
    // nothing.
    #[test]
    fn inherited_off_when_opponent_has_dv_digimon() {
        let reg = Registry::new(vec![&CARD, &ICE_HOST, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-023", "T-ICEH"]));
        g.players[1].battle.push(inst(3, &["T-U", "T-OPP"])); // 1 dv card → opponent HAS a dv Digimon
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "no grant while the opponent has a dv-card Digimon"
        );
    }
}
