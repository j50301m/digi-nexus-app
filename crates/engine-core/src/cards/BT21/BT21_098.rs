//! BT21-098 Ragnarok Cannon（ラグナロク・キャノン） — Option / Black / play cost 6 / [LIBERATOR].
//! [Effect]
//!   [Main] Delete 1 of your opponent's Digimon with the lowest play cost. Then, place this card in
//!     the battle area.
//!   [Your Turn] When one of your [Galacticmon] attacks, ＜Delay＞.
//!     ・Delete 1 of your opponent's Digimon with the lowest play cost. If this effect didn't delete,
//!       trash the top cards of your opponent's security stack so that it has 1 card left.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 card with [Vemmon] in its text and a play cost of 6 or less
//!   from your hand or trash without paying the cost. Then, add this card to the hand.
//!
//! References: Q2647, Q4622, Q4623, Q4624, §16-17, §4.

use crate::card_query::catalog::bt21_098 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_098::DELAY_GATE;
use crate::decision::prompt::catalog::bt21_098::DELETE_PICK;
use crate::decision::prompt::catalog::bt21_098::SEC_GATE;

/// "a card with [Vemmon] in its text and a play cost of 6 or less" — the [Security] target.
fn vemmon_le6(d: LiveCard<'_>) -> bool {
    // Q843: a card with no play cost is not "a play cost of 6 or less".
    crate::card_query::catalog::bt21_098::TEXT_VEMMON.matches(&d) && d.is_play_cost_at_most(6)
}

/// "Delete 1 of your opponent's Digimon with the lowest play cost" — a forced pick among the tied
/// minimum `effective_play_cost`. `Ok(None)` when the opponent has NO field Digimon (Q4623: the "didn't
/// delete" branch outright).
fn pick_lowest_cost_target(ctx: &Ctx) -> Result<Option<Iid>, NeedDecision> {
    let opp = 1 - ctx.controller;
    let field: Vec<(Iid, CardNumber<i32>)> = ctx
        .game
        .battle(opp)
        .filter_map(|i| {
            let def = top_card_def(ctx.game, ctx.registry, i.iid())?;
            // Ruling 56: only a Digimon that HAS a play cost enters the comparison — a
            // cost-less one can't be "the lowest play cost" (Q843 / Q6025's mirror).
            let cost = ctx.game.effective_play_cost(ctx.registry, &i.iid());
            def.is_digimon().then_some((i.iid(), cost))
        })
        .collect();
    let min_cost = CardNumber::lowest(field.iter().map(|(_, c)| *c));
    if !min_cost.exists() {
        return Ok(None); // no opponent Digimon → "didn't delete"
    };
    let lowest: Vec<Iid> = field
        .into_iter()
        .filter(|(_, c)| *c == min_cost)
        .map(|(iid, _)| iid)
        .collect();
    Ok(ctx
        .pick_from_iids_prompt(lowest, 1, 1, &DELETE_PICK)?
        .into_iter()
        .next())
}

/// "trash the top cards of your opponent's security stack so that it has 1 card left" — read off
/// the board `ctx` sees (the post-op board inside the continuation). Empty when it already has ≤1.
fn trim_opponent_security_to_one(ctx: &Ctx) -> Vec<Op> {
    let opp = 1 - ctx.controller;
    let sec_len = ctx.game.security_len(opp);
    let n = sec_len.saturating_sub(1);
    if n == 0 {
        return Vec::new();
    }
    vec![Op::TrashSecurityTop {
        player: opp,
        n: n as u8,
    }]
}

/// effect[0] `[Main]`: delete the lowest-cost opponent Digimon (if any), then place this Option.
fn main_delete_place(ctx: &Ctx) -> RunResult {
    let Some(iid) = pick_lowest_cost_target(ctx)? else {
        return Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]));
    };
    Ok(Outcome::then_sequence(vec![Op::Delete { iid }], |_, _| {
        Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
    }))
}

/// effect[1] `[Your Turn]` ＜Delay＞: when a [Galacticmon] attacks, by trashing this Option, delete the
/// lowest-cost opponent Digimon; if this effect didn't delete (Q4624: a chosen-but-prevented target
/// included), trash the opponent's security top down to 1 card.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return false;
    };
    ctx.matches_name(attacker, &query::NAME_EXACT_GALACTICMON)
}

const DELAY_GALACTICMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(t) = pick_lowest_cost_target(ctx)? else {
                // No opponent Digimon ⇒ "this effect didn't delete" outright.
                return Ok(ops_or_nothing(trim_opponent_security_to_one(ctx)));
            };
            // "If this effect didn't delete" is judged by the ACTUAL deletion, read from the step's
            // report on the post-op board (Q4624: a prevented pick reads as "didn't delete").
            Ok(Outcome::then_sequence(
                vec![Op::Delete { iid: t.clone() }],
                move |ctx, applied| {
                    Ok(if applied.deleted(t) {
                        Outcome::Nothing
                    } else {
                        ops_or_nothing(trim_opponent_security_to_one(ctx))
                    })
                },
            ))
        }),
    }),
};

/// effect[2] `[Security]`: optionally play 1 [Vemmon]-text card ≤6 from hand or trash for free, then
/// ADD THIS CARD TO THE HAND.
fn security(ctx: &ActivationCtx) -> RunResult {
    let ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        vemmon_le6,
        &SEC_GATE,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    if ops.is_empty() {
        return Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]));
    }
    Ok(Outcome::then_sequence(ops, |_, _| {
        Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-098",
    name: "ラグナロク・キャノン",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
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
                "[Main] Delete 1 of your opponent’s Digimon with the lowest play cost. Then, place this card in the battle area.",
                "【メイン】最も登場コストの低い相手のデジモン1体を消滅させる。その後、このカードをバトルエリアに置く。",
                "【主要】消滅對方1隻登場消耗值最低的數碼寶貝。之後，將這張卡片放置在戰鬥區。",
                "【主要】消灭对方1只登场费用最低的数码宝贝。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 card with [Vemmon] in its text and a play cost of 6 or less from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、「ベムモン」の記述がある登場コスト6以下のカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張有記載「異眼獸」登場消耗值6以下的卡片不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张记述有“贝姆兽”且登场费用不高于6的卡牌。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your [Galacticmon] attacks, ＜Delay＞.・Delete 1 of your opponent’s Digimon with the lowest play cost. If this effect didn't delete, trash the top cards of your opponent's security stack so that it has 1 card left.",
                "【自分のターン】自分の「ラグナモン」がアタックしたとき、≪ディレイ≫。・最も登場コストの低い相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のセキュリティが1枚になるように上から破棄する。",
                "【我方回合】我方「末日浩劫獸」攻擊時，《延遲》。・消滅對方1隻登場消耗值最低的數碼寶貝。若以此效果沒有廢除，從對方安全區最上面廢除卡片至只有1張。",
                "【我方的回合】当我方的“诸神黄昏兽”进行攻击时，《延迟》。\n·消灭对方1只登场费用最低的数码宝贝。若通过此效果没有消灭，则丢弃对方安防区最上方的卡牌直到其变成1张。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_place(ctx),
        }),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &DELAY_GALACTICMON_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GALACTIC: CardDef = CardDef {
        number: "T-GAL",
        name: "ラグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FOE_C3: CardDef = CardDef {
        number: "T-F3",
        name: "Foethreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_C5: CardDef = CardDef {
        number: "T-F5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BLACK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: delete the lowest-cost opponent Digimon (cost 3), then place the Option in battle.
    #[test]
    fn main_deletes_lowest_cost_then_places() {
        let reg = Registry::new(vec![&CARD, &FOE_C3, &FOE_C5, &BLACK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-BLK")); // black §4-22 field card
        g.players[0].hand = vec!["BT21-098".into()];
        g.players[1].battle.push(inst(10, "T-F3")); // cost-3 (the minimum)
        g.players[1].battle.push(inst(11, "T-F5")); // cost-5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the cost-3 is the minimum"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-3 Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 survives"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-098")),
            "the Option was placed in the battle area"
        );
    }

    // [Your Turn] ＜Delay＞: a [Galacticmon] attacks with the opponent having NO Digimon → trash their
    // security down to 1 card (the "didn't delete" branch, Q4623).
    #[test]
    fn delay_trashes_security_when_no_opp_digimon() {
        let reg = Registry::new(vec![&CARD, &GALACTIC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, "BT21-098").with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, "T-GAL")); // the attacking Galacticmon
        g.players[1].security = vec!["T-F3".into(), "T-F3".into(), "T-F3".into()]; // 3 → trim to 1
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered on the Galacticmon attack"
        );
        let c = e.committed();
        // ＜Delay＞ trimmed the opponent's 3-card security down to 1 (the "didn't delete" branch), THEN
        // the Galacticmon's own player-attack (fired the same declaration) checked that last card, so
        // security ends at 0. A trim-to-0 off-by-one would instead have found an empty security stack
        // at the check and won the game (§11-5-1-2) — the winner assertion guards against that.
        assert_eq!(
            c.players[1].security.len(),
            0,
            "trimmed to 1, then the attack checked the last card"
        );
        assert!(
            c.winner().is_none(),
            "the trim left 1 card for the attack to check (not 0)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
    }

    // [Your Turn] ＜Delay＞: a [Galacticmon] attacks with an opponent Digimon present → the delete
    // branch fires (security untouched).
    #[test]
    fn delay_deletes_when_opp_has_digimon() {
        let reg = Registry::new(vec![&CARD, &GALACTIC, &FOE_C3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, "BT21-098").with_effect_placement());
        g.players[0].battle.push(inst(2, "T-GAL"));
        g.players[1].battle.push(inst(10, "T-F3"));
        g.players[1].security = vec!["T-F3".into(), "T-F3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon deleted"
        );
        // The ＜Delay＞ delete branch does NOT trim security (Q4623: a deletion happened). The
        // Galacticmon's own player-attack then checked exactly 1 security card (2 → 1); a buggy trim
        // in the delete branch would have left 0.
        assert_eq!(
            c.players[1].security.len(),
            1,
            "delete branch left security untrimmed; the attack checked 1"
        );
    }

    // (Q4624): the opponent's only (lowest-cost) Digimon can't be deleted by effects — the
    // pick is still mandatory (Q4623), the deletion is prevented, and "this effect didn't delete"
    // is read from the applied report ⇒ the security stack is trimmed down to 1 card.
    #[test]
    fn delay_trims_security_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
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
        let reg = Registry::new(vec![&CARD, &GALACTIC, &IMMUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, "BT21-098").with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, "T-GAL")); // the attacking Galacticmon
        g.players[1].battle.push(inst(10, "T-IMM")); // the only opponent Digimon — immune
        g.players[1].security = vec!["T-F3".into(), "T-F3".into(), "T-F3".into()]; // 3 → trim to 1
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_delete_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune Digimon is still offered");
                    saw_delete_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_delete_pick, "the delete pick is mandatory (Q4623)");
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
        // Trimmed 3 → 1 (Q4624: chosen but not deleted ⇒ "didn't delete"), then the Galacticmon's
        // own player-attack checked that last card ⇒ 0, with no win (a trim to 0 would have won).
        assert_eq!(
            c.players[1].security.len(),
            0,
            "trimmed to 1, then the attack checked the last card"
        );
        assert!(
            c.winner().is_none(),
            "the trim left exactly 1 card for the attack to check"
        );
    }

    // [Security]: play a [Vemmon]-text card ≤6 from hand for free, then ADD THIS CARD to the hand.
    #[test]
    fn security_plays_vemmon_text_le6_then_returns_self() {
        // A cost-4 Digimon named [Vemmon] (has [Vemmon] in text).
        static VEMMON: CardDef = CardDef {
            number: "T-VEM",
            name: "ベムモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VEMMON, &FOE_C3]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-F3"));
        g.players[0].security = vec!["BT21-098".into()];
        g.players[0].hand = vec!["T-VEM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VEM")),
            "the [Vemmon]-text card played for free"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT21-098"),
            "this card added to the hand"
        );
    }
}
