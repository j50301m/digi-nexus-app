//! AD1-004 WarGreymon（ウォーグレイモン） — Digimon / Red·Black / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Dragonkin]/[ADVENTURE]/[Hero].
//! Digivolve: Red·Black Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[Greymon] in name or w/[ADVENTURE]/[Hero] trait: Cost 3
//! [Effect]
//!   ＜Raid＞ ＜Piercing＞
//!   [On Play] [When Digivolving] Delete 1 of your opponent's Digimon with as much or less DP as
//!     this Digimon.
//!   [All Turns] This Digimon gets +1000 DP for each of your Tamers' colors, and gains
//!     ＜Security A. +1＞ for every 3 such colors.
//!   [End of Your Turn] 1 of your Digimon may attack.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with as much or less DP
//!     as this Digimon with [Greymon] or [Omnimon] in its name.
//! [Security] (none)
//! Q&A: Q6055 — when the attacking carrier does NOT have [Greymon]/[Omnimon] in its name, the
//!   inherited effect STILL activates and uses up its [Once Per Turn]; only the DP reference /
//!   delete is skipped.
//!
//! Q&A references: Q2216.

use crate::card_query::catalog::ad1_004 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_004::DELETE_PICK;
use crate::decision::prompt::catalog::ad1_004::EOT_ATTACK_GATE;
use crate::decision::prompt::catalog::ad1_004::EOT_ATTACK_PICK;
use crate::decision::prompt::catalog::ad1_004::INHERITED_DELETE_PICK;

/// `[On Play][When Digivolving]`: MANDATORY delete of 1 opponent Digimon with effective DP ≤
/// this Digimon's (pre-effect snapshot). No candidate ⇒ silent skip.
fn delete_leq_dp(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dp = ctx.dp(&me);
    let Some(victim) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(dp), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
}

/// `[End of Your Turn]`: 1 of your Digimon may attack — gate, then the attacker pick, then the
/// N11b optional end-of-turn attack (player-or-Digimon target pool, suspends on declare).
fn end_of_turn_one_may_attack(ctx: &ActivationCtx) -> RunResult {
    // Pre-filter Digimon that can't possibly declare (suspended / summoning-sick without ＜Rush＞ /
    // attack- or suspend-restricted) so the gate is never a dead question. The op re-validates
    // full legality either way (the ST22-08 pre-filter set — this attack suspends on declare).
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            let Some(inst) = ctx.game.instance(iid) else {
                return false;
            };
            !inst.suspended()
                && (!inst.played_this_turn() || ctx.has_keyword(iid, Property::Rush))
                && !ctx.restricted(iid, Restriction::Attack)
                && !ctx.restricted(iid, Restriction::Suspend)
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EOT_ATTACK_GATE, |ctx| {
        let Some(attacker) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &EOT_ATTACK_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
            attacker,
            suspend: true, // a normal attack window — suspends on declare (unlike AD1-007's box)
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[When Attacking][Once Per Turn]` (Q6055): the activation is MANDATORY — the OPT
/// key burns even when the carrier lacks [Greymon]/[Omnimon] in its name; only the ≤-DP delete
/// is skipped then. Deliberately NO early-out name gate before the `Outcome::Sequence` return.
fn inherited_greymon_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Defensive self-trigger guard (spurious deliveries must NOT burn the key).
    let Event::Attacking { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *iid != me {
        return Ok(Outcome::Nothing);
    }
    // Q6055: no name ⇒ still an activation (EMPTY ops burn the §15-14-1 key), no delete.
    if !(ctx.matches_name(&me, &query::NAME_CONTAINS_GREYMON)
        || ctx.matches_name(&me, &query::NAME_CONTAINS_OMNIMON))
    {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    let dp = ctx.dp(&me);
    let mut ops = Vec::new();
    if let Some(victim) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(dp),
        false,
        &INHERITED_DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid: victim });
    }
    // Mandatory activation: return Ops even with no candidate, so the OPT key is spent.
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-004",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::ADVENTURE,
        crate::TypeTrait::HERO,
    ],
    digivolve: &[
        // Printed Red·Black Lv.5: Cost 4 — §4-24 two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.5 w/[Greymon] in name (§2-3-1-3 contains) OR w/[ADVENTURE]/[Hero] trait: Cost 3.
        DigivolveReq {
            name: Some("グレイモン"),
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["アドベンチャー"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["ヒーロー"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Raid, Property::Piercing],
    effect_texts: &[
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【登場時】【進化時】このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] 1 of your Digimon may attack.",
                "【自分のターン終了時】自分のデジモン1体でアタックできる。",
                "【我方回合結束時】可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合结束时】可以用我方的1只数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with as much or less DP as this Digimon with [Greymon] or [Omnimon] in its name.",
                "【アタック時】[ターンに1回]名称に「グレイモン」/「オメガモン」を含むこのデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻DP值低於等於名稱包含「暴龍獸」/「奧米加獸」的此數碼寶貝的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只DP不高于名称中包含“暴龙兽”/“奥米加兽”的此数码宝贝DP的数码宝贝。",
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
                run: |ctx| delete_leq_dp(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_leq_dp(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_one_may_attack(ctx),
            },
        ),
        // Inherited box (fires when THIS card is a digivolution card under the attacker).
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_greymon_delete(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_colors(&tamer_colors(
                    pctx.game,
                    pctx.registry,
                    pctx.controller,
                    |_| true,
                ))
                .nonzero()
            },
            grants: &[
                CountedModifier::Dp(1000),
                CountedModifier::SecurityAttackPer { amount: 1, per: 3 },
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 12;
        g.next_iid = 100;
        g
    }

    static OPP12: CardDef = CardDef {
        number: "T-O12W4",
        name: "T-O12W4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP13: CardDef = CardDef {
        number: "T-O13W4",
        name: "T-O13W4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static OPP9: CardDef = CardDef {
        number: "T-O9W4",
        name: "T-O9W4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // Tamers covering 2 colours each — for the [All Turns] colour count.
    static TAMER_RY: CardDef = CardDef {
        number: "T-TRYW4",
        name: "T-TRYW4",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TAMER_GB: CardDef = CardDef {
        number: "T-TGBW4",
        name: "T-TGBW4",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TAMER_PW: CardDef = CardDef {
        number: "T-TPWW4",
        name: "T-TPWW4",
        card_type: CardType::Tamer,
        colors: &[Color::Purple, Color::White],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Inherited-test carriers: one WITHOUT [Greymon]/[Omnimon] in name, one WITH.
    static TOP_PLAIN: CardDef = CardDef {
        number: "T-PLNW4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TOP_GREY: CardDef = CardDef {
        number: "T-GRYW4",
        name: "Testグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILW4",
        name: "T-FILW4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn data_lines() {
        assert_eq!(CARD.play_cost, 12);
        assert_eq!(CARD.dp, 12000);
        assert_eq!(
            CARD.digivolve.len(),
            5,
            "2 printed OR lines + 3 SDC OR lines"
        );
        // Printed: red OR black Lv.5 cost 4.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(5) && r.cost == 4)
        );
        // SDC: name-contains [Greymon] / trait [ADVENTURE] / trait [Hero], each Lv.5 cost 3.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("グレイモン") && r.level == Some(5) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アドベンチャー"] && r.level == Some(5) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ヒーロー"] && r.level == Some(5) && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Piercing));
    }

    // [On Play]: the ≤-DP delete is MANDATORY — the 12000-DP (equal) opponent is deleted, the
    // 13000-DP one is above the threshold and survives.
    #[test]
    fn on_play_deletes_leq_dp_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP12, &OPP13]);
        let mut g = game();
        g.players[0].hand = vec!["AD1-004".into()];
        g.players[1].battle = vec![inst(10, &["T-O12W4"]), inst(11, &["T-O13W4"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 12000-DP (equal DP qualifies) opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 13000-DP opponent is above the ≤-DP threshold"
        );
        assert_eq!(c.memory, 0, "the play cost 12 was paid");
    }

    // [When Digivolving]: digivolving into AD1-004 fires the same MANDATORY ≤-DP delete from
    // box #1 (not [On Play]'s #0).
    #[test]
    fn when_digivolving_deletes_leq_dp_opponent() {
        static RED5: CardDef = CardDef {
            number: "T-RED5W4",
            name: "T-RED5W4",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED5, &OPP12, &OPP13]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-RED5W4"]));
        g.players[0].hand = vec!["AD1-004".into()];
        g.players[1].battle = vec![inst(10, &["T-O12W4"]), inst(11, &["T-O13W4"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 12000-DP (equal DP qualifies) opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 13000-DP opponent is above the ≤-DP threshold"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("AD1-004"),
            "the digivolution completed"
        );
    }

    // [All Turns]: +1000 DP per distinct Tamer colour; ＜Security A. +1＞ per FULL 3 colours
    // (n/3): 2 colours ⇒ no grant, 4 ⇒ +1, 6 ⇒ +2. Revert n/3 to a flat ≥3 check and the
    // 6-colour case fails.
    #[test]
    fn all_turns_scales_dp_and_security_attack_with_tamer_colors() {
        let reg = Registry::new(vec![&CARD, &TAMER_RY, &TAMER_GB, &TAMER_PW]);
        // 2 colours: +2000 DP, no ＜Security A.＞ grant.
        let mut g = game();
        g.players[0].battle = vec![inst(1, &["AD1-004"]), inst(2, &["T-TRYW4"])];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 14000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 14000, "2 colours ⇒ +2000");
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .iter()
                .any(|m| matches!(m, Modifier::Keyword(Property::SecurityAttack(_)))),
            "2 colours < 3 ⇒ no ＜Security A.＞"
        );
        // 4 colours: +4000 DP, ＜Security A. +1＞ (4 / 3 = 1).
        g.players[0].battle.push(inst(3, &["T-TGBW4"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 16000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 16000, "4 colours ⇒ +4000");
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Keyword(Property::SecurityAttack(1))),
            "4 colours ⇒ ＜Security A. +1＞"
        );
        // 6 colours: +6000 DP, ＜Security A. +2＞ (6 / 3 = 2 — "for every 3").
        g.players[0].battle.push(inst(4, &["T-TPWW4"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 18000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 18000, "6 colours ⇒ +6000");
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Keyword(Property::SecurityAttack(2))),
            "6 colours ⇒ ＜Security A. +2＞ (one +1 per full 3)"
        );
    }

    // [End of Your Turn]: the gate is offered; accepting drives a real end-of-turn attack whose
    // target pool includes the PLAYER (security is checked) and that suspends on declare.
    #[test]
    fn end_of_turn_one_of_your_digimon_may_attack_the_player() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = game();
        g.memory = 0; // Pass hands memory to p1, ending p0's turn → the [End of Your Turn] window
        g.players[0].battle.push(inst(1, &["AD1-004"]));
        g.players[1].security = vec![SecCard::down("T-FILW4".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                offered = true;
            }
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered = true;
                    e.answer_choice(Answer::Bool(true)) // accept the attack
                }
                // The EndOfTurnAttack target offer: mode 0 = decline, mode 1 = first legal
                // target (the player — p1 has no suspended Digimon).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![1])), // the attacker pick
            };
        }
        assert!(offered, "the [End of Your Turn] attack gate was offered");
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the end-of-turn attack reached the player (security checked)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "this box's attack suspends on declare (suspend: true)"
        );
    }

    // Q6055: a carrier WITHOUT [Greymon]/[Omnimon] in its name attacks — the inherited box
    // activates anyway, burning its [Once Per Turn] (no delete). A SECOND attack the same turn
    // by the (now qualifying) carrier does nothing: the key is already spent. Revert the
    // empty-`Ops` activation to `Outcome::Nothing` and the second attack DOES delete → fails.
    #[test]
    fn inherited_q6055_burns_opt_even_without_greymon_name() {
        let reg = Registry::new(vec![&CARD, &TOP_PLAIN, &TOP_GREY, &OPP9, &FILL]);
        let mut g = game();
        // AD1-004 BURIED under a non-[Greymon]/[Omnimon] top.
        g.players[0].battle.push(inst(1, &["AD1-004", "T-PLNW4"]));
        g.players[1].battle.push(inst(10, &["T-O9W4"]));
        g.players[1].security = vec![
            SecCard::down("T-FILW4".into()),
            SecCard::down("T-FILW4".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no [Greymon]/[Omnimon] in the carrier's name ⇒ no delete (Q6055)"
        );
        // Same turn: swap the carrier's top to a [Greymon]-named card and unsuspend it — the
        // inherited box is now at its §15-14-1 cap, so the second attack still deletes nothing.
        let mut g2 = e.committed().clone();
        if let Some(i) = g2.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            i.suspended = false;
            *i.stack_mut().last_mut().unwrap() = "T-GRYW4".into();
        }
        let mut e2 = Engine::new(g2, &reg);
        let mut r = e2.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e2.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e2.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the [Once Per Turn] was already used up by the non-qualifying attack (Q6055)"
        );
    }

    // The positive half: a [Greymon]-named carrier's attack DOES delete the ≤-DP opponent
    // (proves the Q6055 test's survivals come from the burnt key, not a broken delete).
    #[test]
    fn inherited_deletes_for_greymon_named_carrier() {
        let reg = Registry::new(vec![&CARD, &TOP_GREY, &OPP9, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["AD1-004", "T-GRYW4"]));
        g.players[1].battle.push(inst(10, &["T-O9W4"]));
        g.players[1].security = vec![SecCard::down("T-FILW4".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the 9000-DP opponent (≤ the carrier's 12000) was deleted"
        );
    }
}
