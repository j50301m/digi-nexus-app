//! BT25-013 Firamon（ファイラモン） — Digimon / Red / Lv.4 / DP 5000 / play 4 / Champion / Vaccine /
//!   [Beast]/[Iliad]/[TS].
//! Digivolve: Red Lv.3: Cost 2 / Blue Lv.3: Cost 2 (§4-24 dual dump row `colors:["red","blue"]`
//!   = TWO single-colour OR lines, never an AND).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] By trashing 1 card in your hand, you may return 1 red or blue
//!     [Iliad] trait Digimon card from your trash to the hand.
//!   [Your Turn] When your Digimon are played or digivolve, if any of them are blue, this Digimon
//!     may digivolve into [Flaremon] in the hand with the cost reduced by 1.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! Q&A: Q6255 — the cost (trash 1 hand card) may be paid while DECLINING the return (the return
//!   half is independently optional). Q6256 — the [Your Turn] box triggers on NON-blue plays/
//!   digivolves too but can only be ACTIVATED when that Digimon is blue (behaviourally identical
//!   here: no OPT is burned, the run just does nothing). Q6257 — the colour references the
//!   Digimon AFTER it digivolves (the new top's effective colours).
//!
//! Q&A references: Q5613.

use crate::card_query::catalog::bt25_013 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_013::COST_GATE;
use crate::decision::prompt::catalog::bt25_013::COST_PICK;
use crate::decision::prompt::catalog::bt25_013::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt25_013::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt25_013::RETURN_PICK;

/// "1 red or blue [Iliad] trait Digimon card" (a trash card — printed colour read).
fn red_or_blue_iliad_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Red) || d.printed_colors().contains(&Color::Blue))
        && crate::card_query::catalog::bt25_013::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]/[When Digivolving]`: by trashing 1 hand card, return 1 red/blue [Iliad] Digimon
/// card from the trash to the hand (the just-trashed card is a legal target).
const TRASH_THEN_SALVAGE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false; // the cost is unpayable (§15-7-2) — no offer
        }
        if false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // Q3663: the card the cost just trashed is in the trash now, so the candidates are
            // simply the trash as it stands.
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(red_or_blue_iliad_digimon))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            // Q6255: the return half is independently optional — declining keeps the paid cost.
            // §15-7-5: the cost may be paid with zero candidates.
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
                .first()
                .and_then(|&j| cands.get(j))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![index],
            }]))
        }),
    }),
};

/// `[Your Turn]` observer: one of your Digimon was played or digivolved and it is blue →
/// this Digimon may digivolve into a hand [Flaremon] with the cost reduced by 1.
fn on_blue_played_or_digivolved(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "your Digimon are played or digivolve" — scope the event's subject to YOUR side.
    if !your_played_or_digivolved(ctx).into_iter().any(|iid| {
        ctx.game.is_field_digimon(ctx.registry, &iid)
            && ctx
                .game
                .effective_colors(ctx.registry, &iid)
                .contains(&Color::Blue)
    }) {
        return Ok(Outcome::Nothing);
    }
    // Hand [Flaremon] candidates this Digimon may digivolve into ("with the cost reduced by 1"
    // waives nothing but cost).
    let cands: Vec<usize> = ctx.blast_digivolve_candidates(&me, CardZone::Hand, &|d| {
        d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
    });
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(&sel) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                1,
                1,
                &DIGIVOLVE_PICK,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(into) = cands.get(sel).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index: into,
            payment: Payment::PrintedCost { discount: 1 }, // "with the cost reduced by 1" — pays the remainder, floored at 0
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-013",
    name: "ファイラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24 dual printed line: two single-colour OR lines (never &[Red, Blue]).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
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
                "[On Play] [When Digivolving] By trashing 1 card in your hand, you may return 1 red or blue [Iliad] trait Digimon card from your trash to the hand.",
                "【登場時】【進化時】自分の手札1枚を破棄することで、自分のトラッシュから、特徴「イリアス」を持つ赤/青のデジモンカード1枚を手札に戻せる。",
                "【登場時】【進化時】廢除我方手牌1張，從我方廢卡區中，可將1張擁有「伊利亞斯」特徵紅色/藍色的數碼寶貝卡放回手牌。",
                "【登场时】【进化时】可丢弃我方的1张手牌，并可以从我方的废弃区中，将1张拥有“伊利亚斯”特征的红色/蓝色数码宝贝卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your Digimon are played or digivolve, if any of them are blue, this Digimon may digivolve into [Flaremon] in the hand with the cost reduced by 1.",
                "【自分のターン】自分のデジモンが登場/進化したとき、そのデジモンが青なら、このデジモンを手札の「フレアモン」に支払うコスト-1で進化できる。",
                "【我方回合】我方數碼寶貝登場/進化時，若該數碼寶貝為藍色，此數碼寶貝可以耗費進化消耗值-1進化成手牌中的「耀獅獸」。",
                "【我方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝为蓝色，则可以将此数码宝贝以需支付的费用-1进化成手牌中的“耀狮兽”。",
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
                stages: &TRASH_THEN_SALVAGE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_THEN_SALVAGE_STAGES,
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_blue_played_or_digivolved(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue [Iliad] Digimon (both a salvage target and the blue play-subject).
    static BLUEILIAD: CardDef = CardDef {
        number: "T-BLI",
        name: "Blueiliadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    // A green [Iliad] Digimon — colour-excluded from the salvage pool.
    static GREENILIAD: CardDef = CardDef {
        number: "T-GLI",
        name: "Greeniliadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    // A [Flaremon] Lv.5 whose line accepts a red Lv.4 for cost 3 (→ pays 2 with the −1).
    static FLARE: CardDef = CardDef {
        number: "T-FLA",
        name: "フレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [On Play]: trash 1 hand card, return the blue [Iliad] from the trash (the green [Iliad]
    // is colour-excluded).
    #[test]
    fn on_play_trashes_then_salvages() {
        let reg = Registry::new(vec![&CARD, &BLUEILIAD, &GREENILIAD, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-013".into(), "T-PLAIN".into()];
        g.players[0].trash = vec!["T-GLI".into(), "T-BLI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } if options.len() == 1 => {
                    // Both the cost pick (only T-PLAIN in hand) and the return pick (only the
                    // blue [Iliad] qualifies) are single-option.
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-PLAIN"),
            "the cost was trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-BLI"),
            "the blue [Iliad] returned"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-GLI"),
            "the green [Iliad] stayed"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Firamon also offers the trash-then-
    // salvage box.
    #[test]
    fn when_digivolving_trashes_then_salvages() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &BLUEILIAD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PLAIN"])); // digivolve source (Red Lv.3)
        g.players[0].hand = vec!["BT25-013".into(), "T-BLI".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
                Answer::Bool(true),
                Answer::Indices(vec![0]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-BLI"),
            "the trashed blue [Iliad] came right back to the hand"
        );
    }

    // The just-trashed hand card is itself a legal return target.
    #[test]
    fn salvages_the_just_trashed_card() {
        let reg = Registry::new(vec![&CARD, &BLUEILIAD]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-013".into(), "T-BLI".into()]; // trash target = the only match
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
            c.players[0].hand.iter().any(|h| h == "T-BLI"),
            "the trashed blue [Iliad] came right back to the hand"
        );
        assert!(c.players[0].trash.is_empty(), "the trash ended empty");
    }

    // Q6255: the cost may be paid while DECLINING the return.
    #[test]
    fn q6255_cost_without_return() {
        let reg = Registry::new(vec![&CARD, &BLUEILIAD, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-013".into(), "T-PLAIN".into()];
        g.players[0].trash = vec!["T-BLI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                // Yes to the COST gate, no to the RETURN gate.
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&COST_GATE)))
                }
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices(if min == 0 { vec![] } else { vec![0] }))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-PLAIN"),
            "the cost was still paid"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-BLI"),
            "the blue [Iliad] stayed in the trash (Q6255: return declined)"
        );
    }

    // With an empty hand the cost is unpayable — no offer at all (§15-7-2). (The hand is empty
    // after playing Firamon itself.)
    #[test]
    fn empty_hand_no_offer() {
        let reg = Registry::new(vec![&CARD, &BLUEILIAD]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-013".into()];
        g.players[0].trash = vec!["T-BLI".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(
            e.answer_choice(Answer::Number(2)),
            StepResult::Idle,
            "unpayable cost — no effect gate"
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-BLI"),
            "trash untouched"
        );
    }

    // [Your Turn] observer: playing a BLUE Digimon lets Firamon digivolve into the hand
    // [Flaremon] paying 3 − 1 = 2.
    #[test]
    fn blue_play_offers_discounted_flaremon_digivolve() {
        let reg = Registry::new(vec![&CARD, &BLUEILIAD, &FLARE, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-013"]));
        g.players[0].hand = vec!["T-BLI".into(), "T-FLA".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play the blue Digimon
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-FLA"),
            "Firamon digivolved into the hand [Flaremon]"
        );
        // Blue play cost 2 + digivolve (3 − 1 = 2) → 10 − 4 = 6.
        assert_eq!(c.memory, 6, "digivolution cost 3 reduced by 1");
    }

    // A RED (non-blue) play does not open the offer.
    #[test]
    fn non_blue_play_no_offer() {
        let reg = Registry::new(vec![&CARD, &FLARE, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-013"]));
        g.players[0].hand = vec!["T-PLAIN".into(), "T-FLA".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play the red Digimon
        assert_eq!(r, StepResult::Idle, "no gate — the subject is not blue");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(me.stack().len(), 1, "no digivolve");
    }

    // Static shape: OR-split lines + [TS] special line + inherited [Your Turn] DP.
    #[test]
    fn static_shape_and_inherited_dp() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(3) && r.cost == 2)
        );
        assert!(red_or_blue_iliad_digimon(LiveCard::loose(&BLUEILIAD)));
        assert!(
            !red_or_blue_iliad_digimon(LiveCard::loose(&GREENILIAD)),
            "green is colour-excluded"
        );

        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-013", "T-PLAIN"])); // Firamon buried
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 2000,
            "[Your Turn] +2000"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "no boost on the opponent's turn"
        );
    }
}
