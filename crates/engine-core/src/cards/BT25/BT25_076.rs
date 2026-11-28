//! BT25-076 Ghoulmon（デスモン） — Digimon / Black / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Demon Lord].
//! Digivolve: Black Lv.5: Cost 3.
//! [Effect]
//!   When this card would be played, by deleting 1 of your play cost 11 or lower Digimon with
//!     [Negamon] in its digivolution cards and [Negamon] in its text, reduce the cost by the
//!     deleted Digimon's play cost.
//!   ＜Rush＞ ＜Reboot＞ ＜Blocker＞
//!   [On Play] [When Attacking] [On Deletion] Delete 1 of your opponent's Digimon with the
//!     lowest play cost. If this effect didn't delete, trash your opponent's top security card.
//! [Inherited] (none) / [Security] (none)
//!
//! References: Q6373, Q6374, Q6714.

use crate::card_query::catalog::bt25_076 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_076::ALT_COST_GATE;
use crate::decision::prompt::catalog::bt25_076::ALT_COST_PICK;
use crate::decision::prompt::catalog::bt25_076::DELETE_LOWEST_PICK;

/// The alt-cost candidate scan: your effective-play-cost ≤11 Digimon with a [Negamon]-named
/// digivolution card AND [Negamon] in its (top card's) text.
fn alt_cost_candidates(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().max_play_cost(11))
        .into_iter()
        .filter(|iid| {
            let Some(inst) = ctx.game.instance(iid) else {
                return false;
            };
            // "[Negamon] in its digivolution cards" — a card NAMED Negamon strictly below the top.
            let nega_under = inst
                .under_cards(ctx.registry)
                .any(|(_, d)| query::NAME_EXACT_1.matches(&d));
            // "and [Negamon] in its text" — the current top card (see the header note). §2-3 /
            // Q2080: a rename changes what a card has in its text, so the live top answers.
            let nega_text = top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| crate::card_query::catalog::bt25_076::TEXT_NEGAMON.matches(&d));
            nega_under && nega_text
        })
        .collect()
}

/// `When::WouldBePlayed` self window: delete a qualifying Digimon to reduce the cost by its
/// play cost (§15-7-2 optional by-cost — gate, pick, dynamic reduce).
static WOULD_BE_PLAYED_ALT_COST_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some((player, card)) = ctx.event.single_play() else {
            return false;
        };
        if *player != ctx.controller || card.as_str() != "BT25-076" {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ALT_COST_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| alt_cost_candidates(ctx),
            prompt: &ALT_COST_PICK,
            read: Some(DeletedFactKind::PlayCost),
        }),
        benefit: &EffectStage::Process(|_ctx, input| {
            let Some(paid) = input.paid() else {
                return Ok(Outcome::Nothing);
            };
            let applied = paid.applied();
            let Some(target) = applied.deleted_iids().next() else {
                return Ok(Outcome::Nothing);
            };

            let amount = applied.deleted_play_cost(target);
            if !amount.exists() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::reduce_play_cost_amount(amount))
        }),
    }),
};

/// `[On Play]`/`[When Attacking]`/`[On Deletion]`: delete 1 lowest-play-cost opponent Digimon
/// (mandatory, Q6373); if this effect did not ACTUALLY delete (no opponent Digimon, or the chosen
/// one survived — Q6374) → trash their top security card.
fn delete_lowest_or_trash_security(ctx: &Ctx) -> RunResult {
    let pool = ctx.all_digimons(Filter::opponent_digimon());
    // "with the lowest play cost" — the live effective play cost (the §N2 field read); ties →
    // the controller picks.
    let cost_of = |iid: &Iid| ctx.game.effective_play_cost(ctx.registry, iid);
    // Ruling 56: `filter_map` — a cost-less Digimon is outside the play-cost order (Q843), so it
    // never becomes "the lowest play cost" and never drags the minimum to 0. With only cost-less
    // opponent Digimon there is no lowest, nothing is deleted, and the Q6374 "didn't delete" tail
    // fires.
    let min_cost = CardNumber::lowest(pool.iter().map(|iid| cost_of(&iid.clone())));
    let target = if min_cost.exists() {
        let lowest: Vec<Iid> = pool
            .into_iter()
            .filter(|iid| cost_of(&iid.clone()) == min_cost)
            .collect();
        ctx.pick_from_iids_prompt(lowest, 1, 1, &DELETE_LOWEST_PICK)?
            .first()
            .cloned()
    } else {
        None
    };
    let opp = ctx.controller ^ 1;
    delete_or_else(ctx, target, move |_ctx| {
        Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
            player: opp,
            n: 1,
        }]))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT25-076",
    name: "デスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DEMON_LORD],
    properties: &[Property::Rush, Property::Reboot, Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking] [On Deletion]",
                "【登場時】【アタック時】【消滅時】",
                "【登場時】【攻擊時】【消滅時】",
                "【登场时】【攻击时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] [On Deletion] Delete 1 of your opponent's Digimon with the lowest play cost. If this effect didn't delete, trash your opponent's top security card.",
                "【登場時】【アタック時】【消滅時】最も登場コストの低い相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のセキュリティを上から1枚破棄する。",
                "【登場時】【攻擊時】【消滅時】消滅對方1隻登場消耗值最低的數碼寶貝。若以此效果沒有消滅，從對方安全區最上面廢除1張卡片。",
                "【登场时】【攻击时】【消灭时】消灭对方1只登场费用最低的数码宝贝。若通过此效果没有消灭，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by deleting 1 of your play cost 11 or lower Digimon with [Negamon] in its digivolution cards and [Negamon] in its text, reduce the cost by the deleted Digimon's play cost.",
                "このカードが登場するとき、進化元に「ネガーモン」を持つ、「ネガーモン」の記述がある登場コスト11以下の自分のデジモン1体を消滅させることで、消滅させたデジモンの登場コスト分、支払うコストをマイナスする。",
                "這張卡片登場時，消滅我方1隻進化元中有「負面獸」、有記載「負面獸」登場消耗值11以下的數碼寶貝，耗費的消耗值即減去消滅的數碼寶貝的登場消耗值。",
                "当此卡牌将要登场时，可消灭我方1只进化源中持有“负面兽”的、记述有“负面兽”且登场费用不高于11的数码宝贝，并从需支付的费用中减少消灭的数码宝贝的登场费用。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_BE_PLAYED_ALT_COST_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest_or_trash_security(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest_or_trash_security(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest_or_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The named [Negamon] (sits among digivolution cards).
    static NEGA: CardDef = CardDef {
        number: "T-NEGA",
        name: "ネガーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A top whose NAME contains "Negamon" (⊂ "in its text", Q6714) at play cost 4.
    static NEGATOP: CardDef = CardDef {
        number: "T-NEGT",
        name: "Granネガーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A plain top with NO [Negamon] text — its stack never qualifies.
    static PLAINTOP: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PRICY: CardDef = CardDef {
        number: "T-PRICY",
        name: "Pricymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // Alt-cost: the [Negamon]-under + Negamon-named-top (cost 4) stack is deleted → 12 − 4 = 8
    // paid. The [On Play] then deletes the opponent's LOWEST-cost Digimon (mandatory, Q6373).
    #[test]
    fn alt_cost_deletes_negamon_stack_and_reduces_by_its_cost() {
        let reg = Registry::new(vec![&CARD, &NEGA, &NEGATOP, &CHEAP, &PRICY, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-076".into()];
        g.players[0].battle.push(inst(1, &["T-NEGA", "T-NEGT"]));
        g.players[1].battle.push(inst(10, &["T-CHEAP"]));
        g.players[1].battle.push(inst(11, &["T-PRICY"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if label.as_ref() == Some(&ALT_COST_PICK) {
                        assert_eq!(options, vec![1]);
                        e.answer_choice(Answer::Iids(vec![1]))
                    } else {
                        // Q6373: only the LOWEST play cost Digimon is offered.
                        assert_eq!(options, vec![10]);
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - (12 - 4),
            "cost reduced by the deleted top's play cost"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the [Negamon] stack was deleted as the cost"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-cost opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the pricier one survived"
        );
    }

    // Regression: "reduce the cost by the deleted Digimon's play cost" uses its CURRENT
    // play cost (N2, Q2647 — a `Modifier::PlayCost` on the instance folds in). The cost-4 top
    // under a +3 buff costs 7 NOW ⇒ 12 − 7 = 5 paid. (The printed read reduced by 4.)
    #[test]
    fn alt_cost_reduces_by_the_deleted_stacks_current_play_cost() {
        let reg = Registry::new(vec![&CARD, &NEGA, &NEGATOP]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-076".into()];
        let mut stack = inst(1, &["T-NEGA", "T-NEGT"]); // top printed 4
        stack.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(3),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(stack);
        // No opponent Digimon: the [On Play] falls through to the security trash (none to trash).
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![1]))))],
        );
        assert_eq!(
            e.committed().memory,
            10 - (12 - 7),
            "the deleted top costs 4 + 3 = 7 NOW ⇒ reduced by 7"
        );
    }

    #[test]
    fn reduction_reads_the_cost_after_immediate_deletion_reactions() {
        static CHANGING: CardDef = CardDef {
            number: "T-CHANGING-NEGA",
            effects: &[Effect::new(
                When::WouldBeDeletedSelf,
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
                            crate::OpData::ModifyPlayCost {
                                iid,
                                delta: 3,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            name: "Granネガーモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NEGA, &CHANGING]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-076".into()];
        g.players[0]
            .battle
            .push(inst(1, &["T-NEGA", "T-CHANGING-NEGA"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![1]))))],
        );
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 1));
        assert_eq!(
            e.committed().memory,
            10 - (12 - 7),
            "the selected cost 4 changed to 7 before deletion"
        );
    }

    // No qualifying stack (Negamon under a PLAIN top fails the text clause) → no gate, full 12.
    #[test]
    fn plain_top_disqualifies_the_alt_cost() {
        let reg = Registry::new(vec![&CARD, &NEGA, &PLAINTOP, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-076".into()];
        g.players[0].battle.push(inst(1, &["T-NEGA", "T-PLAIN"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("no qualifying Digimon → no alt-cost gate");
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 12, "full cost paid");
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "nothing was deleted"
        );
    }

    // Fallback: no opponent Digimon at all → the top security card is trashed instead.
    #[test]
    fn no_opponent_digimon_trashes_top_security() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-076".into()];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the top security card was trashed"
        );
        assert!(c.players[1].trash.iter().any(|t| t == "T-FILL"));
    }

    // Q6374: the opponent's lowest-cost Digimon can't be deleted by effects — choosing
    // it is mandatory (Q6373), the deletion is prevented, and "this effect didn't delete" is read
    // from the applied report ⇒ the fallback security trash fires.
    #[test]
    fn fallback_trashes_security_when_the_lowest_cost_target_is_deletion_immune() {
        static IMMUNE_CHEAP: CardDef = CardDef {
            number: "T-IMMCH",
            name: "Immunecheapmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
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
        let reg = Registry::new(vec![&CARD, &IMMUNE_CHEAP, &PRICY, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-076".into()];
        g.players[1].battle.push(inst(10, &["T-IMMCH"])); // cost 3 — the lowest, but immune
        g.players[1].battle.push(inst(11, &["T-PRICY"])); // cost 5 — never offered
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])], // the mandatory lowest-cost pick — the immune one
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                    assert_eq!(options, &vec![10], "only the lowest play cost is offered");
                }
            },
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the pricier one was never a target"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "chosen but not deleted ⇒ the top security card was trashed"
        );
        assert_eq!(c.memory, 10 - 12, "the full play cost was paid");
    }

    // [When Attacking] (effect index 2): attacking also deletes the lowest-cost opponent.
    #[test]
    fn when_attacking_deletes_lowest_cost() {
        let reg = Registry::new(vec![&CARD, &CHEAP, &PRICY]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-076"]));
        g.players[1].battle.push(inst(10, &["T-CHEAP"]));
        g.players[1].battle.push(inst(11, &["T-PRICY"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-cost opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the pricier one survived"
        );
    }

    // [On Deletion]: Ghoulmon dying fires the same box (delete the lowest-cost opponent).
    #[test]
    fn on_deletion_fires_the_box() {
        // A [Main] helper Option that deletes iid 1.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletemon",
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
        let reg = Registry::new(vec![&CARD, &CHEAP, &DEL, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-076"]));
        g.players[0].hand = vec!["T-DEL".into()];
        g.players[1].battle.push(inst(10, &["T-CHEAP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Ghoulmon died"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[On Deletion] deleted the opponent's lowest-cost Digimon"
        );
    }

    #[test]
    fn static_shape() {
        assert!(CARD.properties.contains(&Property::Rush));
        assert!(CARD.properties.contains(&Property::Reboot));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(CARD.digivolve.len(), 1);
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Negamon).matches(&NEGA),
            "name-contains member"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Negamon).matches(&NEGATOP),
            "name-contains member"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Negamon).matches(&CARD),
            "Ghoulmon's own text names [Negamon]"
        );
        assert!(!crate::TextRef::test_family(crate::TextFamily::Negamon).matches(&PLAINTOP));
    }
}
