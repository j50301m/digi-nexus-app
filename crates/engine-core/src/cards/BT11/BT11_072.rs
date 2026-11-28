//! BT11-072 Machinedramon（ムゲンドラモン） — Black Digimon, Lv.6, DP 11000, play cost 11, Mega, [Machine], Virus.
//! Digivolve: Black/Red Lv.5: Cost 3.
//! Effect: [When Digivolving][On Play] Reveal the top 5 cards of your deck. Add 1 [Analogman] among
//!           them to your hand, and add 1 card with [Cyborg] or [Machine] in its traits to your hand
//!           or place it under this Digimon as its bottom digivolution card. Trash the rest.
//!         [On Deletion] By placing 1 of your [Analogman]s in play at the bottom of its owner's deck,
//!           you may play 1 [Machinedramon] from your hand without paying the cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the official `BlackRed Lv.5 cost 3` row = TWO single-colour OR lines (Black/Red Lv.5,
//!   cost 3) per the BT8 2-colour convention.
//!
//! - effect[0]/[1] `[When Digivolving]`+`[On Play]` (one body, two `Effect` entries — the BT9-046
//!   idiom). Reveal top 5, then (Q2100/2101 — the two adds are INDEPENDENT, each fires if its card is
//!   present):
//!   • "Add 1 [Analogman]" (name-CONTAINS, alias-aware) → HAND (≤1, mandatory if any revealed);
//!   • "add 1 [Cyborg]/[Machine]-trait card to your hand OR place it under this Digimon as its
//!   bottom digivolution card" — pick ≤1 over the REMAINING offsets, then a mode (hand / under).
//!   • Each selected owned slot moves directly to its chosen destination; only the remainder
//!   is trashed. No hand/trash waypoint, predicted index, or copied card identity is needed.
//!
//! References: Q2101, §15-7.

use crate::card_query::catalog::bt11_072 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_072::GROUP_ANALOGMAN;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_072::GROUP_CYBORG_MACHINE;

use crate::decision::prompt::catalog::bt11_072::ANALOG_PICK;
use crate::decision::prompt::catalog::bt11_072::CYBORG_MODE;
use crate::decision::prompt::catalog::bt11_072::CYBORG_PICK;
use crate::decision::prompt::catalog::bt11_072::MODE_HAND;
use crate::decision::prompt::catalog::bt11_072::MODE_UNDER_BOTTOM;
use crate::decision::prompt::catalog::bt11_072::ONDEL_ANALOG_PICK;
use crate::decision::prompt::catalog::bt11_072::ONDEL_GATE;
use crate::decision::prompt::catalog::bt11_072::ONDEL_PLAY_PICK;

fn cyborg_or_machine(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt11_072::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt11_072::TRAIT_EXACT_2.matches(&d)
}

fn reveal_body(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::reveal(
        ctx.controller,
        5,
        RevealRemainder::Trash,
        move |ctx, batch| route_revealed(ctx, batch, me),
    ))
}

fn route_revealed(ctx: &Ctx, batch: RevealBatch, me: Iid) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
        revealed_offsets_where(&reveal, pred)
    };
    // ONE window: group A [Analogman] → HAND (Q2100: independent of group B), group B
    // a [Cyborg]/[Machine]-trait card (its hand-or-under MODE stays a separate question below) —
    // "two distinct cards" is the window's unconditional cross-role exclusion.
    let analog_offsets = offsets_where(&|d| d.matches_name(&query::PRINTED_1));
    let cyborg_offsets = offsets_where(&cyborg_or_machine);
    let sets = ctx.pick_roles_from_revealed_prompt(
        &reveal,
        vec![
            RevealRoleSpec {
                label: ANALOG_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_ANALOGMAN.clone()),
                    eligible: analog_offsets,
                    min: 1,
                    max: 1,
                }],
            },
            RevealRoleSpec {
                label: CYBORG_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_CYBORG_MACHINE.clone()),
                    eligible: cyborg_offsets,
                    min: 1,
                    max: 1,
                }],
            },
        ],
        &REVEAL_ROLES_WINDOW,
    )?;
    let analog_chosen: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
    let cyborg_chosen: Vec<DeckOffset> = sets.get(1).cloned().unwrap_or_default();
    if analog_chosen.is_empty() {
        return route_cyborg(ctx, batch, me, cyborg_chosen);
    }
    Ok(Outcome::then_sequence(
        vec![Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: analog_chosen,
        }],
        move |ctx, _| route_cyborg(ctx, batch, me, cyborg_chosen.clone()),
    ))
}

fn route_cyborg(
    ctx: &Ctx,
    batch: RevealBatch,
    me: Iid,
    cyborg_chosen: Vec<DeckOffset>,
) -> RunResult {
    let mut ops = Vec::new();
    if !cyborg_chosen.is_empty() {
        let reveal = ctx.revealed(&batch.clone());
        let to_under = ctx.with_revealed(
            &reveal,
            ctx.pick_mode_prompt(&[&MODE_HAND, &MODE_UNDER_BOTTOM], &CYBORG_MODE),
        )? == 1;
        ops.push(if to_under {
            Op::PlaceRevealedUnder {
                batch: batch.clone(),
                offsets: cyborg_chosen,
                host: me,
                below_top: false,
            }
        } else {
            Op::AddRevealedToHand {
                batch: batch.clone(),
                offsets: cyborg_chosen,
            }
        });
    }
    ops.push(Op::TrashRevealed { batch });
    Ok(Outcome::Sequence(ops))
}

const ON_DELETION_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&ONDEL_GATE),
    payment: CostPlan::One(CostPart::ReturnFieldToDeckBottom {
        may_decline: false,
        candidates: |ctx| {
            let p = ctx.controller;
            // "by placing 1 of your [Analogman]s IN PLAY at the bottom of its owner's deck" — the §15-7 cost.
            // Candidates = the controller's battle-area cards whose top is named [Analogman] (a Tamer).
            let analogs: Vec<Iid> = ctx
                .game
                .battle(p)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid())
                        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
                })
                .map(|i| i.iid())
                .collect();
            // "you may play 1 [Machinedramon] from your hand" — needs a hand [Machinedramon] to be worth it,
            // but Q2101: the cost is payable even with none in hand (so the gate is offered when a field
            // [Analogman] exists, regardless of hand contents).
            if analogs.is_empty() {
                return Vec::new();
            }
            analogs
        },
        prompt: &ONDEL_ANALOG_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| play_machinedramon_after_cost(ctx)),
});

fn play_machinedramon_after_cost(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    let machine_hand: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && query::NAME_EXACT_MACHINEDRAMON.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !machine_hand.is_empty() {
        let opts: Vec<CardId> = machine_hand.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&sel) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &ONDEL_PLAY_PICK),
            )?
            .first()
            && let Some((index, _)) = machine_hand.get(sel).cloned()
        {
            ops.push(Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-072",
    name: "ムゲンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][On Play]",
                "【登場時】【進化時】",
                "【進化時】【登場時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving][On Play] Reveal the top 5 cards of your deck. Add 1 [Analogman] among them to your hand, and add 1 card with [Cyborg] or [Machine] in its traits to your hand or place it under this Digimon as its bottom digivolution card. Trash the rest.",
                "【登場時】【進化時】自分のデッキの上から5枚オープンする。その中の「アナログマン」1枚を手札に加え、特徴に「サイボーグ型」か「マシーン型」を持つカード1枚を手札に加えるか、このデジモンの進化元の下に置く。残りは破棄する。",
                "【進化時】【登場時】從我方卡組最上面翻開5張卡片。將其中1張「類比人」加入手牌，1張擁有「生化型」或「機械型」特徵的卡片加入手牌、或放置在此數碼寶貝的進化元下面。廢除其餘卡片。",
                "【登场时】【进化时】翻开我方卡组最上方的5张卡牌。将其中的1张“类比人”加入手牌，1张拥有“改造型”或“机械型”特征的卡牌加入手牌或置于此数码宝贝的进化源最下方。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] By placing 1 of your [Analogman]s in play at the bottom of its owner's deck, you may play 1 [Machinedramon] from your hand without paying the cost.",
                "【消滅時】自分の「アナログマン」1体をデッキの下に戻すことで、自分の手札から、「ムゲンドラモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】將我方1隻「類比人」放回卡組下面，從我方手牌中，1張「機械邪龍獸」不需耗費消耗值即可登場。",
                "【消灭时】可将我方的1张“类比人”放回到卡组最下方，并可以从我方的手牌中，不支付费用登场1张“无限龙兽”。",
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
                run: |ctx| reveal_body(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_body(ctx),
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_DELETION_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANALOG: CardDef = CardDef {
        number: "T-AN",
        name: "アナログマン",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static CYBORG: CardDef = CardDef {
        number: "T-CY",
        name: "Cybormon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static MACHINE: CardDef = CardDef {
        number: "T-MC",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn two_single_colour_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3)
        );
    }

    // [On Play]: reveal 5, add Analogman to hand, place the Cyborg card under self (mode 1), trash rest.
    #[test]
    fn on_play_adds_analogman_places_cyborg_under() {
        let reg = Registry::new(vec![&CARD, &ANALOG, &CYBORG, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        // The freshly-played Machinedramon is its OWN [On Play] host (a new instance, iid 50) — no
        // pre-existing copy needed (a spurious one would also have top "BT11-072" and confuse `.find`).
        // revealed top 5 (tail = top): Analog(o0), Cyborg(o1), Fill, Fill, Fill.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-CY".into(),
            "T-AN".into(),
        ];
        // Drive the [On Play] by playing a fresh copy from hand.
        g.players[0].hand = vec!["BT11-072".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "both roles address the owned public cards"
                    );
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChooseMode { .. } => {
                    assert!(
                        e.game().players[0]
                            .hand
                            .iter()
                            .any(|card| card.number() == &"T-AN".to_string()),
                        "Analogman is added before the second role's destination choice"
                    );
                    e.answer_choice(Answer::Number(1))
                } // place under
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AN".to_string()),
            "Analogman added to hand"
        );
        // The Cyborg card is now a bottom digivolution card under the just-played Machinedramon.
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT11-072"))
            .unwrap();
        assert_eq!(
            host.stack_bottom(),
            Some(&"T-CY".to_string()),
            "Cyborg placed under self as bottom dv-card"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the rest was trashed"
        );
    }

    // effects[0] [When Digivolving]: digivolving into Machinedramon shares the same reveal body.
    #[test]
    fn when_digivolving_adds_analogman_places_cyborg_under() {
        let reg = Registry::new(vec![&CARD, &SRC5, &ANALOG, &CYBORG, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT11-072".into()];
        // Extra top filler absorbs the §8-1-3 digivolve draw, matching the [On Play] test's order.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-CY".into(),
            "T-AN".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // place under
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AN".to_string()),
            "Analogman added to hand via the [When Digivolving] box"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            host.stack_bottom(),
            Some(&"T-CY".to_string()),
            "Cyborg placed under self as bottom dv-card"
        );
    }

    // [On Deletion]: place a field Analogman at deck bottom (cost), play a Machinedramon from hand free.
    #[test]
    fn on_deletion_places_analogman_plays_machinedramon() {
        for accept in [true, false] {
            let mut g = Game::new();
            g.turn = 1; // opponent's turn; p1 attacks and deletes p0's Machinedramon
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 0;
            g.next_iid = 50;
            // §11-2-7-1: a Digimon attack target must be SUSPENDED — iid 1 (the Machinedramon p1 deletes)
            // must be suspended for p1's attack to be legal.
            let mut md = inst(1, &["BT11-072"]);
            md.suspended = true;
            g.players[0].battle.push(md);
            g.players[0].battle.push(inst(2, &["T-AN"])); // field Analogman (the cost)
            g.players[0].hand = vec!["T-MC".into()];
            // p1 attacker big enough to delete the 11000 Machinedramon.
            static BIG: CardDef = CardDef {
                number: "T-BIG",
                name: "Bigmon",
                card_type: CardType::Digimon,
                colors: &[Color::Red],
                level: CardNumber::new(7),
                dp: CardNumber::new(15000),
                play_cost: CardNumber::new(15),
                ..CardDef::EMPTY
            };
            let reg = Registry::new(vec![&CARD, &ANALOG, &MACHINE, &SRC5, &FILL, &BIG]);
            g.players[1].battle.push(inst(10, &["T-BIG"]));
            g.players[1].deck = vec!["T-FILL".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(1),
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 40 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                        e.answer_choice(Answer::Iids(vec![2])) // the Analogman cost
                    }
                    DecisionKind::ChooseCards { min, options, .. } => {
                        assert_eq!(min, 0, "paying the return cost does not commit to play");
                        assert_eq!(options, vec!["T-MC"]);
                        assert!(
                            !e.game().players[0].battle.iter().any(|i| i.iid == 2),
                            "Analogman returned before the hand choice"
                        );
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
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
                !c.players[0].battle.iter().any(|i| i.iid == 2),
                "the Analogman left the field (placed at deck bottom)"
            );
            assert!(
                c.players[0].deck.first().map(|card| card.number()) == Some(&"T-AN".to_string()),
                "Analogman at the deck bottom"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-MC")),
                accept,
                "the paid benefit is still optional"
            );
            assert_eq!(
                c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &"T-MC".to_string()),
                !accept
            );
        }
    }
}
