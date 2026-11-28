//! BT19-070 Kimeramon（キメラモン） — Digimon / Purple·Red / Lv.5 / DP 8000 / play 8 / Ultimate / Data /
//!   [Composite].
//! Digivolve: Purple·Red Lv.4: Cost 4 (two single-colour OR lines, §4-24). PLUS
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Composite] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] By deleting 1 of your Digimon, delete 1 of your opponent's level 3,
//!     1 of their level 4 and 1 of their level 5 Digimon.
//!   [On Deletion] By deleting 1 of your level 4 or lower purple or red Digimon, you may play 1
//!     [Machinedramon] from your trash without paying the cost.
//! [Special Play Condition] DigiXros -1: 3 Lv.4 [Composite] trait Digimon cards w/different card numbers
//! [Inherited]
//!   ＜Security A. +1＞ (This Digimon checks 1 additional security card.)
//! [Security] (none)
//! Q&A: Q3131 — the [On Play]/[When Digivolving] cost ("delete 1 of your Digimon") may delete THIS
//!   Digimon itself. Q3132 — the [On Deletion] cost is "1 of your level 4 or lower PURPLE Digimon OR 1
//!   of your level 4 or lower RED Digimon" (a colour OR on the sacrificed Digimon).

use crate::card_query::catalog::bt19_070 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_070::DEL_LV3;
use crate::decision::prompt::catalog::bt19_070::DEL_LV4;
use crate::decision::prompt::catalog::bt19_070::DEL_LV5;
use crate::decision::prompt::catalog::bt19_070::MACHINE_GATE;
use crate::decision::prompt::catalog::bt19_070::MACHINE_PICK;
use crate::decision::prompt::catalog::bt19_070::MACHINE_SAC_PICK;
use crate::decision::prompt::catalog::bt19_070::SAC_GATE;
use crate::decision::prompt::catalog::bt19_070::SAC_PICK;

/// effect[0]/[1] [On Play]/[When Digivolving]: by deleting 1 of your Digimon (Q3131 self ok), delete
/// 1 opp Lv.3 + 1 opp Lv.4 + 1 opp Lv.5.
const ON_PLAY_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SAC_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            // §15-7 cost: "delete 1 of your Digimon" (Q3131 — may be this Digimon, so self is in the set).
            let own = ctx.all_digimons(Filter::your_digimon());
            if own.is_empty() {
                return Vec::new(); // can't pay / declined
            }
            own
        },
        prompt: &SAC_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // Then delete 1 opp of EACH of Lv.3 / Lv.4 / Lv.5 (each skipped if no target of that
        // exact level), judged on the post-cost board.
        let mut ops: Vec<Op> = Vec::new();
        let mut batch_targets = Vec::new();
        for (lv, prompt) in [(3u8, &DEL_LV3), (4, &DEL_LV4), (5, &DEL_LV5)] {
            if let Some(iid) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().min_level(lv).max_level(lv),
                false,
                prompt,
            )? {
                batch_targets.push(iid);
            }
        }
        ops.extend(
            Simultaneous::Delete {
                targets: batch_targets,
            }
            .into_ops(),
        );
        Ok(Outcome::Sequence(ops))
    }),
});

/// effect[2] [On Deletion]: by deleting 1 of your Lv≤4 purple-or-red Digimon (Q3132, effective
/// colours), you may play 1 [Machinedramon] from your trash for free.
const ON_DELETION_PLAY_MACHINEDRAMON_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MACHINE_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            // §15-7 cost candidates: your Lv≤4 Digimon whose EFFECTIVE colours include Purple OR Red (Q3132).
            let sac: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon().max_level(4))
                .into_iter()
                .filter(|iid| {
                    let cols = ctx.game.effective_colors(ctx.registry, iid);
                    cols.contains(&Color::Purple) || cols.contains(&Color::Red)
                })
                .collect();
            // §15-7-5 (ruling 99): the cost alone decides whether to offer — a trash with no
            // [Machinedramon] just leaves the play half with nothing to do.
            if sac.is_empty() {
                return Vec::new(); // can't pay / declined
            }
            sac
        },
        prompt: &MACHINE_SAC_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        let machines = machinedramon_trash_slots(ctx, p);
        if machines.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = machines.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                p,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 0, 1, &MACHINE_PICK),
            )?
            .first()
            .and_then(|&pos| machines.get(pos))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    }),
});

/// "1 [Machinedramon]" — the free-play candidate qualifier.
fn machinedramon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_MACHINEDRAMON.matches(&d)
}

/// `(trash index, card)` for every [Machinedramon] Digimon card in `p`'s trash.
fn machinedramon_trash_slots(ctx: &Ctx, p: Pid) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(machinedramon_card))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

pub static CARD: CardDef = CardDef {
    number: "BT19-070",
    name: "キメラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Composite] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["合成型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE],
    // DigiXros -1: 3 Lv.4 [Composite] Digimon w/different card numbers.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            traits: &["合成型"],
            level: Some(4),
            max: 3,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 1,
        distinct_numbers: true,
        distinct_names: false,
    }],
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
                "[On Play] [When Digivolving] By deleting 1 of your Digimon, delete 1 of your opponent's level 3, 1 of their level 4 and 1 of their level 5 Digimon.",
                "【登場時】【進化時】自分のデジモン1体を消滅させることで、Lv.3とLv.4とLv.5の相手のデジモン1体ずつを消滅させる。",
                "【登場時】【進化時】消滅我方1隻數碼寶貝，並消滅對方Lv.3和Lv.4和Lv.5的數碼寶貝各1隻。",
                "【登场时】【进化时】可消灭我方的1只数码宝贝，并消灭对方1只Lv.3的数码宝贝、1只Lv.4的数码宝贝和1只Lv.5的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] By deleting 1 of your level 4 or lower purple or red Digimon, you may play 1 [Machinedramon] from your trash without paying the cost.",
                "【消滅時】紫/赤のLv.4以下の自分のデジモン1体を消滅させることで、自分のトラッシュから、「ムゲンドラモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】消滅我方1隻紫色/紅色Lv.4以下的數碼寶貝，從我方廢卡區中，1張「機械邪龍獸」不需耗費消耗值即可登場。",
                "【消灭时】可消灭我方1只等级不高于Lv.4的紫色/红色数码宝贝，并可以从我方的废弃区中，不支付费用登场1张“无限龙兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_DELETION_PLAY_MACHINEDRAMON_STAGES,
            },
        ),
    ],
    // inherited ＜Security A. +1＞ (live only as a digivolution card under a Digimon).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "O3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "O4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "O5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "O6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A friendly Lv.3 purple Digimon (the [On Play] sac + the [On Deletion] sac candidate).
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MACHINE: CardDef = CardDef {
        number: "T-MACH",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A p1 [Main] effect that deletes iid 1 (drives the [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: sac own (Q3131 — pick a non-self here), then delete an opp Lv.3, Lv.4 and Lv.5
    // (a Lv.6 is untouched).
    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting 1 of your Digimon" cost was not
    // executed ⇒ NONE of the three level-keyed deletions happens.
    #[test]
    fn an_evaded_sacrifice_withholds_all_three_deletions() {
        let reg = Registry::new(vec![&CARD, &EVADER, &OPP3, &OPP4, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT19-070".into()];
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(11, &["T-O4"]));
        g.players[1].battle.push(inst(12, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    panic!("no victim may be asked when the cost went unpaid: {options:?}")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(guard < 40, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        for iid in [10, 11, 12] {
            assert!(
                c.players[1].battle.iter().any(|i| i.iid == iid),
                "§15-7-2: the cost was not executed ⇒ opponent {iid} survives"
            );
        }
    }

    #[test]
    fn on_play_sac_then_delete_three_levels() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP3, &OPP4, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8; // hard-play Kimeramon (cost 8)
        g.next_iid = 40;
        g.players[0].hand = vec!["BT19-070".into()];
        g.players[0].battle.push(inst(2, &["T-MINE"])); // the sac
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(11, &["T-O4"]));
        g.players[1].battle.push(inst(12, &["T-O5"]));
        g.players[1].battle.push(inst(13, &["T-O6"])); // Lv.6 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The sac set contains the own iid 2; the opp-delete sets never do — branch on it so
                // the sacrifice is deterministically iid 2 (not the played Kimeramon).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = *options.first().expect("an option");
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the own sac was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.3 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Lv.4 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "opp Lv.5 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 13),
            "opp Lv.6 survived"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Source4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: same sac-then-delete-3-levels body, driven by a real digivolve.
    #[test]
    fn when_digivolving_sac_then_delete_three_levels() {
        let reg = Registry::new(vec![&CARD, &SRC4, &MINE, &OPP3, &OPP4, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S4"])); // Lv.4 purple digivolve source
        g.players[0].hand = vec!["BT19-070".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 draw
        g.players[0].battle.push(inst(2, &["T-MINE"])); // the sac
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(11, &["T-O4"]));
        g.players[1].battle.push(inst(12, &["T-O5"]));
        g.players[1].battle.push(inst(13, &["T-O6"])); // Lv.6 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = *options.first().expect("an option");
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the own sac was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.3 deleted via [When Digivolving]"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Lv.4 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "opp Lv.5 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 13),
            "opp Lv.6 survived"
        );
    }

    // Q3131: the [On Play] sac may be this Digimon ITSELF — self is in the candidate set.
    #[test]
    fn on_play_sac_may_be_self() {
        let reg = Registry::new(vec![&CARD, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT19-070".into()];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_self_in_sac = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The first ChooseDigimon is the sac set — Kimeramon (the only own Digimon) must be offered.
                    if !saw_self_in_sac {
                        saw_self_in_sac = true;
                        let self_iid = *options.first().expect("self in sac set");
                        e.answer_choice(Answer::Iids(vec![self_iid])) // sac SELF (Q3131)
                    } else {
                        e.answer_choice(Answer::Iids(vec![10])) // delete the opp Lv.3
                    }
                }
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_self_in_sac,
            "the [On Play] offered a sac pick that included self"
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-070")),
            "Kimeramon sacrificed itself"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.3 deleted"
        );
    }

    // [On Deletion]: by deleting an own Lv≤4 purple Digimon, play a [Machinedramon] from trash free.
    #[test]
    fn on_deletion_sac_purple_plays_machinedramon() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &MINE, &MACHINE, &DELETER]);
            let mut g = Game::new();
            g.turn = 1; // opponent's turn
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = -5;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT19-070"])); // Kimeramon (the deletion target)
            g.players[0].battle.push(inst(2, &["T-MINE"])); // the Lv.3 purple sac
            g.players[0].trash = vec!["T-MACH".into()]; // a [Machinedramon] to play
            g.players[1].battle.push(inst(20, &["T-DEL"])); // the deleter (on field, [Main] deletes iid 1)
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 20 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // sac the Lv.3 purple
                    DecisionKind::ChooseCards { min, .. } => {
                        assert_eq!(min, 0, "the paid benefit remains optional");
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    } // play Machinedramon
                    // Default picker: default queue order (ask each gate).
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            let c = e.committed();
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 2),
                "the own Lv.3 purple was sacrificed"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-MACH")),
                accept,
                "[Machinedramon] played from the trash for free"
            );
            assert_eq!(
                !c.players[0].trash.iter().any(|x| x == "T-MACH"),
                accept,
                "[Machinedramon] left the trash"
            );
        }
    }

    // Q3663: with an EMPTY trash, a [Machinedramon] buried under the sacrifice is still reachable —
    // the deletion puts it in the trash the play reads, so the gate must be offered.
    #[test]
    fn machinedramon_buried_under_the_sacrifice_is_a_candidate() {
        let reg = Registry::new(vec![&CARD, &MINE, &MACHINE, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-070"])); // Kimeramon (the deletion target)
        g.players[0].battle.push(inst(2, &["T-MACH", "T-MINE"])); // Lv.3 purple top over a [Machinedramon]
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MACH")),
            "the buried [Machinedramon] was played from the trash for free"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MINE"),
            "the sacrificed top stayed in the trash"
        );
    }

    // §4-7-8 / §4-7-9: the sacrifice's FACE-DOWN digivolution card is dumped to the trash too, and
    // nothing may read it beforehand — after paying it is an ordinary play candidate.
    #[test]
    fn a_facedown_digivolution_card_may_be_the_machinedramon() {
        let reg = Registry::new(vec![&CARD, &MINE, &MACHINE, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-070"])); // Kimeramon (the deletion target)
        let mut sac = inst(2, &["T-MINE"]); // the Lv.3 purple sacrifice
        sac.set_facedown_digivolution(vec!["T-MACH".into()]); // hidden — and it IS the target
        g.players[0].battle.push(sac);
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MACH")),
            "the face-down card dumped by the deletion was played from the trash for free"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MINE"),
            "the sacrificed top stayed in the trash"
        );
    }

    // §15-7-5 (ruling 99): the sacrifice is offered even when no [Machinedramon] is anywhere in
    // reach — the cost is payable, so the choice is the player's; the play half then finds nothing.
    #[test]
    fn the_sacrifice_gate_is_offered_with_no_machinedramon_in_reach() {
        let reg = Registry::new(vec![&CARD, &MINE, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-070"])); // Kimeramon (the deletion target)
        g.players[0].battle.push(inst(2, &["T-MINE"])); // the Lv.3 purple sac — nothing under it
        // p0's trash is empty and no [Machinedramon] is buried or face-down anywhere.
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&MACHINE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&MACHINE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the sacrifice gate was still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost was really paid — the Lv.3 purple was deleted"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MINE"),
            "the sacrifice landed in the trash"
        );
        assert!(
            c.players[0].battle.is_empty(),
            "nothing was played — no [Machinedramon] to find"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost WAS executed — §15-7-2's 'not executed' line must not fire"
        );
    }

    // Inherited ＜Security A. +1＞ granted only as a digivolution card under a top.
    #[test]
    fn inherited_security_attack() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-070", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["BT19-070"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "inherited ＜Security A. +1＞ on the carrier"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "not on the printed top card"
        );
    }
}
