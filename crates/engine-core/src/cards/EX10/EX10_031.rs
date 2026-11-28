//! EX10-031 DarkKnightmon（ダークナイトモン） — Digimon / Black·Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Dark Knight]/[Bagra Army]/[Twilight].
//! Digivolve: Black·Purple Lv.4: Cost 4 (printed dual-colour → TWO single-colour OR lines, §4-24).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Knightmon] in text: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Until your opponent's turn ends, their ＜De-Digivolve＞ effects don't
//!     affect 1 of your Digimon, and it gets +3000 DP.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area, you may play 1 play cost
//!     4 or lower card from its digivolution cards without paying the cost.
//! [Special Play Condition]
//!   DigiXros -1: [SkullKnightmon]×[DeadlyAxemon]
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the
//!     attack target to this Digimon.
//! [Security] (none)
//! Q&A:
//!   Q5090 — "a card with [X] in its text" = name / traits / effects / inherited / (Rule) / digivolve /
//!     DNA / DigiXros / burst / App Fusion / Link / Assembly (e.g. [DarkKnightmon] counts).
//!
//! References: Q5846.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_031::LEAVE_GATE;
use crate::decision::prompt::catalog::ex10_031::LEAVE_PICK;
use crate::decision::prompt::catalog::ex10_031::PROTECT_PICK;
use crate::decision::prompt::catalog::ex10_031::REDIRECT_GATE;

/// `[On Play][When Digivolving]`: 1 of your Digimon becomes immune to the opponent's ＜De-Digivolve＞
/// AND gains +3000 DP until the opponent's turn ends.
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::your_digimon());
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &PROTECT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantImmunity {
            targets: vec![target.clone()],
            immunity: Immunity::DeDigivolveByOpponentEffects,
            duration: dur.clone(),
        },
        Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: dur,
        },
    ]))
}

/// `[All Turns][OPT]` `When::WouldLeaveSelf`: optionally play 1 ≤4-cost card from this card's own
/// digivolution cards for free (does NOT prevent the leave — the card is played as it departs).
fn would_leave_play_from_dv(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Under-cards (strictly below the top) that are playable Digimon/Tamer cards with play cost ≤ 4.
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| d.is_play_cost_at_most(4))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LEAVE_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &LEAVE_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[Opponent's Turn][OPT]` (`When::WhenOpponentAttacks`): change the attacking opponent's
/// target to the carrier.
fn inherited_redirect(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&REDIRECT_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-031",
    name: "ダークナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Knightmon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Knightmon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_KNIGHT,
        crate::TypeTrait::BAGRA_ARMY,
        crate::TypeTrait::TWILIGHT,
    ],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スカルナイトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["デッドリーアックスモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 1,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
            ),
        },
        EffectText {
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
                "[On Play] [When Digivolving] Until your opponent's turn ends, their ＜De-Digivolve＞ effects don't affect 1 of your Digimon, and it gets +3000 DP.",
                "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体は相手の≪退化≫の効果を受けず、DP+3000。",
                "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝不受對方《退化》的效果影響、DP值+3000。",
                "【登场时】【进化时】直到对方的回合结束为止，我方1只数码宝贝不受到对方的《退化》效果影响，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, you may play 1 play cost 4 or lower card from its digivolution cards without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、登場コスト4以下のカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，1張登場消耗值4以下的卡片不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张登场费用不高于4的卡牌。",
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
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_leave_play_from_dv(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_redirect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KNIGHT4: CardDef = CardDef {
        number: "T-KN4",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A ≤4-cost under-card for the WouldLeave play.
    static UNDER4: CardDef = CardDef {
        number: "T-UND4",
        name: "Under4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OWN: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A wall that wins any battle it is in — used both as the opposing killer and as the carrier
    // that survives the redirected attack.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The SDC Lv.4 w/[Knightmon]-in-name line: a Knightmon Lv.4 digivolves into DarkKnightmon for
    // cost 3 (cheaper than the plain Lv.4 line's 4).
    #[test]
    fn knightmon_text_sdc_line_costs_three() {
        let reg = Registry::new(vec![&CARD, &KNIGHT4]);
        let from = reg.get("T-KN4").unwrap();
        let cost = CARD
            .digivolve
            .iter()
            .filter(|req| crate::sim::digivolve_line_ok(req, &&crate::LiveCard::loose(from)))
            .map(|req| req.cost)
            .min();
        assert_eq!(
            cost,
            Some(3),
            "the [Knightmon]-text SDC line (cost 3) is cheapest for a Knightmon source"
        );
    }

    // [On Play]: the chosen ally carries the ＜De-Digivolve＞ immunity and +3000 DP on the board.
    #[test]
    fn on_play_grants_dedigivolve_immunity_and_dp() {
        let reg = Registry::new(vec![&CARD, &OWN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-OWN"]));
        g.players[0].hand = vec!["EX10-031".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 2), 4000 + 3000);
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .iter()
                .any(|m| matches!(m, Modifier::Immune(Immunity::DeDigivolveByOpponentEffects))),
            "the same target also carries the opponent-scoped ＜De-Digivolve＞ immunity"
        );
        assert_eq!(c.memory, 10 - 7, "only the play cost was paid");
    }

    // [When Digivolving]: the same body runs off the other timing.
    #[test]
    fn when_digivolving_grants_immunity_and_dp() {
        let reg = Registry::new(vec![&CARD, &OWN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        // T-OWN is Black Lv.4 but NOT named [Knightmon], so exactly one cost line qualifies (4) and
        // the engine raises no cost-line `ChooseMode`.
        g.players[0].battle.push(inst(2, &["T-OWN"]));
        g.players[0].hand = vec!["EX10-031".into()];
        g.players[0].deck = vec!["T-OWN".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            7000 + 3000,
            "DarkKnightmon's own 7000 plus the +3000 it granted itself"
        );
        assert_eq!(c.memory, 10 - 4);
    }

    /// Send a DarkKnightmon whose digivolution card is `under` into a battle it loses, running
    /// `script` through the `[All Turns][OPT]` would-leave box. Returns the committed board.
    fn lose_battle_with_under(under: &'static CardDef, script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, under, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &[under.number, "EX10-031"]));
        let mut wall = inst(9, &["T-BIG"]);
        wall.suspended = true;
        g.players[1].battle.push(wall);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(9),
            },
            script,
        );
        e.committed().clone()
    }

    // [All Turns][OPT] would-leave: the ≤4-cost digivolution card is played as DarkKnightmon dies.
    #[test]
    fn would_leave_plays_le4_from_dv() {
        let c = lose_battle_with_under(
            &UNDER4,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the box plays a card as it leaves — it does not prevent the leave"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-UND4".to_string()]),
            "the ≤4-cost digivolution card entered play on its own"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"EX10-031".to_string())
        );
        assert_eq!(c.memory, 3, "played without paying its cost 4");
    }

    // An under-card with play cost 5 is not eligible → nothing is asked and nothing enters play.
    #[test]
    fn would_leave_skips_over_4_cost_under() {
        static UNDER5: CardDef = CardDef {
            number: "T-UND5",
            name: "Under5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let c = lose_battle_with_under(&UNDER5, &[]);
        assert!(c.players[0].battle.is_empty());
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-UND5".to_string())
        );
    }

    // Inherited [Opponent's Turn][OPT]: the attack aimed at the player lands on the carrier instead.
    #[test]
    fn inherited_redirects_attack() {
        let reg = Registry::new(vec![&CARD, &OWN, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p1 attacks)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        // DarkKnightmon buried under a wall → its inherited box is live and the carrier survives.
        g.players[0].battle.push(inst(1, &["EX10-031", "T-BIG"]));
        g.players[0].security = vec!["T-OWN".into(), "T-OWN".into()];
        g.players[1].battle.push(inst(9, &["T-OWN"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the attack never reached the player — no security was checked"
        );
        assert!(
            c.players[1].battle.is_empty(),
            "the redirected attacker lost the battle against the 12000 carrier"
        );
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
    }
}
