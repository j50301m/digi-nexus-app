//! BT11-107 Hades Force（ハデスフォース） — Black/Red Option, play cost 7.
//! Effect: When you would use this card, if you have a Digimon with [X Antibody] in its digivolution
//!           cards in play, reduce the cost by 2.
//!         [Main] Choose any number of your opponent's Digimon and/or Tamers whose combined play costs
//!           are less than or equal to the play cost of 1 of your Digimon with [Greymon] in its name,
//!           and delete all of the chosen cards. Then, 1 of your Digimon with [Greymon] in its name may
//!           attack a player.
//! Inherited: (none)
//! Security: [Security] Delete 1 of your opponent's Digimon with the highest play cost.
//!
//! Whole-card ownership. Boxes:
//!
//! References: Q1785, Q1834, Q2134, Q2135, Q2136, Q2137, Q5248, §11-2.

use crate::card_query::catalog::bt11_107 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_107::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt11_107::DELETE_PICK;
use crate::decision::prompt::catalog::bt11_107::SEC_DELETE_PICK;

/// `play_cost_mods`: −2 while the controller has a field Digimon with the card NAMED [X Antibody]
/// (`name_is`, the card "X Antibody" — NOT the "X-Antibody" trait; Q1834/BT9-040: "[X Antibody] in
/// its name/digivolution cards" is a card-NAME match, the trait doesn't count — matches siblings
/// BT11-062/064/069) among its digivolution cards (strictly below each top).
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let has = pctx.game.battle(pctx.controller).any(|inst| {
        inst.under_cards(pctx.registry)
            .any(|(_, d)| query::PRINTED_1.matches(&d))
    });
    if has { 2 } else { 0 }
}

/// The PRINTED play cost of a battle-area instance's top card — the `[Main]` budget's yardstick on
/// BOTH sides of its comparison (ADR-0012 operation 2 / ㊹-補). `None` = that card HAS no play
/// cost, which is not a play cost of 0 (ruling 56 / Q843): it can neither be the cap (the "highest
/// play cost among your [Greymon]" extreme) nor spend out of the budget (ruling 57 (1) / Q856).
fn printed_play_cost_of(ctx: &Ctx, iid: Iid) -> CardNumber<i32> {
    top_card_def(ctx.game, ctx.registry, iid).map_or(CardNumber::ABSENT, |d| d.printed_play_cost())
}

/// The controller's [Greymon]-name field Digimon.
fn your_greymon(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_CONTAINS_GREYMON))
}

fn main_hades_force(ctx: &Ctx) -> RunResult {
    // "the play cost of 1 of your [Greymon]-name Digimon" — use the MAX (most generous; Q2134 lets the
    // player pick a smaller sum). No priced [Greymon] skips the deletion; the independent attack still follows.
    let greymon = your_greymon(ctx);
    let cap = CardNumber::highest(
        greymon
            .iter()
            .map(|iid| printed_play_cost_of(ctx, iid.clone())),
    );
    if !cap.exists() {
        return attack_after_deletions(ctx);
    };
    let mut ops: Vec<Op> = Vec::new();
    // 1. Pool = opponent Digimon AND opponent Tamers; sum-cap on PRINTED play cost ≤ cap (the cap
    // is read the same way — one yardstick per comparison).
    let mut pool: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon());
    let opp_tamers = Filter::opponent_digimon().card_type(Some(CardType::Tamer));
    pool.extend(ctx.all_digimons(opp_tamers));
    if !pool.is_empty() {
        let chosen = ctx.pick_from_iids_sum_capped_play_cost_prompt(pool, cap, &DELETE_PICK)?;
        let batch_targets = chosen;
        ops.extend(
            Simultaneous::Delete {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    if ops.is_empty() {
        return attack_after_deletions(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        attack_after_deletions(ctx)
    }))
}

fn attack_after_deletions(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let attackers = greymon_player_attackers(ctx);
    if !attackers.is_empty()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::OptionalDigimonAttack {
            attacker,
            scope: OptionalAttackScope::Player,
            end_of_turn: false,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// Your [Greymon]-name Digimon that could legally declare an attack on the PLAYER right now (§11-2 via
/// the shared effect-attack legality source).
fn greymon_player_attackers(ctx: &Ctx) -> Vec<Iid> {
    your_greymon(ctx)
        .into_iter()
        .filter(|a| ctx.can_effect_attack(a, OptionalAttackScope::Player))
        .collect()
}

fn security_delete_highest(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    // "Delete 1 … with the highest play cost" — ADR-0012 operation 3, every candidate priced
    // through ONE accessor. A single delete; ties at the top are a player choice.
    let cands = extreme_play_cost_iids(ctx, opps, Extreme::Highest);
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // no opponent Digimon
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SEC_DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-107",
    name: "ハデスフォース",
    card_type: CardType::Option,
    colors: &[Color::Black, Color::Red],
    play_cost: CardNumber::new(7),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's Digimon with the highest play cost.",
                "【セキュリティ】最も登場コストの高い相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻登場消耗值最高的數碼寶貝。",
                "【安防】消灭对方1只登场费用最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Choose any number of your opponent's Digimon and/or Tamers whose combined play costs are less than or equal to the play cost of 1 of your Digimon with [Greymon] in its name, and delete all of the chosen cards. Then, 1 of your Digimon with [Greymon] in its name may attack a player.",
                "【メイン】登場コストの合計が名称に「グレイモン」を含む自分のデジモン1体の登場コスト以下になるように相手のデジモンとテイマーを選び、選んだカード全てを消滅させる。その後、名称に「グレイモン」を含む自分のデジモン1体でプレイヤーにアタックできる。",
                "【主要】選擇對方的數碼寶貝和馴獸師，其登場消耗值合計低於我方1隻名稱包含「暴龍獸」的數碼寶貝的登場消耗值，並消滅所選擇的卡片。之後，可以使用我方1隻名稱包含「暴龍獸」的數碼寶貝攻擊玩家。",
                "【主要】选择对方登场费用合计不高于我方1只名称中包含“暴龙兽”的数码宝贝登场费用的数码宝贝和驯兽师，消灭所有被选中的卡牌。此后，可以用我方1只名称中包含“暴龙兽”的数码宝贝攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_hades_force(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete_highest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // §4-22 colour fodder for the Black/Red Option (carries BOTH colours).
    static BR: CardDef = CardDef {
        number: "T-BR",
        name: "BlackRedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Greymon]-name Digimon (the cap source / attacker) — black+red so it also satisfies §4-22.
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    // The card NAMED "X Antibody" (an under-card) for the cost reduction — a NAME match, not the
    // "X-Antibody" trait (Q1834). It deliberately carries NO "X-Antibody" trait, so the test bites:
    // reverting `cost_reduction` to the old trait check makes this fixture stop triggering it.
    static XCARD: CardDef = CardDef {
        number: "T-X",
        name: "X抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static C4: CardDef = CardDef {
        number: "T-C4",
        name: "Cost4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static C6: CardDef = CardDef {
        number: "T-C6",
        name: "Cost6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TAMER3: CardDef = CardDef {
        number: "T-T3",
        name: "Cost3Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool, played_this_turn: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_suspended(suspended)
            .with_played_this_turn(played_this_turn)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // play_cost_mods: −2 when a field Digimon has the card NAMED "X Antibody" among its under-cards.
    #[test]
    fn cost_reduced_with_x_antibody_under_card() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &XCARD]);
        let mut g = game();
        let reduction = |g: &Game| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, &reg, crate::Iid::MAX, 0))
        };
        assert_eq!(reduction(&g), 0);
        // Greymon over an "X Antibody"-NAMED under-card → −2 (name match, not the trait).
        g.players[0]
            .battle
            .push(inst(1, &["T-X", "T-GREY"], false, false));
        assert_eq!(
            reduction(&g),
            2,
            "card named [X Antibody] among digivolution cards → −2"
        );
    }

    // [Main]: cap = Greymon's printed play cost (10); delete a mix of Digimon + Tamer whose summed play
    // costs ≤ 10 (e.g. 6 + 3 = 9), then a player-attack option.
    #[test]
    fn main_deletes_sum_capped_mix_then_attack() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &C6, &TAMER3]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-107".into()];
        // Greymon (cap source + a settled attacker) — also §4-22 black+red colour.
        g.players[0].battle.push(inst(1, &["T-GREY"], false, false));
        g.players[1].battle.push(inst(10, &["T-C6"], false, false)); // cost 6 Digimon
        g.players[1].battle.push(inst(11, &["T-T3"], false, false)); // cost 3 Tamer
        let sec_before = g.players[0].security.len(); // attacking a player with no security checks
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let _ = sec_before;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // sum-cap pick: delete both (6 + 3 = 9 ≤ 10).
                DecisionKind::ChooseDigimonSumCapped {
                    options,
                    dp_cap,
                    axis,
                    ..
                } => {
                    assert_eq!(axis, SumAxis::PrintedPlayCost, "play-cost axis");
                    assert_eq!(dp_cap, 10, "cap = Greymon's printed play cost");
                    assert!(
                        options.contains(&10) && options.contains(&11),
                        "Digimon + Tamer both in the pool"
                    );
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        e.game().players[1].battle.is_empty(),
                        "both deletions must finish before the attack choice"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-6 Digimon deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-3 Tamer deleted"
        );
        // The Greymon attacked the player → it is now suspended.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Greymon attacked (suspended)"
        );
    }

    // [Main]: no [Greymon] → the whole effect is skipped (nothing deleted).
    #[test]
    fn main_no_greymon_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BR, &C6]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-107".into()];
        g.players[0].battle.push(inst(1, &["T-BR"], false, false)); // §4-22, but NOT a [Greymon]
        g.players[1].battle.push(inst(10, &["T-C6"], false, false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no [Greymon] → nothing deleted"
        );
    }

    // [Security]: delete the highest-play-cost opponent Digimon (the cost-6 over the cost-4).
    #[test]
    fn security_deletes_highest_cost() {
        let reg = Registry::new(vec![&CARD, &BR, &C4, &C6]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-BR"], false, false)); // p1 attacker
        g.players[0].security = vec!["BT11-107".into()];
        g.players[1].battle.push(inst(10, &["T-C4"], false, false)); // cost 4
        g.players[1].battle.push(inst(11, &["T-C6"], false, false)); // cost 6 = highest
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&11) && !options.contains(&10),
                        "only the highest-cost is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "highest-cost (6) deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-4 survives"
        );
    }

    // Regression: "the highest play cost" compares CURRENT play costs (N2, Q2647 — a
    // `Modifier::PlayCost` on the instance folds in). The printed-4 under a +5 buff costs 9 NOW,
    // above the printed-6 — it alone is the candidate. (The printed read offered the 6.)
    #[test]
    fn security_delete_candidate_is_the_highest_current_cost() {
        let reg = Registry::new(vec![&CARD, &BR, &C4, &C6]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-BR"], false, false));
        g.players[0].security = vec!["BT11-107".into()];
        let mut c4 = inst(10, &["T-C4"], false, false); // printed 4
        c4.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(5),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(c4);
        g.players[1].battle.push(inst(11, &["T-C6"], false, false)); // printed 6
        let mut e = Engine::new(g, &reg);
        let mut asked = false;
        act_scripted_with(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                    asked = true;
                    assert_eq!(options, &vec![10], "cost 4 + 5 = 9 NOW is the sole highest");
                }
            },
        );
        assert!(asked, "the delete pick was offered");
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the current-highest was deleted"
        );
    }

    // `play_cost_mods`, actually charged: the reduction is a claim about memory, so it is asserted
    // on memory after a real use — not by calling `cost_reduction` and agreeing with it.
    #[test]
    fn use_cost_is_reduced_when_the_condition_holds() {
        static COST_CARRIER: CardDef = CardDef {
            number: "T-CCAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black, Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &XCARD, &COST_CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-107".into()];
        g.players[0]
            .battle
            .push(inst(1, &["T-X", "T-CCAR"], false, false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - (7 - 2), "printed 7 − 2 paid");
    }

    #[test]
    fn no_printed_cost_skips_only_deletion_and_still_allows_player_attack() {
        static NO_COST: CardDef = CardDef {
            number: "T-NOCOST",
            name: "グレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black, Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NO_COST, &C4]);
        let mut g = game();
        g.memory = 3;
        g.players[0]
            .battle
            .push(inst(1, &["T-NOCOST"], false, false));
        g.players[0].hand = vec!["BT11-107".into()];
        g.players[1].security = vec!["T-C4".into(); 2];
        g.players[1].deck = vec!["T-C4".into(); 2];
        g.players[1].battle.push(inst(10, &["T-C4"], false, false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseDigimon { min: 0, .. }
        ));
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![1]);
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().players[1].security.len(), 1);
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(e.committed().memory, -4);
    }
}
