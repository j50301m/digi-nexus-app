//! EX7-014 Volcanicdramon（ヴォルケニックドラモン） — Red Digimon, Lv.6, DP 13000, play cost 13, Mega, Virus, [Earth Dragon].
//! Digivolve: Red/Black Lv.5: Cost 5 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Effect]
//!   [On Play] [When Attacking] Delete 1 of your opponent's Digimon with the lowest DP.
//!   [When Digivolving] Your opponent can't play or move Digimon with 6000 DP or less until the end of
//!     their turn.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your
//!     effects, you may play 1 Digimon card with the [Machine Dragon] or [Sky Dragon] trait from your
//!     hand without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3833 — the [When Digivolving] lock bars the opponent from BOTH playing AND moving Digimon with
//!           ≤6000 DP. Q3835 includes moving battle→breeding by P-143's effect.
//!   Q6509 — the play half also stops the opponent playing a ≤6000 DP Digimon into their BREEDING area
//!           (the existing play reader already covers every play choke).
//!   Q4673-Q4676 — a "your opponent can't play XX" lock affects the opponent PLAYER (their actions AND
//!           effects can't play the barred cards).
//!   Q3836 — a card played by the [All Turns] effect can't then be placed for the SAME DigiXros that
//!           caused the leave (out of scope: DigiXros material selection is fixed at declaration).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_014::LEAVE_PLAY_GATE;
use crate::decision::prompt::catalog::ex7_014::LOWEST_DELETE;

/// The delete metric: live DP, existence preserved. Ruling 57 invariant A (§2-5-3 / Q6480 /
/// Q6267): a DP-LESS Digimon has no DP at all, so it neither sets nor ties the DP extreme —
/// `NoDP` is not `DP(0)`.
fn eff_dp(ctx: &Ctx, iid: Iid) -> CardNumber<i32> {
    ctx.dp(&iid)
}

/// A [Machine Dragon] or [Sky Dragon] trait Digimon (the [All Turns] play payoff).
fn machine_or_sky_dragon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex7_014::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex7_014::TRAIT_EXACT_2.matches(&d))
}

/// `[On Play]`/`[When Attacking]`: delete 1 opponent Digimon with the lowest DP.
fn delete_lowest(ctx: &Ctx) -> RunResult {
    delete_one_lowest_opponent(ctx, eff_dp, &LOWEST_DELETE)
}

/// `[When Digivolving]`: opponent can't PLAY or MOVE Digimon ≤6000 DP until their turn end.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![
        Op::SetOpponentCantPlayDigimonUnderDpByEffect {
            player: opp,
            dp: 6000,
        },
        Op::SetOpponentCantMoveDigimonUnderDpByEffect {
            player: opp,
            dp: 6000,
        },
    ]))
}

/// `[All Turns][Once Per Turn]` would-leave (not by your effects) → may play a [Machine Dragon]/[Sky
/// Dragon] Digimon from hand for free. Runs ops but does NOT prevent the leave.
fn when_would_leave(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "other than by your effects": skip when the leave was caused by the controller's OWN effect.
    if iid != me || by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], machine_or_sky_dragon, &LEAVE_PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-014",
    name: "ヴォルケニックドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    // §4-24 dual-colour Red/Black Lv.5 cost 5 = two single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EARTH_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] Delete 1 of your opponent's Digimon with the lowest DP.",
                "【登場時】【アタック時】最もDPの低い相手のデジモン1体を消滅させる。",
                "【登場時】【攻擊時】消滅對方1隻DP值最低的數碼寶貝。",
                "【登场时】【攻击时】消灭对方1只DP最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Your opponent can't play or move Digimon with 6000 DP or less until the end of their turn.",
                "【進化時】相手のターン終了まで、相手はDP6000以下のデジモンを登場できず、移動できない。",
                "【進化時】在對方回合結束前，對方DP值6000以下的數碼寶貝無法登場、無法移動。",
                "【进化时】直到对方的回合结束为止，对方无法登场、移动DP不高于6000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, you may play 1 Digimon card with the [Machine Dragon] or [Sky Dragon] trait from your hand without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、自分の手札から、特徴に「機竜型」/「天竜型」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，從我方手牌中，1張擁有「機龍型」/「天龍型」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从我方的手牌中，不支付费用登场1张拥有“机龙型”/“天龙型”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_would_leave(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DV_BASE: CardDef = CardDef {
        number: "T-DVB",
        name: "Baseドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A ≤6000 DP Lv.3 — the lowest-DP delete target.
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MACHDRA: CardDef = CardDef {
        number: "T-MACH",
        name: "Machドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MACHINE_DRAGON],
        ..CardDef::EMPTY
    };
    // An opponent Option whose [Main] deletes iid 1 — drives the WouldLeaveSelf box (BT19-041 idiom).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [On Play]: delete the opponent's lowest-DP Digimon. `delete_one_extremum_opponent` short-circuits
    // straight to the single extremum without a pick when there's no tie (unlike the generic
    // `pick_digimon_prompt`), so no answer is scripted here.
    #[test]
    fn on_play_deletes_opponent_with_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &SMALL, &DV_BASE]);
        let mut g = base_game();
        g.memory = 15; // above the play cost of 13
        g.players[0].hand = vec!["EX7-014".into()];
        g.players[1].battle.push(inst(20, &["T-SMALL"], false)); // 3000 DP — lowest
        g.players[1].battle.push(inst(21, &["T-DVB"], false)); // 7000 DP
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the lowest-DP opponent Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the higher-DP one survives"
        );
    }

    // [When Attacking] (same shared body): declaring an attack ALSO deletes the opponent's lowest-DP
    // Digimon, independent of the attack's own target/outcome.
    #[test]
    fn when_attacking_deletes_opponent_with_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &SMALL, &DV_BASE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-014"], false));
        g.players[1].battle.push(inst(20, &["T-SMALL"], false)); // 3000 DP — lowest, deleted by the effect
        g.players[1].battle.push(inst(21, &["T-DVB"], true)); // suspended — the attack's own target
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(21),
            },
            &[], // unique min DP → no-tie short-circuit, no pick
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the lowest-DP opponent Digimon deleted by [When Attacking]"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker (13000 DP) survives its own battle against the 7000-DP target"
        );
    }

    // [When Digivolving]: emits BOTH the play lock AND the GAP-14move move lock aimed at the opponent.
    #[test]
    fn when_digivolving_sets_both_play_and_move_locks() {
        let reg = Registry::new(vec![&CARD, &DV_BASE]);
        let mut g = base_game();
        g.memory = 10; // above the digivolve cost of 5
        g.players[0].battle.push(inst(1, &["T-DVB"], false));
        g.players[0].hand = vec!["EX7-014".into()];
        g.players[0].deck = vec!["T-DVB".into()]; // §8-1-3 bonus draw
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
        let c = e.committed();
        assert_eq!(
            c.cant_play_digimon_under_dp_by_effect,
            Some((1, 6000)),
            "opponent barred from playing ≤6000 DP Digimon"
        );
        assert_eq!(
            c.cant_move_digimon_under_dp_by_effect,
            Some((1, 6000)),
            "GAP-14move: opponent also barred from moving ≤6000 DP Digimon"
        );
    }

    // [All Turns][Once Per Turn] would-leave NOT by your effect: an opponent effect deletes
    // Volcanicdramon → may play a [Machine Dragon]/[Sky Dragon] Digimon from hand for free (the leave
    // still proceeds — this box never prevents).
    #[test]
    fn would_leave_by_opponent_plays_machine_dragon_from_hand() {
        let reg = Registry::new(vec![&CARD, &MACHDRA, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — their effect deletes p0's Volcanicdramon (a leave)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0; // must not read as "on p0's side" or the attack/turn-end gate would misfire
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX7-014"], false));
        g.players[0].hand = vec!["T-MACH".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Volcanicdramon left the battle area (deleted)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MACH")),
            "the [Machine Dragon] Digimon was played from hand for free"
        );
        assert!(c.players[0].hand.is_empty());
    }

    // [All Turns] would-leave BY YOUR OWN EFFECT is excluded ("other than by your effects") — no gate,
    // no free play, even though the same OPP_DELETE marker card is used (just controlled by p0 here).
    #[test]
    fn would_leave_by_own_effect_is_not_offered_free_play() {
        let reg = Registry::new(vec![&CARD, &MACHDRA, &OPP_DELETE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-014"], false));
        g.players[0].hand = vec!["T-MACH".into(), "T-OD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 1,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "still deleted — this box never prevents"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-MACH"),
            "no free play offered — the leave was caused by the controller's own effect"
        );
    }
}
