//! BT18-019 Millenniummon（ミレニアモン） — Digimon / Red·Black / Lv.7 / DP 14000 / play cost 14 / Mega / Virus /
//!   [Composite].
//! Digivolve: Red·Black Lv.6: Cost 4.
//! Effect: [Special Digivolution Condition] [DNA Digivolve] [Kimeramon] + [Machinedramon]: Cost 0
//!         [On Play] [When Digivolving] Delete 1 of your opponent's Digimon. Then, if DNA digivolving,
//!           by returning 1 of each Digimon card with different levels from your opponent's trash to
//!           the top of the deck, gain 1 memory for each returned card.
//!         [On Deletion] By returning 1 [Kimeramon] and 1 [Machinedramon] from your trash to the
//!           bottom of the deck, you may play 1 [Millenniummon] from your trash without paying the cost.
//!         [Special Play Condition] DigiXros -2: [Kimeramon]×[Machinedramon]
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2928/Q2929 — only Digimon cards WITH levels can be returned ("Lv.-" cards can't). Q2931 — the
//!   [On Deletion] "by" cost is all-or-none (need BOTH [Kimeramon] AND [Machinedramon]). Q2930 — the
//!   just-deleted Kimeramon/Machinedramon dv-cards (trashed alongside) qualify. Q5779/Q5780 — return 1
//!   of EACH distinct level when possible (one level present → just that one).

use crate::card_query::catalog::bt18_019 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_019::DELETE_PICK;
use crate::decision::prompt::catalog::bt18_019::REPLAY_GATE;
use crate::decision::prompt::catalog::bt18_019::REPLAY_PICK;
use crate::decision::prompt::catalog::bt18_019::RETURN_GATE;
use crate::decision::prompt::catalog::bt18_019::RETURN_PICK;

static ON_PLAY_DIGIVOLVE_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)?
            .map(|iid| Op::Delete { iid })
            .into_iter()
            .collect())
    },
    next: &EffectStage::If {
        condition: |ctx, _| matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }),
        then: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&RETURN_GATE),
            payment: CostPlan::One(CostPart::ReturnOpponentTrashByLevels {
                levels: CostTrashLevels::Each,
                prompt: &RETURN_PICK,
                bottom: false,
            }),
            benefit: &EffectStage::Process(|ctx, input| {
                let Some(paid) = input.paid() else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: paid.applied().count(0) as i32,
                }]))
            }),
        }),
    },
};

/// `[On Deletion]`: §15-7 "by returning 1 [Kimeramon] + 1 [Machinedramon] from trash to deck bottom"
/// (all-or-none) → play 1 [Millenniummon] from trash for free.
use crate::decision::prompt::catalog::bt18_019::REPLAY_COST_PICK;
static ON_DELETION_REPLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&REPLAY_GATE),
    payment: CostPlan::One(CostPart::ReturnCardSetToDeck {
        sources: CostCardSources::Trash,
        cards: &[
            CostCardRole {
                accept: |d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_EXACT_KIMERAMON.matches(&d)
                },
                prompt: &REPLAY_COST_PICK,
            },
            CostCardRole {
                accept: |d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_EXACT_MACHINEDRAMON.matches(&d)
                },
                prompt: &REPLAY_COST_PICK,
            },
        ],
        bottom: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| play_millenniummon_from_trash(ctx)),
});

/// The trash positions of every [Millenniummon] Digimon card `player` holds.
fn millenniummon_trash_indices(ctx: &Ctx, player: Pid) -> Vec<usize> {
    ctx.game
        .trash(player)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && query::NAME_EXACT_MILLENNIUMMON.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect()
}

/// The paid return does not force the optional play, even with one candidate.
fn play_millenniummon_from_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands = millenniummon_trash_indices(ctx, p);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts = cands
        .iter()
        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
        .collect();
    let Some(&index) = ctx
        .for_play(
            p,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 0, 1, &REPLAY_PICK),
        )?
        .first()
        .and_then(|&pos| cands.get(pos))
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
}

pub static CARD: CardDef = CardDef {
    number: "BT18-019",
    name: "ミレニアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        // Printed Red·Black Lv.6 cost-4 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    // Exact names; the Kimeramon side goes on top (§2-3-1-2, §8-2-2-2).
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: None,
            level: None,
        },
        right: DnaSourceSpec {
            color: None,
            level: None,
        },
        cost: 0,
    }],
    dna_card_reqs: &[[
        Some(DnaCardReq::Is("キメラモン")),
        Some(DnaCardReq::Is("ムゲンドラモン")),
    ]],
    traits: &[crate::TypeTrait::COMPOSITE],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["キメラモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ムゲンドラモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon. Then, if DNA digivolving, by returning 1 of each Digimon card with different levels from your opponent's trash to the top of the deck, gain 1 memory for each returned card.",
                "【登場時】【進化時】相手のデジモン1体を消滅させる。その後、ジョグレス進化していたなら、相手のトラッシュから、Lv.の異なるデジモンカード1枚ずつをデッキの上に戻すことで、戻した1枚ごとに、メモリー+1。",
                "【登場時】【進化時】消滅對方1隻數碼寶貝。之後，若進行合體進化，從對方廢卡區中，將Lv.不同的數碼寶貝卡各1張放回卡組上面，每放回1張，記憶體+1。",
                "【登场时】【进化时】消灭对方的1只数码宝贝。此后，若进行了合步进化，则可从对方的废弃区中，将Lv.数值不同的数码宝贝卡牌各1张放回到其卡组最上方，每放回1张，内存值+1。",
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
                "[On Deletion] By returning 1 [Kimeramon] and 1 [Machinedramon] from your trash to the bottom of the deck, you may play 1 [Millenniummon] from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、「キメラモン」と「ムゲンドラモン」1枚ずつをデッキの下に戻すことで、自分のトラッシュから、「ミレニアモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，將「基米拉獸」和「機械邪龍獸」各1張放回卡組下面，從我方廢卡區中，1張「千年獸」不需耗費消耗值即可登場。",
                "【消灭时】可从我方的废弃区中，将1张“奇美拉兽”和1张“无限龙兽”放回到卡组最下方，并可以从我方的废弃区中，不支付费用登场1张“千年兽”。",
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
                stages: &ON_PLAY_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_DELETION_REPLAY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KIMERAMON: CardDef = CardDef {
        number: "T-KIME",
        name: "キメラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static MACHINEDRAMON: CardDef = CardDef {
        number: "T-MACH",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_LV3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LV4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // DNA digivolve [Kimeramon]+[Machinedramon] → Millenniummon: delete 1 opp, then return 1 of each
    // distinct level from opp trash to deck top + gain memory.
    #[test]
    fn dna_digivolve_deletes_and_returns_distinct_levels() {
        let reg = Registry::new(vec![
            &CARD,
            &KIMERAMON,
            &MACHINEDRAMON,
            &OPP,
            &OPP_LV3,
            &OPP_LV4,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 5;
        g.next_iid = 30;
        // Two DNA sources (Lv.5 Kimeramon + Lv.6 Machinedramon).
        g.players[0].battle.push(inst(1, &["T-KIME"]));
        g.players[0].battle.push(inst(2, &["T-MACH"]));
        g.players[0].hand = vec!["BT18-019".into()];
        g.players[0].deck = vec!["T-KIME".into()]; // §8-1-3 draw
        // An opponent Digimon to delete + an opponent trash with two distinct levels (3 and 4).
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[1].trash = vec!["T-O3".into(), "T-O4".into()];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![20]),
                    )
                }
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let picks: Vec<usize> = groups
                        .iter()
                        .filter_map(|gr| gr.eligible.first().copied())
                        .collect();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(picks),
                    )
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opp Digimon was deleted"
        );
        // Both distinct-level cards returned from opp trash to the deck top (the deleted Digimon
        // T-OPP now sits in the trash, so the trash is not empty — only the two cards left it).
        assert!(
            !c.players[1]
                .trash
                .iter()
                .any(|x| x == "T-O3" || x == "T-O4"),
            "both distinct-level cards returned from opp trash"
        );
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-O3")
                && c.players[1].deck.iter().any(|x| x == "T-O4"),
            "the two returned cards landed on the opp deck"
        );
        // +2 memory (one per returned card) on top of the −0 DNA cost.
        assert_eq!(
            c.memory,
            mem_before + 2,
            "gained 1 memory per returned card (2 cards)"
        );
    }

    // Regression: the DNA line is the NAMES [Kimeramon]+[Machinedramon] — a Lv.5+Lv.6
    // pair with the wrong names no longer satisfies it (the old level approximation accepted any
    // Lv.5+Lv.6), and the named pair works in EITHER §8-2-2 order. Revert `dna_card_reqs` to `&[]`
    // (and the sides to Lv.5/Lv.6) → the mismatched pair digivolves / the negative fails.
    #[test]
    fn dna_requires_the_printed_names_either_order() {
        static WRONG5: CardDef = CardDef {
            number: "T-W5",
            name: "Wrong5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        static WRONG6: CardDef = CardDef {
            number: "T-W6",
            name: "Wrong6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        // Negative: an unnamed Lv.5+Lv.6 pair (the OLD approximation's accepted shape) is rejected.
        let reg = Registry::new(vec![&CARD, &WRONG5, &WRONG6, &KIMERAMON, &MACHINEDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-W5"]));
        g.players[0].battle.push(inst(2, &["T-W6"]));
        g.players[0].hand = vec!["BT18-019".into()];
        g.players[0].deck = vec!["T-W5".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT18-019".to_string()),
            "an unnamed Lv.5+Lv.6 pair no longer satisfies the named line (r={r:?})"
        );
        // §8-2-2 either-order: the named pair fuses with Machinedramon listed FIRST too.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 9;
        g2.memory = 5;
        g2.next_iid = 30;
        g2.players[0].battle.push(inst(1, &["T-MACH"]));
        g2.players[0].battle.push(inst(2, &["T-KIME"]));
        g2.players[0].hand = vec!["BT18-019".into()];
        g2.players[0].deck = vec!["T-W5".into(); 3];
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r2 = match e2.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e2.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e2.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e2.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-019")),
            "[Machinedramon]+[Kimeramon] fuses in the swapped §8-2-2 order"
        );
    }

    // Is-vs-Contains discriminator: brackets-only 「キメラモン」 is the §2-3-1-2 EXACT name, so a
    // strict-superset name must NOT fill the side. The live pool has one — マリンキメラモン
    // (BT4-031) — and this synthetic keeps the case pinned to the name rather than to that
    // card's other fields. Revert `DnaCardReq::Is` to `Contains` → the pair fuses → this fails.
    #[test]
    fn dna_named_line_rejects_kimeramon_superset_name() {
        static KIME_SUPER: CardDef = CardDef {
            number: "T-KSUP",
            name: "キメラモン: Composite Mode",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KIME_SUPER, &MACHINEDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-KSUP"]));
        g.players[0].battle.push(inst(2, &["T-MACH"]));
        g.players[0].hand = vec!["BT18-019".into()];
        g.players[0].deck = vec!["T-MACH".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        // Drain to Idle so a WRONGLY-accepted fusion cannot hide behind a pending decision
        // (`committed()` on a stalled run is the pre-action state — a vacuous pass).
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT18-019".to_string()),
            "a strict-superset [Kimeramon…] name does not satisfy the exact [Kimeramon] side"
        );
    }

    // Q2930 (§B-3a): the opponent's trash is EMPTY before the delete; the deleted stack
    // (a Lv.4 over a Lv.3) lands in it, and the continuation reads the post-delete trash — both of
    // those cards are the distinct-level candidates, returned to the deck top for +2 memory.
    #[test]
    fn just_deleted_stack_qualifies_for_the_return() {
        let reg = Registry::new(vec![&CARD, &KIMERAMON, &MACHINEDRAMON, &OPP_LV3, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-KIME"]));
        g.players[0].battle.push(inst(2, &["T-MACH"]));
        g.players[0].hand = vec!["BT18-019".into()];
        g.players[0].deck = vec!["T-KIME".into()];
        g.players[1].battle.push(inst(20, &["T-O3", "T-O4"])); // Lv.4 over a Lv.3
        // The opponent's trash holds nothing yet.
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
        );
        let mut grouped_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![20]),
                    )
                }
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => {
                    grouped_options = Some(options.clone());
                    let picks: Vec<usize> = groups
                        .iter()
                        .filter_map(|gr| gr.eligible.first().copied())
                        .collect();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(picks),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            grouped_options,
            Some(vec!["T-O3".to_string(), "T-O4".to_string()]),
            "the just-deleted stack's two cards are the return candidates (post-delete trash)"
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20));
        assert!(
            c.players[1].trash.is_empty(),
            "both cards of the deleted stack were returned to the deck"
        );
        assert_eq!(c.players[1].deck.len(), 2);
        assert_eq!(c.memory, mem_before + 2, "+1 memory per returned card");
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand (not DNA — the "if DNA
    // digivolving" clause stays inert, only the delete fires).
    #[test]
    fn on_play_deletes_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-019".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opp Digimon was deleted by the [On Play]"
        );
    }

    // [On Deletion]: return [Kimeramon]+[Machinedramon] from trash to deck bottom → play a
    // [Millenniummon] from trash for free.
    #[test]
    fn on_deletion_replays_millenniummon_from_trash() {
        // An opponent self-Option deleting p0's iid 1 by effect.
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Option,
            colors: &[],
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
        for play in [false, true] {
            let reg = Registry::new(vec![&CARD, &KIMERAMON, &MACHINEDRAMON, &DELETER]);
            let mut g = Game::new();
            g.turn = 1; // opponent acts
            g.phase = Phase::Main;
            g.turn_count = 10;
            g.memory = -3;
            g.next_iid = 30;
            // A Millenniummon on the field (iid 1) to be deleted → its [On Deletion] fires.
            g.players[0].battle.push(inst(1, &["BT18-019"]));
            // Trash has Kimeramon + Machinedramon (the cost) + a spare Millenniummon to replay.
            g.players[0].trash = vec!["T-KIME".into(), "T-MACH".into(), "BT18-019".into()];
            g.players[1].hand = vec!["T-DEL".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::UseOption {
                    player: 1,
                    hand_idx: 0,
                },
            );
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        let answer = crate::card_test_choices::first_complete_selection(
                            &e.decision().unwrap().kind,
                        );
                        crate::cards::common::resume_with_placement_order(&mut e, answer)
                    }
                    DecisionKind::ChooseCards { min, .. } => {
                        assert_eq!(min, 0);
                        assert!(
                            !e.game().players[0]
                                .trash
                                .iter()
                                .any(|c| c == KIMERAMON.number || c == MACHINEDRAMON.number)
                        );
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Indices(if play { vec![0] } else { vec![] }),
                        )
                    }
                    // Resolve pending effects in queue order.
                    DecisionKind::ChoosePendingEffect { options } => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Number(options.len() as i32),
                        )
                    }
                    _ => {
                        let answer = crate::card_test_choices::first_complete_selection(
                            &e.decision().unwrap().kind,
                        );
                        crate::cards::common::resume_with_placement_order(&mut e, answer)
                    }
                };
            }
            let c = e.committed();
            // A Millenniummon is back on p0's field (replayed from the trash).
            assert_eq!(r, StepResult::Idle);
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("BT18-019")),
                play
            );
            assert_eq!(
                c.players[0]
                    .trash
                    .iter()
                    .filter(|c| c.as_str() == CARD.number)
                    .count(),
                if play { 1 } else { 2 }
            );
            // The cost: Kimeramon + Machinedramon left the trash (returned to deck bottom).
            assert!(
                !c.players[0].trash.iter().any(|x| x == "T-KIME"),
                "Kimeramon paid (returned to deck)"
            );
            assert!(
                !c.players[0].trash.iter().any(|x| x == "T-MACH"),
                "Machinedramon paid (returned to deck)"
            );
        }
    }
    #[test]
    fn dna_can_decline_return_after_actual_delete() {
        let reg = Registry::new(vec![&CARD, &KIMERAMON, &MACHINEDRAMON, &OPP]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[KIMERAMON.number]));
        g.players[0].battle.push(inst(2, &[MACHINEDRAMON.number]));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![KIMERAMON.number.into()];
        g.players[1].battle.push(inst(20, &[OPP.number]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2]
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![20])),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert!(e.game().players[1].battle.is_empty());
        assert_eq!(e.game().players[1].trash, vec![OPP.number.to_string()]);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.game().memory, 5);
        assert!(e.game().players[1].deck.is_empty());
        assert_eq!(e.game().players[1].trash, vec![OPP.number.to_string()]);
    }
}
