//! EX7-023 Hexeblaumon（ヘクセブラウモン） — Blue Digimon, Lv.6, DP 12000, play cost 12, Mega, Data,
//!   [Magic Knight]/[Witchelny].
//! Digivolve: Blue Lv.5: Cost 4.
//! [Effect]
//!   ＜Security A. +1＞＜Iceclad＞ (Other than against Security Digimon, compare the number of
//!     digivolution cards instead of DP in this Digimon's battles.)
//!   [When Digivolving] Trash any 4 digivolution cards under your opponent's Digimon. Then, if your
//!     opponent has no Digimon with digivolution cards, return 1 of their Tamers to the bottom of the
//!     deck.
//!   [Opponent's Turn] None of your opponent's Digimon with as many or fewer digivolution cards as
//!     this Digimon can suspend.
//!   (Rule) Trait: Has [Ice-Snow] Type.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3844 — the [Opponent's Turn] aura is re-evaluated LIVE: an opponent Digimon that later gains
//!           dv-cards (so it exceeds this Digimon's count) can then suspend.
//!   (EX7-021 Q6041 — "no Digimon with digivolution cards" is also met when the opponent has NO
//!           Digimon: the "Then" clause asks whether ANY opponent Digimon carries a dv card, which
//!           an empty board answers with "no", so it fires.)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_023::RETURN_TAMER;
use crate::decision::prompt::catalog::ex7_023::TRASH4;

/// `Scope::OpponentInstanceMatching` predicate: a field Digimon (§A2 — a Tamer counting as a field
/// Digimon is fine; this aura restricts suspending, which Tamers don't do anyway).
fn is_field_digimon_pred(def: &FieldCard<'_>, _inst: crate::CardInstanceRead<'_>) -> bool {
    def.is_digimon()
}

/// `[When Digivolving]`: trash any 4 dv cards under the opponent's Digimon, then if the opponent has
/// no dv-card Digimon afterwards, return 1 of their Tamers to the deck bottom. A two-step
/// effect: the "Then" clause reads the board the trash really left (§15-8-3-7), so a host whose
/// trash was blocked (stack immunity, ＜Evade＞, a guard, a Tactimon reroute) still counts
/// as a dv-card Digimon and no Tamer is asked for.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let ops = trash_any_n_dv_under_opponent(ctx, 4, &TRASH4)?;
    if ops.is_empty() {
        // Nothing to trash (Q6041 includes the empty opponent board): step 1 would be empty, which
        // `Then` forbids — and the pre- and post-trash boards are identical, so read it here.
        return return_tamer_if_opponent_has_no_dv(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        return_tamer_if_opponent_has_no_dv(ctx)
    }))
}

/// Whether the opponent has ANY field Digimon carrying ≥1 digivolution card, read on the board as
/// it stands. Q6041: an opponent with NO Digimon at all has none, so the "Then" clause fires.
fn opponent_has_evolved_digimon(ctx: &Ctx) -> bool {
    let opp = 1 - ctx.controller;
    ctx.game.battle(opp).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
            && digivolution_card_count(ctx.game, inst.iid()) >= 1
    })
}

/// "Then, if your opponent has no Digimon with digivolution cards, return 1 of their Tamers to the
/// bottom of the deck." — the condition AND the Tamer pick both read the post-trash board, so the
/// player is never asked to choose for a clause that did not fire.
fn return_tamer_if_opponent_has_no_dv(ctx: &Ctx) -> RunResult {
    if opponent_has_evolved_digimon(ctx) {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    let tamers: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if tamers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(tamers, 1, 1, &RETURN_TAMER)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-023",
    name: "ヘクセブラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAGIC_KNIGHT, crate::TypeTrait::WITCHELNY],
    rule_traits: &["氷雪型"],
    properties: &[Property::SecurityAttack(1), Property::Iceclad],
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
            "[When Digivolving] Trash any 4 digivolution cards under your opponent's Digimon. Then, if your opponent has no Digimon with digivolution cards, return 1 of their Tamers to the bottom of the deck.",
            "【進化時】相手のデジモンの進化元を選んで4枚破棄する。その後、進化元を持つ相手のデジモンがいないなら、相手のテイマー1体をデッキの下に戻す。",
            "【進化時】選擇並廢除4張對方數碼寶貝的進化元卡。之後，若場上不存在對方持有進化元的數碼寶貝，將對方1隻馴獸師放回卡組下面。",
            "【进化时】选择并丢弃对方数码宝贝的4张进化源。此后，若对方场上不存在持有进化源的数码宝贝，则将对方的1张驯兽师放回到其卡组最下方。",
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
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(is_field_digimon_pred),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::SourceDvCountThresholdGrant {
            grants: &[Modifier::Restrict(Restriction::Suspend)],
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
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Oppmentor",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // GAP-B aura (revert-proof for `recipient_dv <= source_dv`): on the opponent's turn, an opponent
    // Digimon with dv-count ≤ Hexeblaumon's is Restrict(Suspend); a HIGHER dv-count one is NOT.
    // Reverting the `<=` compare (or the count source) flips the equal / boundary cases.
    #[test]
    fn opponent_turn_restricts_le_dv_count_opponents() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's turn (p0 is Hexeblaumon's controller)
        g.next_iid = 40;
        // Hexeblaumon with 2 dv cards (stack = 2 under + top → dv count 2).
        g.players[0]
            .battle
            .push(inst(1, &["T-U", "T-U", "EX7-023"]));
        // Opponent low: 2 dv cards (== 2 → restricted, the boundary case).
        g.players[1].battle.push(inst(2, &["T-U", "T-U", "T-OPP"]));
        // Opponent high: 3 dv cards (> 2 → NOT restricted).
        g.players[1]
            .battle
            .push(inst(3, &["T-U", "T-U", "T-U", "T-OPP"]));
        crate::persistent_test_support::assert_attack_allowed(&g, &reg, 2, false);
        crate::persistent_test_support::assert_attack_allowed(&g, &reg, 3, true);
        assert!(
            crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "≤-dv-count opponent (== boundary) restricted on the opponent's turn"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 3)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            ">-dv-count opponent NOT restricted"
        );
    }

    // GAP-B is turn-scoped: on the CONTROLLER's own turn the aura is off.
    #[test]
    fn no_restriction_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0; // the controller's own turn → [Opponent's Turn] gate off
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-023"]));
        g.players[1].battle.push(inst(2, &["T-OPP"])); // 0 dv ≤ 0 dv, but off-turn
        assert!(
            !crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "no restriction on the controller's own turn"
        );
    }

    /// A blue Lv.5 for Hexeblaumon to digivolve off (its printed line: Blue Lv.5, cost 4).
    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    /// Digivolve into Hexeblaumon against `opponent` (the opponent's whole battle area); `script`
    /// answers the `[When Digivolving]` box. Returns the committed board.
    fn digivolve_against(opponent: Vec<Instance>, script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER, &OPP_TAMER, &BLUE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["EX7-023".into()];
        g.players[0].deck = vec!["T-U".into()]; // §8-1-3 digivolve draw
        g.players[1].battle = opponent;
        g.players[1].deck = vec!["T-U".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            script,
        );
        e.committed().clone()
    }

    /// [`digivolve_against`] with the usual board: one opponent Digimon on `opponent_stack` (iid 2)
    /// plus one Tamer (iid 3) for the "Then" clause to return.
    fn digivolve_into_hexeblaumon(opponent_stack: &[&str], script: &[Answer]) -> Game {
        digivolve_against(vec![inst(2, opponent_stack), inst(3, &["T-TAMER"])], script)
    }

    // [When Digivolving]: trash the opponent's dv cards down to none → return 1 of their Tamers.
    #[test]
    fn trashes_dv_then_returns_tamer_when_none_remain() {
        let c = digivolve_into_hexeblaumon(
            &["T-U", "T-U", "T-OPP"],
            &[
                Answer::Indices(vec![0, 1]), // the two dv cards (flat pick)
                Answer::Iids(vec![3]),       // the Tamer to return
            ],
        );
        let victim = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the opponent Digimon is still there");
        assert_eq!(victim.stack(), vec!["T-OPP".to_string()]);
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-U").count(),
            2,
            "both digivolution cards were trashed"
        );
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 3));
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-TAMER"),
            "the Tamer went to the BOTTOM of the deck"
        );
    }

    // [When Digivolving] negative: dv cards remain after the trash → NO Tamer return.
    #[test]
    fn no_tamer_return_when_dv_cards_remain() {
        // 5 dv cards; "trash any 4" forces exactly 4 → 1 remains.
        let c = digivolve_into_hexeblaumon(
            &["T-U", "T-U", "T-U", "T-U", "T-U", "T-OPP"],
            &[Answer::Indices(vec![0, 1, 2, 3])],
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the Tamer stays while a dv-card Digimon remains"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("still there")
                .stack()
                .len(),
            2,
            "one digivolution card survived"
        );
    }

    // REVERT-PROOF: step 1's trash is BLOCKED (the host's stacked cards can't be trashed by
    // the opponent's effects — BT21-060 / Q4563), so the opponent STILL has a dv-card Digimon when
    // the "Then" resolves: no Tamer is returned, and — because the target is picked IN the
    // continuation — the player is never even asked. Forecasting from the pre-op counts ("2
    // digivolution cards − the 2 I picked = 0") answers for a board that never happened.
    #[test]
    fn blocked_trash_returns_no_tamer_and_asks_nothing() {
        let mut shielded = inst(2, &["T-U", "T-U", "T-OPP"]);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        let c = digivolve_against(
            vec![shielded, inst(3, &["T-TAMER"])],
            // ONLY the trash pick: a second answer would be reported as unspent by `act_scripted`.
            &[Answer::Indices(vec![0, 1])],
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("still there")
                .stack()
                .len(),
            3,
            "the trash was blocked — both digivolution cards are still there"
        );
        assert!(
            c.players[1].trash.is_empty(),
            "nothing was trashed by the blocked step 1"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the Tamer stays: the opponent still has a dv-card Digimon"
        );
    }

    // Q6041: an opponent whose battle area holds only a Tamer has "no Digimon with digivolution
    // cards", so the clause fires. Nothing to trash means no trash pick (`Then`'s step 1 may not be
    // empty, so the clause is read on the board directly) — the only question is the Tamer.
    #[test]
    fn no_opponent_digimon_still_returns_a_tamer() {
        let c = digivolve_against(vec![inst(3, &["T-TAMER"])], &[Answer::Iids(vec![3])]);
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 3));
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-TAMER"),
            "the Tamer went to the BOTTOM of the deck"
        );
    }
}
