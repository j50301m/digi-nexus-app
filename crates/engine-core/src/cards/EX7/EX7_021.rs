//! EX7-021 CrysPaledramon（クリスペイルドラモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Data, [Dragonkin].
//! Digivolve: Blue Lv.4: Cost 3.
//! [Effect]
//!   ＜Iceclad＞ (Other than against Security Digimon, compare the number of digivolution cards
//!     instead of DP in this Digimon's battles.)
//!   [When Digivolving] Trash any 2 digivolution cards under your opponent's Digimon. Then, if your
//!     opponent has no Digimon with digivolution cards, this Digimon unsuspends.
//!   (Rule) Trait: Has [Ice-Snow] Type.
//! [Inherited]
//!   [Your Turn] While your opponent has no Digimon with digivolution cards, this Digimon with the
//!     [Ice-Snow] trait gains ＜Piercing＞ and ＜Security A. +1＞.
//! [Security] (none)
//! Q&A: Q3842, Q6041.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_021::TRASH2;

/// Whether the controller's opponent has ANY field Digimon carrying ≥1 digivolution card (the
/// static board read shared by the [When Digivolving] fallback and the inherited grant gate).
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

/// `[When Digivolving]`: trash any 2 dv cards under the opponent's Digimon, then if the opponent has
/// no dv-card Digimon afterwards, THIS Digimon unsuspends. A two-step effect: the "Then"
/// clause reads the board the trash really left (§15-8-3-7), so a host whose trash was blocked
/// (stack immunity, ＜Evade＞, a guard, a Tactimon reroute) still counts as a dv-card
/// Digimon and this Digimon stays suspended.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let ops = trash_any_n_dv_under_opponent(ctx, 2, &TRASH2)?;
    if ops.is_empty() {
        // Nothing to trash (Q6041 includes the empty opponent board): step 1 would be empty, which
        // `Then` forbids — and the pre- and post-trash boards are identical, so read it here.
        return unsuspend_if_opponent_has_no_dv(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        unsuspend_if_opponent_has_no_dv(ctx)
    }))
}

/// "Then, if your opponent has no Digimon with digivolution cards, this Digimon unsuspends." —
/// judged on the board AS IT STANDS. Q6041: an opponent with NO Digimon at all also has no Digimon
/// with digivolution cards, so the clause fires.
fn unsuspend_if_opponent_has_no_dv(ctx: &Ctx) -> RunResult {
    if opponent_has_evolved_digimon(ctx.game, ctx.registry, ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

/// Inherited `[Your Turn]`: while the opponent has no dv-card Digimon AND this Digimon carries
/// [Ice-Snow], grant ＜Piercing＞+＜Security A. +1＞.
fn ice_snow_grant_while_opp_has_no_dv_condition(pctx: &PersistentCtx) -> bool {
    // "this Digimon with the [Ice-Snow] trait" — the recipient (self_iid) must carry [Ice-Snow].
    let recipient_is_ice_snow = pctx
        .this_card()
        .is_some_and(|d| crate::card_query::catalog::ex7_021::TRAIT_EXACT_1.matches(&d));
    if !recipient_is_ice_snow {
        return false;
    }
    if opponent_has_evolved_digimon(pctx.game, pctx.registry, pctx.controller) {
        return false;
    }
    true
}

pub static CARD: CardDef = CardDef {
    number: "EX7-021",
    name: "クリスペイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    rule_traits: &["氷雪型"],
    properties: &[Property::Iceclad],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Trash any 2 digivolution cards under your opponent's Digimon. Then, if your opponent has no Digimon with digivolution cards, this Digimon unsuspends.",
            "【進化時】相手のデジモンの進化元を選んで2枚破棄する。その後、進化元を持つ相手のデジモンがいないなら、このデジモンをアクティブにする。",
            "【進化時】選擇並廢除2張對方數碼寶貝的進化元卡。之後，若場上不存在對方持有進化元的數碼寶貝，將此數碼寶貝置為活動狀態。",
            "【进化时】选择并丢弃对方数码宝贝的2张进化源。此后，若对方场上不存在持有进化源的数码宝贝，则将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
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

    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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
    // An [Ice-Snow]-carrying host for the inherited grant.
    static ICE_HOST: CardDef = CardDef {
        number: "T-ICE",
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
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: trash 2 dv cards down to none → this Digimon unsuspends.
    #[test]
    fn digivolving_trashes_two_then_self_unsuspends_when_opp_has_none() {
        let reg = Registry::new(vec![&CARD, &BASE4, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10; // above the digivolve cost of 3
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B4"], true)); // suspended base
        g.players[0].hand = vec!["EX7-021".into()];
        g.players[0].deck = vec!["T-B4".into()]; // §8-1-3 bonus draw
        g.players[1]
            .battle
            .push(inst(10, &["T-U", "T-U", "T-OPP"], false)); // 2 dv cards → post 0
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0, 1])], // the 2 dv cards (flat pick)
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on the field");
        assert_eq!(
            opp.stack(),
            vec!["T-OPP".to_string()],
            "both dv cards trashed"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert!(
            !me.suspended,
            "self unsuspends (opponent has no dv-card Digimon)"
        );
    }

    // REVERT-PROOF: dv cards remain after the trash → NO self-unsuspend.
    #[test]
    fn digivolving_leaves_suspended_when_dv_cards_remain() {
        let reg = Registry::new(vec![&CARD, &BASE4, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B4"], true));
        g.players[0].hand = vec!["EX7-021".into()];
        g.players[0].deck = vec!["T-B4".into()];
        // 5 dv cards, "trash any 2" forces exactly 2 → 3 remain.
        g.players[1].battle.push(inst(
            10,
            &["T-U", "T-U", "T-U", "T-U", "T-U", "T-OPP"],
            false,
        ));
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
            .find(|i| i.iid == 10)
            .expect("still on the field");
        assert_eq!(
            opp.stack().len(),
            4,
            "2 of the 5 dv cards trashed, 3 dv cards + top remain"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert!(
            me.suspended,
            "no self-unsuspend while the opponent still has a dv-card Digimon"
        );
    }

    // REVERT-PROOF: step 1's trash is BLOCKED (the host's stacked cards can't be trashed by
    // the opponent's effects — BT21-060 / Q4563), so the opponent STILL has a dv-card Digimon when
    // the "Then" resolves and this Digimon stays suspended. Forecasting the answer from the pre-op
    // counts ("2 digivolution cards − the 2 I picked = 0") answers for a board that never happened.
    #[test]
    fn blocked_trash_leaves_this_digimon_suspended() {
        let reg = Registry::new(vec![&CARD, &BASE4, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B4"], true));
        g.players[0].hand = vec!["EX7-021".into()];
        g.players[0].deck = vec!["T-B4".into()];
        let mut shielded = inst(10, &["T-U", "T-U", "T-OPP"], false);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0, 1])], // the pick still happens; the trash is what fails
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on the field");
        assert_eq!(
            opp.stack().len(),
            3,
            "the trash was blocked — both digivolution cards are still there"
        );
        assert!(
            c.players[1].trash.is_empty(),
            "nothing was trashed by the blocked step 1"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert!(
            me.suspended,
            "the opponent still has a dv-card Digimon, so no self-unsuspend"
        );
    }

    // Q6041: an opponent with NO Digimon at all has "no Digimon with digivolution cards", so the
    // clause fires. Nothing to trash means no pick to answer (an empty script) — `Then`'s step 1
    // may not be empty, so the clause is read on the board directly.
    #[test]
    fn empty_opponent_board_unsuspends_without_a_pick() {
        let reg = Registry::new(vec![&CARD, &BASE4, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B4"], true));
        g.players[0].hand = vec!["EX7-021".into()];
        g.players[0].deck = vec!["T-B4".into()];
        // players[1].battle stays EMPTY.
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let me = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert!(
            !me.suspended,
            "Q6041: an empty opponent board fires the clause"
        );
    }

    // Inherited [Your Turn]: an [Ice-Snow] host gains ＜Piercing＞+＜Sec A. +1＞ while the opponent has
    // no dv-card Digimon; a bare opponent Digimon is fine, a stacked one turns it off.
    #[test]
    fn inherited_grants_while_opp_has_no_dv_and_host_is_ice_snow() {
        let reg = Registry::new(vec![&CARD, &ICE_HOST, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX7-021", "T-ICE"], false)); // CrysPaledramon buried
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // 0 dv cards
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
        // Opponent Digimon gains a dv card ⇒ grant off (revert-proof on the opp-dv gate).
        g.players[1].battle[0] = inst(10, &["T-U", "T-OPP"], false);
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }

    // REVERT-PROOF on the [Ice-Snow] recipient gate: a non-Ice-Snow host does NOT get the grant.
    #[test]
    fn no_grant_when_host_lacks_ice_snow() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX7-021", "T-PLAIN"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // opp has no dv-card Digimon
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the grant needs the recipient to carry [Ice-Snow]"
        );
    }

    // [Your Turn] gate: dormant on the opponent's turn even when the opponent has no dv-card Digimon.
    #[test]
    fn no_grant_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &ICE_HOST, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX7-021", "T-ICE"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }
}
