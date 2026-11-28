//! EX10-011 MaloMyotismon（ベリアルヴァンデモン） — Digimon / Red·Purple·Blue / Lv.6 / DP 14000 / play cost 14 / Mega /
//!   Virus / [Demon Lord].
//! Digivolve: Red·Purple Lv.5: Cost 6 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Myotismon] in name: Cost 5.
//! [Effect]
//!   {Trash} [Main] By deleting 2 of your level 5 or higher Digimon with [Myotismon] in their texts,
//!     play this card with the play cost reduced by 11.
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] Delete 2 other unsuspended Digimon.
//!   [All Turns] [Once Per Turn] When any of your other Digimon or Tamers are deleted, trash your
//!     opponent's top security card and return 1 of their Digimon with the lowest DP to the bottom of
//!     the deck.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! References: Q5027, Q5028, Q5029, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_011::TRASH_MAIN_GATE;

use crate::decision::prompt::catalog::ex10_011::COST_DELETE;
use crate::decision::prompt::catalog::ex10_011::RETURN_PICK;

/// A card with [Myotismon] in its text (Q5027).
fn myotismon_in_text(d: &impl CardFacts) -> bool {
    crate::card_query::catalog::ex10_011::TEXT_MYOTISMON.matches(d)
}

/// The controller's own Lv≥5 [Myotismon]-text field Digimon (the {Trash}[Main] delete-cost pool).
fn myotismon_cost_targets(ctx: &Ctx) -> Vec<Iid> {
    let p = ctx.controller;
    {
        ctx.game
            .battle(p)
            .filter(|inst| {
                top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                    d.is_digimon() && d.is_level_at_least(5) && myotismon_in_text(&d)
                })
            })
            .map(|inst| inst.iid())
            .collect()
    }
}

/// `{Trash}[Main]` legality gate (Q5028): ≥2 own Lv≥5 [Myotismon]-text Digimon to pay the delete-2 cost.
fn can_trash_main(ctx: &Ctx) -> bool {
    myotismon_cost_targets(ctx).len() >= 2
}

/// `{Trash}[Main]`: delete 2 own Lv≥5 [Myotismon]-text Digimon (cost), then play THIS card from the
/// trash with the play cost reduced by 11.
static TRASH_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.source_trash_index().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_MAIN_GATE),
        payment: CostPlan::One(CostPart::DeleteTogether {
            candidates: myotismon_cost_targets,
            count: 2,
            prompt: &COST_DELETE,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            let Some(index) = ctx.source_trash_index() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Trash,
                index,
                payment: Payment::PrintedCost { discount: 11 }, // "with the play cost reduced by 11" — a discount, not a free play
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

/// `[On Play]`/`[When Digivolving]`/`[When Attacking][Once Per Turn]`: delete up to 2 OTHER unsuspended
/// Digimon on EITHER side (Q5029 mandatory-if-able, self excluded).
fn delete_two_other_unsuspended(ctx: &Ctx) -> RunResult {
    let filter = Filter::any_digimon()
        .suspended(false)
        .exclude(ctx.self_iid.clone());
    let cands = ctx.all_digimons(filter.clone());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "delete 2 … whenever possible" (Q5029): mandatory, so min = the number available (capped at 2).
    let n = cands.len().min(2) as u8;
    let chosen = ctx.pick_digimons_prompt(filter, n, 2, &DELETE_PICK)?;
    if chosen.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: chosen }.into_ops(),
    ))
}

use crate::decision::prompt::catalog::ex10_011::DELETE_PICK;

/// The lowest-effective-DP opponent Digimon iids (all tied at the minimum — the player picks among
/// them, §15-15). Empty if the opponent has no field Digimon.
fn lowest_dp_opponent_digimon(ctx: &Ctx) -> Vec<Iid> {
    let opp_iids = ctx.all_digimons(Filter::opponent_digimon());
    let min_dp = CardNumber::lowest(opp_iids.iter().map(|iid| ctx.dp(iid)));
    if !min_dp.exists() {
        return Vec::new();
    }
    opp_iids
        .into_iter()
        .filter(|iid| ctx.game.dp(ctx.registry, iid) == min_dp)
        .collect()
}

/// `[All Turns][Once Per Turn]` `When::OnAnyDeletion`: when any of YOUR OTHER Digimon/Tamers are
/// deleted, trash the opponent's top security + return 1 lowest-DP opponent Digimon to the deck bottom.
fn on_your_other_deleted(ctx: &Ctx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    let opp = 1 - ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::TrashSecurityTop { player: opp, n: 1 }],
        move |ctx, _| {
            let lowest = lowest_dp_opponent_digimon(ctx);
            let Some(target) = ctx
                .pick_from_iids_prompt(lowest, 1, 1, &RETURN_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
                iid: target,
                top: false,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-011",
    name: "ベリアルヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        // §4-24: the printed Red·Purple Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // SDC: "Lv.5 w/[Myotismon] in name: Cost 5" — name-contains, no colour gate.
        DigivolveReq {
            level: Some(5),
            cost: 5,
            name: Some("ヴァンデモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DEMON_LORD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Delete 2 other unsuspended Digimon.",
                "【登場時】【進化時】【アタック時】[ターンに1回]アクティブ状態の他のデジモン2体を消滅させる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］消滅2隻其他活動狀態的數碼寶貝。",
                "【登场时】【进化时】【攻击时】[每回合1次]消灭另外2只活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Trash} [Main]",
                "{トラッシュ}【メイン】",
                "｛廢卡區｝【主要】",
                "{废弃区}【主要】",
            )),
            text: PromptText::new(
                "{Trash} [Main] By deleting 2 of your level 5 or higher Digimon with [Myotismon] in their texts, play this card with the play cost reduced by 11.",
                "{トラッシュ}【メイン】「ヴァンデモン」の記述があるLv.5以上の自分のデジモン2体を消滅させることで、このカードを支払う登場コスト-11で登場させる。",
                "｛廢卡區｝【主要】消滅我方2隻有記載「吸血魔獸」Lv.5以上的數碼寶貝，這張卡片可以耗費登場消耗值-11登場。",
                "{废弃区}【主要】可消灭我方2只记述有“吸血魔兽”且Lv.5或更高等级的数码宝贝，并以需支付的登场费用-11登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your other Digimon or Tamers are deleted, trash your opponent's top security card and return 1 of their Digimon with the lowest DP to the bottom of the deck.",
                "【お互いのターン】[ターンに1回]他の自分のデジモン/テイマーが消滅したとき、相手のセキュリティを上から1枚破棄し、最もDPの低い相手のデジモン1体をデッキの下に戻す。",
                "【雙方回合】［每回合1次］我方其他的數碼寶貝/馴獸師消滅時，從對方安全區最上面廢除1張卡片、將對方1隻DP值最低的數碼寶貝放回卡組下面。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝/驯兽师被消灭时，丢弃对方安防区最上方的1张卡牌，并将对方1只DP最低的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| delete_two_other_unsuspended(ctx),
        };
        &[
            Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Trash,
                    uses_per_turn: 0,
                    condition: Some(EffectCondition::AtActivation(can_trash_main)),
                    stages: &TRASH_MAIN_STAGES,
                },
            ),
            BOX_0.at(When::OnPlay),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::new(
                When::OnAnyDeletion,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| on_your_other_deleted(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Myotismon]-text Digimon (the {Trash}[Main] delete-cost target).
    static VENOM: CardDef = CardDef {
        number: "T-VENOM",
        name: "ヴェノムヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // An opponent Digimon (a delete / return target).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OPPL",
        name: "OppLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.colors, &[Color::Red, Color::Purple, Color::Blue]);
        // Two single-colour OR lines + the SDC name line.
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| r.colors.len() == 1)
                .count()
                == 2,
            "dual = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ヴァンデモン") && r.cost == 5),
            "SDC name-contains line at cost 5"
        );
        // The [All Turns] reactor (effect index 4) is capped once per turn via `once_per_turn`.
        assert!(
            (CARD.effects[4].uses_per_turn == 1),
            "the [All Turns][OPT] reactor is capped once"
        );
    }

    // {Trash}[Main]: with 2 own Lv≥5 [Myotismon]-text Digimon, the box is legal; acting it deletes
    // both and plays MaloMyotismon from the trash at cost 14 − 11 = 3.
    // §15-7-2 / §15-7-3 (Q5028): only ONE of the two cost deletions goes through (the
    // other Digimon can't be deleted by effects) ⇒ the "by" condition is unmet ⇒ MaloMyotismon is
    // NOT played from the trash.
    #[test]
    fn a_half_paid_cost_withholds_the_discounted_play() {
        let reg = Registry::new(vec![&CARD, &VENOM, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-VENOM"], false));
        let mut shielded = inst(2, &["T-VENOM"], false);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(shielded);
        g.players[0].trash = vec!["EX10-011".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateTrashMain {
            player: 0,
            trash_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the activation gate
                _ => e.answer_choice(Answer::Iids(vec![1, 2])),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the shielded Digimon survived the cost"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-011")),
            "Q5028: a cost performed only in part is not met ⇒ no play"
        );
        assert_eq!(c.memory, 3, "no play ⇒ no cost paid");
    }

    #[test]
    fn trash_main_deletes_two_myotismon_and_plays_self_discount_11() {
        let reg = Registry::new(vec![&CARD, &VENOM, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3; // exactly the discounted cost (14 - 11)
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-VENOM"], false));
        g.players[0].battle.push(inst(2, &["T-VENOM"], false));
        g.players[0].trash = vec!["EX10-011".into()];
        let action = Action::ActivateTrashMain {
            player: 0,
            trash_idx: 0,
        };
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action),
            "legal_actions surfaces the {{Trash}}[Main] (≥2 Myotismon-text Lv≥5)"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(action);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the activation gate
                // then the 2-of-2 cost-delete pick (`pick_from_iids` → ChooseDigimon).
                _ => e.answer_choice(Answer::Iids(vec![1, 2])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "cost-deleted Digimon 1 gone"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "cost-deleted Digimon 2 gone"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-011")),
            "MaloMyotismon entered the battle area"
        );
        assert_eq!(c.memory, 0, "paid 14 − 11 = 3 from 3 memory");
    }

    // REVERT-PROOF for the ≥2 gate: only 1 Lv≥5 [Myotismon]-text Digimon → the box is NOT legal.
    #[test]
    fn trash_main_illegal_with_only_one_myotismon() {
        let reg = Registry::new(vec![&CARD, &VENOM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-VENOM"], false)); // only ONE
        g.players[0].trash = vec!["EX10-011".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateTrashMain {
                    player: 0,
                    trash_idx: 0
                }),
            "the {{Trash}}[Main] is illegal with fewer than 2 Myotismon-text Lv≥5 Digimon"
        );
    }

    // [On Play]: delete up to 2 OTHER unsuspended Digimon (either side); a suspended one and self are
    // not targets.
    #[test]
    fn delete_two_excludes_self_and_suspended() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-011"], false)); // self — excluded
        g.players[0].battle.push(inst(2, &["T-FILL"], false)); // your unsuspended → a target
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // opp unsuspended → a target
        g.players[1].battle.push(inst(11, &["T-OPP"], true)); // opp suspended → NOT a target
        let answers = [Answer::Iids(vec![2, 10])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-011".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match delete_two_other_unsuspended(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    matches!(ops.as_slice(), [crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets })]
                    if targets.len() == 2 && targets.contains(&ctx.game.test_reference(2)) && targets.contains(&ctx.game.test_reference(10)))
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [All Turns] reactor: when YOUR other Digimon is deleted, trash opp top security + return the
    // lowest-DP opponent Digimon to the deck bottom. REVERT-PROOF: an OPPONENT's deletion (owner != you)
    // does not fire.
    #[test]
    fn reactor_on_your_other_deletion() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-011"], false)); // self
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // DP 4000
        g.players[1].battle.push(inst(11, &["T-OPPL"], false)); // DP 2000 → lowest (the return target)
        g.players[1].security = vec!["T-OPP".into(), "T-OPP".into()];
        // Event: YOUR other Digimon (owner 0, iid 2) was deleted.
        let answers = [Answer::Iids(vec![11])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX10-011".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 2,
                    top: "T-FILL".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: crate::CardAtEvent::capture(&g, &reg, 10),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_your_other_deleted(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, .. } => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::TrashSecurityTop { player: 1, n: 1 })),
                    "opp top security trashed"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
        // REVERT-PROOF: an opponent's own deletion (owner = 1) does not trigger this reactor.
        let ctx2 = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX10-011".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 99,
                    top: "T-OPP".into(),
                    owner: 1,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                on_your_other_deleted(&ctx2).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an opponent's deletion does not fire the your-other reactor"
        );
    }

    // box #1 [On Play] (real drive) + box #4 [All Turns][OPT] (real drive, chained): playing
    // MaloMyotismon mandatorily deletes 2 other unsuspended Digimon — a friendly OTHER one and an
    // opponent one; the friendly one's real deletion then fires the [All Turns] reactor (opp security
    // trashed + their lowest-DP Digimon returned to deck bottom).
    #[test]
    fn on_play_deletes_two_and_chains_into_all_turns_reactor() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 14;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-OPP"], false)); // p0's OTHER unsuspended Digimon
        g.players[0].hand = vec!["EX10-011".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // opp target #1
        g.players[1].battle.push(inst(11, &["T-OPPL"], false)); // opp target #2 (also the lowest-DP survivor)
        g.players[1].security = vec!["T-OPP".into(), "T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![1, 10]), Answer::Iids(vec![11])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the friendly OTHER Digimon was deleted (box #1)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent target was deleted (box #1)"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "opp top security trashed by the chained [All Turns] reactor (box #4)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the opponent's lowest-DP survivor was returned to the deck bottom (box #4)"
        );
    }

    // box #2 [When Digivolving]: digivolve into MaloMyotismon — mandatorily delete 2 other
    // unsuspended opponent Digimon.
    #[test]
    fn when_digivolving_deletes_two_opponents() {
        let reg = Registry::new(vec![&CARD, &VENOM, &OPP, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-VENOM"], false)); // the digivolve source
        g.players[0].hand = vec!["EX10-011".into()];
        g.players[0].deck = vec!["T-VENOM".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPPL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10, 11])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent target #1 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "opponent target #2 deleted"
        );
    }

    // box #3 [When Attacking]: attacking mandatorily deletes 2 other unsuspended Digimon.
    #[test]
    fn when_attacking_deletes_two_opponents() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 100;
        let mut malo = inst(1, &["EX10-011"], false);
        malo.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(malo);
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPPL"], false));
        g.players[1].security = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&10) || options.contains(&11) =>
                {
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both opponent Digimon deleted by [When Attacking]"
        );
    }

    // §15-7-4: declining the gate deletes nothing and leaves this card in the trash.
    #[test]
    fn declining_the_trash_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &VENOM, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-VENOM"], false));
        g.players[0].battle.push(inst(2, &["T-VENOM"], false));
        g.players[0].trash = vec!["EX10-011".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateTrashMain {
                player: 0,
                trash_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1)
                && c.players[0].battle.iter().any(|i| i.iid == 2),
            "neither sacrifice was deleted"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX10-011"),
            "this card stayed in the trash"
        );
        assert_eq!(c.memory, 3, "nothing was paid");
    }
}
