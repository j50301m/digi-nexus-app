//! BT22-063 Alphamon（アルファモン） — Digimon / Black·Yellow / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Holy Warrior][X Antibody][Royal Knight][CS].
//! Digivolve: Black/Yellow Lv.5: Cost 4 (the two single-colour OR lines, §4-24).
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait: Cost 3 / While you have 3 or
//!     fewer security cards, [Kyoko Kuremi]: Cost 5
//!   ＜Reboot＞ ＜Blocker＞
//!   [On Play] [When Digivolving] [When Attacking] 1 of your opponent's Digimon gets -5000 DP for the
//!     turn.
//!   [All Turns] [Once Per Turn] When this Digimon suspends, if [Kyoko Kuremi] is in this Digimon's
//!     digivolution cards or if this Digimon's stack has 2 or more same-level cards, it gets +3000 DP
//!     until your opponent's turn ends. Then, this Digimon unsuspends.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4921, Q4922, Q6683, Q6688.

use crate::card_query::catalog::bt22_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_063::DEBUFF_PICK;

/// The "[Kyoko Kuremi]: Cost 5" Tamer-source line condition — "while you have 3 or fewer security
/// cards". A purely static security-count read (safe inside `digivolve_costs`, not `collect_modifiers`).
fn kyoko_line_while_le3_security(c: &PersistentCtx) -> bool {
    c.game.security_len(c.controller) <= 3
}

/// `[On Play]/[When Digivolving]/[When Attacking]`: 1 opponent Digimon gets -5000 DP for the turn.
fn debuff_opponent(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -5000,
        duration: Duration::ThisTurn,
    }]))
}

/// Whether [Kyoko Kuremi] is in `iid`'s digivolution cards OR `iid`'s stack has ≥2 same-level cards
/// (Q4921: among ALL stacked cards, top included).
fn kyoko_under_or_same_level(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    if inst
        .under_cards(ctx.registry)
        .any(|(_, d)| query::NAME_EXACT_KYOKO_KUREMI.matches(&d))
    {
        return true;
    }
    // 2+ stacked cards (the TOP's printed level included, Q6768/Q6808) share a level.
    stack_has_same_level_pair(ctx.game, ctx.registry, iid)
}

/// `[All Turns][Once Per Turn]` `When::WhenSuspended` (self): conditional +3000 until the opponent's
/// turn ends, THEN unsuspend (the unsuspend is unconditional, Q4922).
fn on_suspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon suspends"
    }
    let mut ops: Vec<Op> = Vec::new();
    if kyoko_under_or_same_level(ctx, me.clone()) {
        ops.push(Op::ModifyDp {
            iid: me.clone(),
            delta: 3000,
            duration: until_their_turn_end(ctx),
        });
    }
    // "Then, this Digimon unsuspends." — always (Q4922).
    ops.push(Op::Unsuspend { iid: me });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-063",
    name: "アルファモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Vaccine,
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
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            traits: &["CS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    // [X Antibody] canonical spelling = "X-Antibody" (hyphenated).
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    // "While you have 3 or fewer security cards, [Kyoko Kuremi]: Cost 5" — the N4 Tamer-source line.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("暮海杏子"),
        from_name_contains: None,
        from_pred: None,
        cost: 5,
        condition: kyoko_line_while_le3_security,
    }],
    properties: &[Property::Reboot, Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] 1 of your opponent's Digimon gets -5000 DP for the turn.",
                "【登場時】【進化時】【アタック時】ターン終了まで、相手のデジモン1体をDP-5000。",
                "【登場時】【進化時】【攻擊時】在回合結束前，對方1隻數碼寶貝的DP值-5000。",
                "【登场时】【进化时】【攻击时】直到回合结束为止，对方1只数码宝贝的DP-5000。",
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
                "[All Turns] [Once Per Turn] When this Digimon suspends, if [Kyoko Kuremi] is in this Digimon's digivolution cards or if this Digimon's stack has 2 or more same-level cards, it gets +3000 DP until your opponent's turn ends. Then, this Digimon unsuspends.",
                "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、このデジモンの進化元に「暮海杏子」があるか、このデジモンにLv.の同じカードが2枚以上重ねられているなら、相手のターン終了まで、このデジモンをDP+3000。その後、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，若此數碼寶貝的進化元中有「暮海杏子」，或疊放在此數碼寶貝、相同Lv.的卡片有2張以上，在對方回合結束前，此數碼寶貝的DP值+3000。之後，將此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，若此数码宝贝的进化源中存在“暮海杏子”，或此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则直到对方的回合结束为止，此数码宝贝的DP+3000。此后，将此数码宝贝转换为活跃状态。",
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
                run: |ctx| debuff_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KYOKO: CardDef = CardDef {
        number: "T-KYOKO",
        name: "暮海杏子",
        card_type: CardType::Tamer,
        colors: &[Color::Black, Color::Yellow],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_and_traits() {
        assert!(CARD.properties.contains(&Property::Reboot));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            test_base_traits(&CARD).any(|t| t == "X抗体"),
            "canonical hyphenated trait"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
    }

    // [On Play]: 1 opponent Digimon gets -5000 DP for the turn.
    #[test]
    fn on_play_debuffs_opponent_5000() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-063".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            12000 - 5000,
            "the opponent Digimon got -5000 DP for the turn"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Alphamon debuffs an opponent Digimon.
    #[test]
    fn when_digivolving_debuffs_opponent_5000() {
        let reg = Registry::new(vec![&CARD, &LV5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"], false));
        g.players[0].hand = vec!["BT22-063".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            12000 - 5000,
            "the opponent Digimon got -5000 DP for the turn"
        );
    }

    // N4 target: Kyoko (Tamer, ≤3 security) can digivolve into Alphamon via the conditional
    // `[Kyoko Kuremi]: Cost 5` line, driven through the public `Action::Digivolve` path. (The
    // −N discount route N4 rides is integration-tested in `sim::decode_and_pile_cleanup_tests::n4_*`.)
    #[test]
    fn kyoko_line_available_at_le3_security() {
        let reg = Registry::new(vec![&CARD, &KYOKO, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-KYOKO"], false)); // Kyoko Tamer source
        g.players[0].hand = vec!["BT22-063".into()];
        g.players[0].deck = vec!["T-L5".into(); 5]; // §8-1-3 draw
        g.players[0].security = vec!["T-L5".into(); 3]; // ≤3 → the conditional line is available
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![])); // Alphamon's on-digivolve debuff has no target here
        }
        let c = e.committed();
        let top = crate::find_instance(c, 1)
            .and_then(|(p, ix)| c.players[p].battle[ix].stack_top().cloned());
        assert_eq!(
            top.as_deref(),
            Some("BT22-063"),
            "Kyoko digivolved into Alphamon"
        );
        assert_eq!(c.memory, 10 - 5, "paid the ≤3-security line cost 5");
    }

    // The conditional line is UNAVAILABLE with 4+ security → the digivolve action is rejected.
    #[test]
    fn kyoko_line_unavailable_with_four_security() {
        let reg = Registry::new(vec![&CARD, &KYOKO, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-KYOKO"], false));
        g.players[0].hand = vec!["BT22-063".into()];
        g.players[0].deck = vec!["T-L5".into(); 5];
        g.players[0].security = vec!["T-L5".into(); 4]; // 4 > 3 → line not offered
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let top = crate::find_instance(c, 1)
            .and_then(|(p, ix)| c.players[p].battle[ix].stack_top().cloned());
        assert_eq!(
            top.as_deref(),
            Some("T-KYOKO"),
            "no digivolve — the ≤3-security line is unavailable"
        );
    }

    // [All Turns] on suspend: with [Kyoko Kuremi] under it, +3000 and it unsuspends.
    #[test]
    fn suspend_with_kyoko_under_grants_3000_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &KYOKO, &LV5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 30;
        // Alphamon with Kyoko in its digivolution cards, on the field, unsuspended, with a foe to attack.
        g.players[0]
            .battle
            .push(inst(1, &["T-KYOKO", "BT22-063"], false));
        let mut opp = inst(10, &["T-OPP"], true);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let dp_before = crate::effective_dp(&g, &reg, 1);
        let mut e = Engine::new(g, &reg);
        // Alphamon attacks (suspends on declaration) → [All Turns] fires.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            // Alphamon's [When Attacking] -5000 DP is a FORCED pick (a target exists: iid 10); the
            // only opponent Digimon is iid 10, so answer it — an empty answer stalls the action.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        if let Some(alpha) = c.players[0].battle.iter().find(|i| i.iid == 1) {
            assert!(
                !alpha.suspended,
                "Alphamon unsuspended after attacking (Q4922)"
            );
            assert_eq!(
                crate::effective_dp(c, &reg, 1),
                dp_before + 3000,
                "+3000 (Kyoko in digivolution cards)"
            );
        } else {
            panic!("Alphamon should still be on the field");
        }
    }
}
