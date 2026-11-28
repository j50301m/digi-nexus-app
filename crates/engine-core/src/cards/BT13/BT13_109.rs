//! BT13-109 Gift of Darkness（ギフトオブダークネス） — Option / Purple / play 6
//! [Effect]
//!   [Main] Delete 1 of your opponent's level 6 or higher Digimon. Then, 1 of your Digimon may
//!     digivolve into [Belphemon: Sleep Mode] from your trash without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] By trashing 1 Digimon card in your hand, delete 1 of your opponent's Digimon
//!     whose level is less than or equal to the trashed card.
//!
//! References: Q2363, §1-3-6, §15-11-1.

use crate::card_query::catalog::bt13_109 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_109::DELETE_PICK;
use crate::decision::prompt::catalog::bt13_109::DIGIVOLVE_SOURCE;
use crate::decision::prompt::catalog::bt13_109::DIGIVOLVE_TARGET;
use crate::decision::prompt::catalog::bt13_109::SEC_DELETE_PICK;
use crate::decision::prompt::catalog::bt13_109::SEC_GATE;
use crate::decision::prompt::catalog::bt13_109::SEC_TRASH_PICK;

/// The trash slots `source` may digivolve into — the engine's own enumeration, narrowed to the
/// [Belphemon: Sleep Mode] name this effect prints. §1-3-6: the name is printed on more than one
/// card, so every copy that accepts the source is a candidate.
fn belphemon_sleep_for(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt13_109::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            d.printed_card_type() == CardType::Digimon
                && query::NAME_EXACT_BELPHEMON_SLEEP_MODE.matches(&d)
        },
    )
}

fn main_delete_then_digivolve(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Delete 1 of your opponent's level 6 or higher Digimon."
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().min_level(6), false, &DELETE_PICK)?
    {
        ops.push(Op::Delete { iid: target });
    }
    if ops.is_empty() {
        digivolve_sleep(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| digivolve_sleep(ctx)))
    }
}

fn digivolve_sleep(ctx: &Ctx) -> RunResult {
    // "Then, 1 of your Digimon may digivolve into [Belphemon: Sleep Mode] from your trash for free."
    // Q2363: only a Digimon that MEETS the requirements may — so only those are offered.
    let p = ctx.controller;
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|s| !belphemon_sleep_for(ctx, s.clone()).is_empty())
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(source) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &DIGIVOLVE_SOURCE)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    // §1-3-6: with more than one card of that name in the trash, WHICH one is the controller's.
    let cands = belphemon_sleep_for(ctx, source.clone());
    let opts: Vec<CardId> = cands
        .iter()
        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
        .collect();
    let Some(&j) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_TARGET)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&trash_index) = cands.get(j) else {
        return Ok(Outcome::Nothing);
    };
    // Q1740/Q2363: free, but the printed requirements still have to hold.
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
        controller: ctx.controller,
        target: source,
        trash_index,
        payment: Payment::WithoutPaying,
        requirements: crate::effect_evolution::catalog::bt13_109::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

// [Security]: by trashing 1 Digimon card in your hand, delete 1 opp Digimon whose level ≤ trashed.
static SECURITY_TRASH_THEN_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SEC_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| d.printed_card_type() == CardType::Digimon,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &SEC_TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let cap_level = input
            .paid()
            .and_then(|paid| paid.trashed_hand_cards(ctx.registry).next())
            .map_or(CardNumber::ABSENT, |d| d.printed_level());
        {
            // §15-7-2: once paid, delete an opp Digimon whose level ≤ the trashed card's level.
            // Ruling 57 invariant A (§2-9-2 / Q2807 / Q3796): a LEVEL-LESS reference card supplies
            // no bound at all — the numeric comparison cannot be established, so NOTHING qualifies.
            // Not level 0 (which would only ever match nothing anyway) and not "unbounded".
            let targets = ctx.all_digimons(Filter::opponent_digimon().max_level(cap_level));
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(t) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &SEC_DELETE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT13-109",
    name: "ギフトオブダークネス",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(6),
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
                "[Main] Delete 1 of your opponent's level 6 or higher Digimon. Then, 1 of your Digimon may digivolve into [Belphemon: Sleep Mode] from your trash without paying the cost.",
                "【メイン】Lv.6以上の相手のデジモン1体を消滅させる。その後、自分のデジモン1体を自分のトラッシュの「ベルフェモン：スリープモード」にコストを支払わずに進化できる。",
                "【主要】消滅對方1隻Lv.6以上的數碼寶貝。之後，我方1隻數碼寶貝不需耗費消耗值即可進化成我方廢卡區中的「貝爾菲獸：睡眠型態」。",
                "【主要】消灭对方1只Lv.6或更高等级的数码宝贝。此后，可以不支付费用将我方1只数码宝贝进化成我方废弃区中的1张“贝尔菲兽：沉睡形态”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] By trashing 1 Digimon card in your hand, delete 1 of your opponent's Digimon whose level is less than or equal to the trashed card.",
                "【セキュリティ】自分の手札から、デジモンカード1枚を破棄することで、破棄したカードのLv.以下の相手のデジモン1体を消滅させる。",
                "【安全區】從我方手牌中，廢除1張數碼寶貝卡，並消滅對方1隻Lv.低於等於已廢除卡片的數碼寶貝。",
                "【安防】可从我方的手牌中丢弃1张数码宝贝卡牌，并消灭对方1只等级不高于被丢弃卡牌Lv.的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_then_digivolve(ctx),
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &SECURITY_TRASH_THEN_DELETE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static LV6_FOE: CardDef = CardDef {
        number: "T-L6",
        name: "Lv6foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static LV4_FOE: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BELPH_SLEEP: CardDef = CardDef {
        number: "T-BSLEEP",
        name: "ベルフェモン：スリープモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: delete an opp Lv.6, then digivolve a Lv.6 Purple (line accepts) into Belphemon:Sleep free.
    #[test]
    fn main_deletes_then_digivolves_belphemon_sleep_free() {
        let reg = Registry::new(vec![&CARD, &SRC, &LV6_FOE, &BELPH_SLEEP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // a Lv.6 Purple source (line accepts)
        g.players[0].hand = vec!["BT13-109".into()];
        g.players[0].trash = vec!["T-BSLEEP".into()];
        g.players[0].deck = vec!["T-SRC".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-L6"]));
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&10) { 10 } else { 1 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Lv.6 deleted"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-BSLEEP"),
            "digivolved into Belphemon: Sleep Mode"
        );
        // The digivolve itself was free (cost 0) — the ONLY memory change is the option's §9-1-9 use
        // cost of 6 paid by `UseOption`. Were the digivolve not free it would cost the printed line (4)
        // more; `mem_before - 6` proves the digivolve added nothing.
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 6,
            "the digivolve was free (only the 6 use cost)"
        );
    }

    /// §1-3-6 / §15-11-1: [Belphemon: Sleep Mode] is printed on more than one card (BT13-088 and
    /// EX10-021, with different effects). With both in the trash the controller picks which one —
    /// the engine must not take whichever happens to lie nearer the bottom.
    #[test]
    fn the_player_chooses_which_belphemon_sleep_mode_to_become() {
        // A second card with the SAME name and a different number.
        static BELPH_SLEEP_B: CardDef = CardDef {
            number: "T-BSLEEP2",
            name: "ベルフェモン：スリープモード",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(12),
            digivolve: &[DigivolveReq {
                colors: &[Color::Purple],
                level: Some(6),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &LV6_FOE, &BELPH_SLEEP, &BELPH_SLEEP_B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT13-109".into()];
        g.players[0].trash = vec!["T-BSLEEP".into(), "T-BSLEEP2".into()];
        g.players[0].deck = vec!["T-SRC".into(); 2];
        g.players[1].battle.push(inst(10, &["T-L6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut offered: Vec<CardId> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&10) { 10 } else { 1 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered = options.clone();
                    let i = options
                        .iter()
                        .position(|c| c == "T-BSLEEP2")
                        .unwrap_or_default();
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            offered,
            vec!["T-BSLEEP".to_string(), "T-BSLEEP2".to_string()],
            "both cards of that name were offered"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-BSLEEP2"),
            "digivolved into the copy the controller chose"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BSLEEP"),
            "the other copy stayed in the trash"
        );
    }

    // Q2363: no source meets the requirements → the digivolve is not offered at all.
    #[test]
    fn main_no_valid_source_skips_digivolve() {
        let reg = Registry::new(vec![&CARD, &LV4_FOE, &BELPH_SLEEP, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-L4"])); // a Lv.4 source — the line (Lv.6) does NOT accept
        g.players[0].hand = vec!["BT13-109".into()];
        g.players[0].trash = vec!["T-BSLEEP".into()];
        g.players[1].battle.push(inst(10, &["T-SRC"])); // opp Lv.6 to delete
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            if matches!(d.kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!saw_gate, "no valid source → no digivolve gate");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BSLEEP"),
            "Belphemon: Sleep stayed in the trash"
        );
    }

    // Q1740/Q2363: "without paying the cost" is not "ignoring the digivolution requirements". With
    // a legal source on the board the gate IS asked, and the source pick offers only the Digimon
    // the [Belphemon: Sleep Mode] line accepts — the red Lv.4 beside it is not one.
    #[test]
    fn the_source_pick_offers_only_the_digimon_the_line_accepts() {
        let reg = Registry::new(vec![&CARD, &LV4_FOE, &BELPH_SLEEP, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-L4"])); // red Lv.4 — the purple Lv.6 line refuses it
        g.players[0].battle.push(inst(2, &["T-SRC"])); // purple Lv.6 — accepted
        g.players[0].hand = vec!["BT13-109".into()];
        g.players[0].trash = vec!["T-BSLEEP".into()];
        g.players[0].deck = vec!["T-SRC".into(); 2];
        g.players[1].battle.push(inst(10, &["T-SRC"])); // opp Lv.6 to delete
        let mut e = Engine::new(g, &reg);
        let mut source_options: Option<Vec<crate::Iid>> = None;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let is_source_pick = d.prompt.label.as_ref() == Some(&DIGIVOLVE_SOURCE);
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if is_source_pick {
                        source_options = Some(options.clone());
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    } else {
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            source_options,
            Some(vec![2]),
            "only the purple Lv.6 is a legal source"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-BSLEEP"),
        );
    }

    // [Security]: trash a Lv.6 Digimon from hand → delete an opp Digimon with level ≤ 6.
    #[test]
    fn security_trashes_then_deletes_le_level() {
        let reg = Registry::new(vec![&CARD, &SRC, &LV6_FOE, &LV4_FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-L6"])); // p1 attacker (Lv.6)
        g.players[1].battle.push(inst(2, &["T-L4"])); // Lv.4
        g.players[0].hand = vec!["T-SRC".into()]; // a Lv.6 Digimon to trash (cap 6)
        g.players[0].security = vec!["BT13-109".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash the Lv.6
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // delete the Lv.6
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SRC"),
            "the Lv.6 was trashed (cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "an opp Digimon (level ≤ 6) deleted"
        );
    }

    // §15-7-4: declining the [Security] gate trashes no hand card and deletes nothing.
    #[test]
    fn declining_the_security_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC, &LV6_FOE, &LV4_FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-L6"])); // p1 attacker (Lv.6)
        g.players[0].hand = vec!["T-SRC".into()]; // a payable cost
        g.players[0].security = vec!["BT13-109".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision: {other:?}"), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SRC"),
            "the cost card stayed in hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 1),
            "no opponent Digimon was deleted"
        );
    }
}
