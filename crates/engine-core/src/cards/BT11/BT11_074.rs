//! BT11-074 BlackWarGreymon (X Antibody)（ブラックウォーグレイモンX抗体） — Black/Red Digimon, Lv.6, DP 13000, play cost 13, Mega,
//! [Dragonkin]/[X Antibody], Virus.
//! Digivolve: Black/Red Lv.5: Cost 5.  [Special Digivolution Condition] [Digivolve] 2 from
//! [BlackWarGreymon].
//! Effect: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//!         [Opponent's Turn][Once Per Turn] When your opponent's Digimon with the highest DP attacks,
//!           you may switch the target of attack to this Digimon.
//!         [Opponent's Turn][Once Per Turn] When a Digimon becomes unsuspended, if this Digimon has
//!           [BlackWarGreymon] or [X Antibody] in its digivolution cards, you may delete 1 of your
//!           opponent's Digimon with the lowest play cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the official `BlackRed Lv.5 cost 5` row = TWO single-colour OR lines (Black/Red Lv.5,
//!   cost 5) + the X-Antibody special line "[Digivolve] 2 from [BlackWarGreymon]" (bare exact name,
//!   cost 2).
//!
//! References: Q2102, Q2103.

use crate::card_query::catalog::bt11_074 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_074::DELETE_GATE;
use crate::decision::prompt::catalog::bt11_074::DELETE_PICK;
use crate::decision::prompt::catalog::bt11_074::SWITCH_GATE;

/// Q-equiv (BT9-040): whether a digivolution card (strictly below the active top) of `me` has a NAME
/// equal to "BlackWarGreymon" or "X Antibody" (alias-aware). The [X Antibody] TRAIT does NOT count.
fn has_named_under_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_BLACKWARGREYMON.matches(&d)
                || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() == ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
    let max_dp = CardNumber::highest(opp_digimon.iter().map(|iid| ctx.dp(iid)));
    if !max_dp.exists() {
        return false;
    }
    ctx.dp(&attacker) == max_dp
}

fn opponent_turn_switch_to_self(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&SWITCH_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

fn opponent_turn_unsuspend_delete(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    // Q2103: fires on ANY Digimon unsuspending (incl. the opponent's), so no `event.iid == self` gate.
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.facts.is_digimon) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_named_under_card(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    // "you may delete 1 opponent Digimon with the LOWEST play cost" — pick among the lowest-cost ties.
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    // ADR-0012 operation 3 through its ONE home: a Digimon with no play cost is outside the
    // comparison (ruling 56), so it is never "the lowest play cost".
    let cands: Vec<Iid> = extreme_play_cost_iids(ctx, opps, Extreme::Lowest);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-074",
    name: "ブラックウォーグレイモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from [BlackWarGreymon] (bare exact name).
        DigivolveReq {
            cost: 2,
            name_exact: Some("ブラックウォーグレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::X_ANTIBODY],
    properties: &[Property::Reboot],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When your opponent's Digimon with the highest DP attacks, you may switch the target of attack to this Digimon.",
                "【相手のターン】[ターンに1回]最もDPの高い相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方DP值最高的數碼寶貝攻擊時，可將攻擊對象變為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方DP最高的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When a Digimon becomes unsuspended, if this Digimon has [BlackWarGreymon] or [X Antibody] in its digivolution cards, you may delete 1 of your opponent's Digimon with the lowest play cost.",
                "【相手のターン】[ターンに1回]デジモンがアクティブになったとき、このデジモンの進化元に「ブラックウォーグレイモン」か「X抗体」があるなら、最も登場コストの低い相手のデジモン1体を消滅できる。",
                "【對方回合】［每回合1次］數碼寶貝為活動狀態時，此數碼寶貝的進化元中，若有「黑暗戰鬥暴龍獸」或「X抗體」，可以消滅對方1隻登場消耗值最低的數碼寶貝。",
                "【对方的回合】[每回合1次]当数码宝贝转换为活跃状态时，若此数码宝贝的进化源中存在“黑暗战斗暴龙兽”或“X抗体”，可以消灭对方1只登场费用最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                run: |ctx| opponent_turn_switch_to_self(ctx),
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opponent_turn_unsuspend_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [BlackWarGreymon] under-card source (so the name check passes after the X-evo).
    static BWG: CardDef = CardDef {
        number: "T-BWG",
        name: "ブラックウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BIG_ATK: CardDef = CardDef {
        number: "T-BA",
        name: "Bigatk",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SMALL_ATK: CardDef = CardDef {
        number: "T-SA",
        name: "Smallatk",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn two_lines_plus_x_special() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 5)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 5)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ブラックウォーグレイモン") && r.cost == 2)
        );
        assert!(CARD.properties.contains(&Property::Reboot));
    }

    // [Opponent's Turn]: the opponent's HIGHEST-DP Digimon (the 12000) attacks the player → switch the
    // target to this BlackWarGreymon. A lower-DP attacker would NOT trigger it.
    #[test]
    fn switches_highest_dp_attacker_to_self() {
        let reg = Registry::new(vec![&CARD, &BIG_ATK, &SMALL_ATK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-074"], false)); // BlackWarGreymon X (the new target)
        g.players[1].battle.push(inst(10, &["T-BA"], false)); // 12000 — the highest-DP attacker
        g.players[1].battle.push(inst(11, &["T-SA"], false)); // 5000 — a lower-DP Digimon
        g.players[1].deck = vec!["T-SA".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the highest-DP attacker offered the switch gate");
        // The attack was redirected onto the 13000 BlackWarGreymon (which survives the 12000 attacker).
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "BlackWarGreymon survives (13000 > 12000)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 12000 attacker lost the redirected battle"
        );
    }

    // [Opponent's Turn]: a lower-DP Digimon (the 5000) attacks → NOT the highest → no switch gate.
    #[test]
    fn no_switch_for_non_highest_attacker() {
        let reg = Registry::new(vec![&CARD, &BIG_ATK, &SMALL_ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-074"], false));
        g.players[1].battle.push(inst(10, &["T-BA"], false)); // 12000 (the highest, but NOT attacking)
        g.players[1].battle.push(inst(11, &["T-SA"], false)); // 5000 — the attacker
        g.players[1].deck = vec!["T-SA".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 11,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "a non-highest-DP attacker doesn't offer the switch"
        );
    }

    #[test]
    fn highest_dp_qualification_uses_attack_declaration() {
        static GAINS_DP: CardDef = CardDef {
            number: "T-GAINS-DP",
            name: "Gains DP",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(5000),
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(iid) = ctx.self_iid.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid,
                                delta: 10000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static LOSES_DP: CardDef = CardDef {
            number: "T-LOSES-DP",
            name: "Loses DP",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(iid) = ctx.self_iid.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid,
                                delta: -10000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for (attacker, qualifies) in [(&GAINS_DP, false), (&LOSES_DP, true)] {
            let reg = Registry::new(vec![&CARD, &BIG_ATK, &SMALL_ATK, attacker]);
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["BT11-074"], false));
            g.players[1]
                .battle
                .push(inst(10, &[attacker.number], false));
            g.players[1].battle.push(inst(11, &["T-BA"], false));
            g.players[0].security = vec![SecCard::down("T-SA".into())];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            });
            let mut offered_switch = false;
            let mut decisions = 0;
            while r == StepResult::AwaitDecision && decisions < 30 {
                decisions += 1;
                r = match e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone()
                {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        offered_switch = true;
                        e.answer_choice(Answer::Bool(false))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_ne!(r, StepResult::AwaitDecision, "attack finishes");
            assert_eq!(offered_switch, qualifies, "{}", attacker.number);
        }
    }

    // [Opponent's Turn] unsuspend: BlackWarGreymon X is owned by the NON-turn player (p1); on the
    // turn player's (p0's) turn, p0's own Digimon unsuspends in p0's unsuspend phase (Q2103: fires on
    // the opponent's unsuspend too), so p1's reactor fires and deletes p0's lowest-play-cost Digimon.
    #[test]
    fn unsuspend_deletes_lowest_cost_opponent() {
        let reg = Registry::new(vec![&CARD, &BWG, &BIG_ATK, &SMALL_ATK]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn ending; Pass → p0's turn, p0's unsuspend sweep fires Unsuspended for p0
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        // p1 (the NON-turn player after Pass) owns BlackWarGreymon X with a [BlackWarGreymon]
        // digivolution card — its `[Opponent's Turn]` box is live on p0's turn.
        g.players[1]
            .battle
            .push(inst(1, &["T-BWG", "BT11-074"], false));
        // p0's Digimon: a suspended one that unsuspends at p0's turn start (the trigger) + the two
        // delete candidates (cost 12 and cost 2 — the lowest).
        g.players[0].battle.push(inst(10, &["T-BA"], false)); // cost 12
        g.players[0].battle.push(inst(11, &["T-SA"], true)); // cost 2 (lowest) AND suspended → unsuspends
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // → p0's turn / unsuspend phase (p0's iid 11 unsuspends)
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    // only the lowest-cost (iid 11) should be a candidate.
                    assert!(
                        !options.contains(&10),
                        "the cost-12 Digimon is not the lowest"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.turn, 0, "now p0's turn");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 11),
            "the lowest-cost opponent Digimon was deleted"
        );
    }

    // Regression: "the lowest play cost" compares CURRENT play costs (N2, Q2647 — a
    // `Modifier::PlayCost` on the instance folds in). The printed-12 under a −11 buff costs 1 NOW,
    // below the printed-2 — it alone is the candidate. (The printed read offered the 2.)
    #[test]
    fn unsuspend_delete_candidate_is_the_lowest_current_cost() {
        let reg = Registry::new(vec![&CARD, &BWG, &BIG_ATK, &SMALL_ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1]
            .battle
            .push(inst(1, &["T-BWG", "BT11-074"], false));
        let mut big = inst(10, &["T-BA"], false); // printed 12
        big.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-11),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(big);
        g.players[0].battle.push(inst(11, &["T-SA"], true)); // printed 2, unsuspends at turn start
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        let mut asked = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    asked = true;
                    assert_eq!(options, vec![10], "cost 12 − 11 = 1 NOW is the sole lowest");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(asked, "the delete pick was offered");
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 10),
            "the current-lowest was deleted"
        );
    }
}
