//! EX4-073 Omnimon Alter-B（オメガモン Alter-B） — Digimon / Black / Lv.7 / DP 15000 / play 15 / Mega / Virus /
//!   [Holy Warrior].
//! Digivolve: Black Lv.6: Cost 5. [Special Digivolution Condition] [Digivolve] 2 from Lv.7
//!   w/[Omnimon] in name.
//! [Effect]
//!   [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, choose any number of
//!     your opponent's Digimon so that their play cost total is up to 6 and delete them.
//!   [When Attacking] By trashing up to 3 level 6 or higher cards in this Digimon's digivolution
//!     cards, among your opponent's Digimon and Tamers, delete 1 with the lowest play cost for each
//!     card trashed. If you trashed 3 cards, trash the top 2 cards of your opponent's security stack.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3519 — you MUST delete at least 1 for the [When Digivolving] sum-cost delete. Q3520 — if the
//!   [When Attacking] is activated you must trash ≥1 digivolution card (but you may choose not to
//!   activate it). Q3521/Q3523 — the [When Attacking] deletion is REPEATED per trashed card (1
//!   lowest-cost at a time), not simultaneous. Q6033 — "if you trashed 3 cards" needs 3 trashed in a
//!   SINGLE activation.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_073::DEDIG_PICK;
use crate::decision::prompt::catalog::ex4_073::DEL_PICK;
use crate::decision::prompt::catalog::ex4_073::SUM_PICK;
use crate::decision::prompt::catalog::ex4_073::TRASH_GATE;
use crate::decision::prompt::catalog::ex4_073::TRASH_PICK;

/// "Then, choose any number of your opponent's Digimon so that their play cost total is up to 6
/// and delete them." : read on the POST-＜De-Digivolve＞ board (§15-8-3-7 — an unspecified
/// reference during processing uses the state at processing time). The peel is what makes this
/// clause matter: it drops the target's top from, say, Lv.6 (cost 12) to Lv.3 (cost 3), which is
/// exactly what brings it inside the ≤ 6 budget. Choosing before the peel offered a candidate set
/// the effect had already invalidated.
fn sum_capped_delete(ctx: &Ctx) -> RunResult {
    let ops = Simultaneous::Delete {
        targets: ctx
            .pick_sum_capped_play_cost_prompt(Filter::opponent_digimon(), 6, &SUM_PICK)?
            .into_iter()
            .collect(),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "＜De-Digivolve 3＞ 1 of your opponent's Digimon" (mandatory when one exists).
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIG_PICK)? else {
        // No ＜De-Digivolve＞ target: an empty step 1 is not a legal `Outcome::then_sequence`, and there is
        // no peel to read after, so the "Then" clause runs on the board as it stands.
        return sum_capped_delete(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve { iid, max: 3 }],
        |ctx, _applied| sum_capped_delete(ctx),
    ))
}

/// The opponent's battle-area Digimon AND Tamers as `(iid, effective_play_cost)`.
fn opp_digimon_and_tamers(ctx: &Ctx) -> Vec<(Iid, CardNumber<i32>)> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter_map(|i| {
                let def = top_card_def(ctx.game, ctx.registry, i.iid())?;
                // Ruling 56: only a card that HAS a play cost enters the comparison (Q843).
                let cost = ctx.game.effective_play_cost(ctx.registry, &i.iid());
                (def.is_digimon() || def.is_tamer()).then_some((i.iid(), cost))
            })
            .collect()
    }
}

fn delete_lowest_per_trashed_card(ctx: &Ctx, remaining: usize, trash_security: bool) -> RunResult {
    if remaining == 0 {
        return Ok(if trash_security {
            Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: 1 - ctx.controller,
                n: 2,
            }])
        } else {
            Outcome::Nothing
        });
    }
    let pool = opp_digimon_and_tamers(ctx);
    let min = CardNumber::lowest(pool.iter().map(|(_, cost)| *cost));
    if !min.exists() {
        return delete_lowest_per_trashed_card(ctx, 0, trash_security);
    };
    let tied: Vec<Iid> = pool
        .iter()
        .filter(|(_, cost)| *cost == min)
        .map(|(iid, _)| iid.clone())
        .collect();
    let target = match tied.as_slice() {
        [only] => Some(only.clone()),
        _ => ctx
            .pick_from_iids_prompt(tied, 1, 1, &DEL_PICK)?
            .into_iter()
            .next(),
    };
    let Some(iid) = target else {
        return delete_lowest_per_trashed_card(ctx, 0, trash_security);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid }],
        move |ctx, _applied| delete_lowest_per_trashed_card(ctx, remaining - 1, trash_security),
    ))
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
        accept: Some(|d| d.printed_level().matches(|l| l >= 6)),
        count: CostCardCount::UpTo(3),
        prompt: &TRASH_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let applied = paid.applied();
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        let k = applied.trashed_dv(me);
        delete_lowest_per_trashed_card(ctx, k, k == 3)
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX4-073",
    name: "オメガモン Alter-B",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special] Lv.7 w/[Omnimon] in name: Cost 2.
        DigivolveReq {
            level: Some(7),
            cost: 2,
            name: Some("オメガモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_WARRIOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, choose any number of your opponent's Digimon so that their play cost total is up to 6 and delete them.",
                "【進化時】相手のデジモン1体を≪退化3≫。その後、登場コスト合計6まで相手のデジモンを選び、選んだデジモン全てを消滅させる。",
                "【進化時】將對方1隻數碼寶貝《退化3》。之後，選擇對方的數碼寶貝全數合計在登場消耗值6以內，消滅全數所選擇的數碼寶貝。",
                "【进化时】将对方的1只数码宝贝《退化3》。此后，选择对方登场费用合计最多为6的数码宝贝，消灭所有被选中的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing up to 3 level 6 or higher cards in this Digimon's digivolution cards, among your opponent's Digimon and Tamers, delete 1 with the lowest play cost for each card trashed. If you trashed 3 cards, trash the top 2 cards of your opponent's security stack.",
                "【アタック時】このデジモンの進化元から、Lv.6以上のカード3枚までを破棄することで、破棄したカード1枚ごとに、相手のデジモンとテイマーの中で最も登場コストの低い1体を消滅させる。3枚破棄したなら、相手のセキュリティを上から2枚破棄する。",
                "【攻擊時】從此數碼寶貝的進化元中，廢除至多3張Lv.6以上的卡片，每廢除1張卡片，消滅對方數碼寶貝和馴獸師中登場消耗值最低的1隻。若廢除3張卡片，從對方安全區最上面廢除2張卡片。",
                "【攻击时】可从此数码宝贝的进化源中丢弃最多3张Lv.6或更高等级的卡牌，每丢弃1张卡牌，消灭对方数码宝贝和驯兽师中登场费用最低的1只。若丢弃3张卡牌，则丢弃对方安防区最上方的2张卡牌。",
            ),
        },
    ],
    effects: &[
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
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OMNIMON: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static OPP_C3: CardDef = CardDef {
        number: "T-C3",
        name: "Costthree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_C6: CardDef = CardDef {
        number: "T-C6",
        name: "Costsix",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP_EVADE: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving] (effect index 0): ＜De-Digivolve 3＞ 1 opponent Digimon, then delete any
    // number of their Digimon whose play costs total ≤ 6.
    #[test]
    fn when_digivolving_dedigivolves_then_deletes_up_to_six_cost() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &OPP_C3, &OPP_C6, &OPP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 40;
        // The [Omnimon]-name Lv.7 line (cost 2) is the only one this source matches.
        g.players[0].battle.push(inst(1, &["T-OMNI"], false));
        g.players[0].hand = vec!["EX4-073".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-C3", "T-C6"], false)); // 1 digivolution card
        g.players[1].battle.push(inst(11, &["T-C3"], false)); // play cost 3
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![10]), // the ＜De-Digivolve 3＞ target
                Answer::Iids(vec![11]), // the ≤6 total play cost delete set
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack()),
            Some(vec!["T-C3".to_string()]),
            "＜De-Digivolve 3＞ stripped the stack down to its bottom card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-3 opponent Digimon was deleted"
        );
        assert_eq!(c.memory, 5 - 2, "the [Omnimon]-name Lv.7 line cost 2");
    }

    // The "play cost total is up to 6" set is chosen on the POST-peel board. The
    // opponent's only Digimon is a cost-6 Lv.5 over a cost-3 Lv.3 — its play cost is 6 before the
    // ＜De-Digivolve＞ and 3 after, so it fits the budget only once the peel has happened. This is
    // the card's signature combo; reverting the clause to the pre-op board leaves it undeletable
    // (the sum-capped picker would be offered a single cost-6 option and the ≤6 budget would still
    // admit it — so the discriminator here is the SECOND target, which only both-at-3 can afford).
    #[test]
    fn the_peel_is_what_fits_the_target_into_the_six_cost_budget() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &OPP_C3, &OPP_C6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-OMNI"], false));
        g.players[0].hand = vec!["EX4-073".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // The ＜De-Digivolve＞ target: cost 6 on top, cost 3 underneath.
        g.players[1].battle.push(inst(10, &["T-C3", "T-C6"], false));
        // A second cost-3 Digimon. Pre-peel the budget is 6 + 3 = 9 > 6, so only ONE of them could
        // be taken; post-peel it is 3 + 3 = 6 and BOTH go.
        g.players[1].battle.push(inst(11, &["T-C3"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![10]),     // the ＜De-Digivolve 3＞ target
                Answer::Iids(vec![10, 11]), // both, at 3 + 3 = 6 — only legal after the peel
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the de-digivolved cost-3 target was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "and the other cost-3 Digimon with it — the pair only fits the budget post-peel"
        );
    }

    // [When Attacking]: trash 2 Lv.7 [Omnimon] digivolution cards → delete the 2 lowest-cost opponent
    // Digimon/Tamers (the cost-2 Tamer then the cost-3 Digimon). Attacks the PLAYER; we assert only
    // the deletions (the attack's own security check is orthogonal, so security count is not checked).
    #[test]
    fn when_attacking_trashes_two_deletes_two_lowest() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &OPP_C3, &OPP_C6, &OPP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        // Omnimon Alter-B over 2 Lv.7 [Omnimon] digivolution cards; ready to attack.
        let mut atk = inst(1, &["T-OMNI", "T-OMNI", "EX4-073"], false);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(inst(10, &["T-TAM"], false)); // cost 2 (lowest)
        g.players[1].battle.push(inst(11, &["T-C3"], false)); // cost 3
        g.players[1].battle.push(inst(12, &["T-C6"], false)); // cost 6 — survives
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // activate the trash cost
                // Trash pick: the two Omnimon under-cards (positions 0,1).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-2 Tamer was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-3 Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the cost-6 survives"
        );
    }

    #[test]
    fn evaded_lowest_target_is_chosen_again_from_the_fresh_tied_pool() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &OPP_EVADE, &OPP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        let mut atk = inst(1, &["T-OMNI", "T-OMNI", "EX4-073"], false);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(inst(10, &["T-EVA"], false));
        g.players[1].battle.push(inst(11, &["T-TAM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut delete_picks = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseDigimon { options, .. }
                    if d.prompt.label.as_ref() == Some(&DEL_PICK) =>
                {
                    if delete_picks == 1 {
                        assert!(
                            options.contains(&10),
                            "the evaded lowest target remains in the next lowest-cost pool"
                        );
                    }
                    delete_picks += 1;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            delete_picks, 2,
            "each trashed card made a fresh delete pick"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the evaded lowest target was selected again and then deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the other tied target was never selected"
        );
    }

    // §15-7-4 excludes the protected third card; both chosen payable cards complete the cost.
    #[test]
    fn a_guarded_card_is_not_offered_and_two_chosen_cards_pay_in_full() {
        static GUARDED7: CardDef = CardDef {
            number: "T-GRD7",
            name: "Guardmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(7),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            persistent: &[Persistent {
                active_at: ActiveAt::Inherited,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                        &const { crate::NameRef::test_exact("Guardmon") },
                    ))]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD, &OMNIMON, &GUARDED7, &OPP_C3, &OPP_C6, &OPP_TAMER, &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        // The guarded Lv.7 card stays outside the two payable choices.
        let mut atk = inst(1, &["T-GRD7", "T-OMNI", "T-OMNI", "EX4-073"], false);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(inst(10, &["T-TAM"], false)); // cost 2 (lowest)
        g.players[1].battle.push(inst(11, &["T-C3"], true)); // cost 3, suspended → the attack target
        g.players[1].battle.push(inst(12, &["T-C6"], false)); // cost 6 — survives
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(11),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, max, .. } => {
                    assert_eq!(options, vec!["T-OMNI".to_owned(), "T-OMNI".to_owned()]);
                    assert_eq!(max, 2);
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-GRD7".to_string(), "EX4-073".to_string()]),
            "the guarded card stayed; both payable chosen cards were trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "1st trashed card deleted the cost-2 Tamer"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "2nd trashed card deleted the cost-3 Digimon"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "only 2 cards were trashed ⇒ only 2 deletions"
        );
        assert_eq!(
            c.players[1].security.len(),
            3,
            "only 2 were chosen and both were trashed ⇒ \"if you trashed 3 cards\" is not met"
        );
    }

    // §15-7-4: a wholly protected source cannot offer an unpayable cost.
    #[test]
    fn a_fully_guarded_trash_is_not_offered() {
        static GUARDED6: CardDef = CardDef {
            number: "T-GRD6",
            name: "Guardmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            persistent: &[Persistent {
                active_at: ActiveAt::Inherited,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                        &const { crate::NameRef::test_exact("Guardmon") },
                    ))]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GUARDED6, &OPP_C3, &OPP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        let mut atk = inst(1, &["T-GRD6", "T-GRD6", "T-GRD6", "EX4-073"], false);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(inst(10, &["T-TAM"], false));
        g.players[1].battle.push(inst(11, &["T-C3"], true));
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(11),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision);
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "no payment was offered or attempted"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "nothing was paid, so nothing is deleted"
        );
    }

    // [When Attacking]: trashing 3 also trashes the opponent's top 2 security cards (Q6033). The
    // attack targets the SOLE opponent Digimon; the effect deletes it (the lowest cost), so the
    // attack fizzles with no security CHECK — the only security change is the effect's own trash of 2.
    #[test]
    fn when_attacking_three_trashes_security() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &OPP_C3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        let mut atk = inst(1, &["T-OMNI", "T-OMNI", "T-OMNI", "EX4-073"], false);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(inst(10, &["T-C3"], true)); // cost 3, suspended → the attack target
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the sole opponent Digimon was deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "trashed 3 → the top 2 security cards were trashed"
        );
    }
}
