//! BT12-111 DarknessBagramon（ダークネスバグラモン） — Purple/Black Digimon, Lv.7, DP 15000, play cost 16, Mega, Virus,
//!         [Composite]/[Bagra Army].
//! Digivolve: Purple Lv.6: Cost 6. Black Lv.5: Cost 9.
//! Effect: [On Play][When Digivolving] Delete 1 of your opponent's Digimon. Then, you may place up to 5
//!           Digimon cards with the [Bagra Army] trait from your trash as digivolution cards of this
//!           Digimon.
//!         [Opponent's Turn] When an opponent's Digimon digivolves or attacks, by trashing 5 cards in
//!           this Digimon's digivolution cards, return all Tamers to their owners' hands.
//! Inherited: (none)
//! Security: (none)
//! [Special Play Condition] DigiXros -3: [DarkKnightmon] × [Bagramon]
//!
//! Whole-card ownership. Boxes:
//!
//! - digivolve: TWO lines — purple Lv.6 cost 6, black Lv.5 cost 9 (DB-verified).
//!
//! - digixros (DigiXros -3): two max-1 name slots, [DarkKnightmon] × [Bagramon] (one of each),
//!   cost_reduction 3 per material.
//!
//! References: §15-7, §4-4-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_111::DELETE_PICK;
use crate::decision::prompt::catalog::bt12_111::PLACE_BAGRA;
use crate::decision::prompt::catalog::bt12_111::RETURN_TAMERS_GATE;

/// "[Bagra Army] trait Digimon card" — the trash placement candidate.
fn bagra_army_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt12_111::TRAIT_EXACT_1.matches(&d)
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // 1. Delete 1 opponent Digimon.
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)? {
        ops.push(Op::Delete { iid });
    }
    if ops.is_empty() {
        then_place_bagra(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| then_place_bagra(ctx)))
    }
}

fn then_place_bagra(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx
        .self_iid
        .clone()
        .filter(|iid| ctx.game.instance(iid).is_some())
    else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = Vec::new();
    let trash_bagra: Vec<usize> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(bagra_army_digimon))
        .map(|(i, _)| i)
        .collect();
    if !trash_bagra.is_empty() {
        let cap = 5.min(trash_bagra.len()) as u8;
        let picks = ctx.for_ordered_placement(
            ctx.pick_zone_cards_prompt(
                ctx.controller,
                CardZone::Trash,
                CardFilter::any()
                    .with_trait(&crate::card_query::catalog::bt12_111::TRAIT_EXACT_1)
                    .card_type(CardType::Digimon),
                0,
                cap,
                &PLACE_BAGRA,
            ),
            &[],
        )?;
        if !picks.is_empty() {
            ops.push(Op::PlaceTrashCardsUnder {
                order: PlacementOrder::Selected,
                player: ctx.controller,
                host: me,
                indices: picks,
                below_top: false, // §4-4-2: at the bottom
            });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// All field Tamer iids (both players) — the "return all Tamers to their owners' hands" targets.
fn all_field_tamers(ctx: &Ctx) -> Vec<Iid> {
    let mut out = Vec::new();
    for __seat in 0..2usize {
        for inst in ctx.game.battle(__seat) {
            if top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer()) {
                out.push(inst.iid());
            }
        }
    }
    out
}

/// The shared `[Opponent's Turn]` body: by trashing 5 of this Digimon's dv-cards, return all Tamers.
static RETURN_ALL_TAMERS_REACTOR_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_TAMERS_GATE),
    payment: CostPlan::One(CostPart::TrashSelfDigivolution {
        count: 5,
        prompt: &crate::ctx::CHOSEN_TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(
            Simultaneous::ReturnToHand {
                targets: all_field_tamers(ctx),
            }
            .into_ops(),
        ))
    }),
});

/// `[Opponent's Turn]` gate for the digivolve half (M4 event scoped by the owner).
static REACTOR_ON_OPP_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::OpponentDigivolvedOrStackAddedTo { owner, .. } = ctx.event.clone() else {
            return false;
        };
        if owner == ctx.controller {
            return false; // must be an OPPONENT's Digimon
        }
        true
    },
    then: &RETURN_ALL_TAMERS_REACTOR_STAGES,
};

/// `[Opponent's Turn]` gate for the attack half. The `WhenOpponentAttacks` broadcast already targets
/// only the non-attacking side, but gate on the [Opponent's Turn] bracket explicitly (ST14-09 idiom).
static REACTOR_ON_OPP_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() == ctx.controller {
            return false;
        }
        true
    },
    then: &RETURN_ALL_TAMERS_REACTOR_STAGES,
};

pub static CARD: CardDef = CardDef {
    number: "BT12-111",
    name: "ダークネスバグラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(16),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 9,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::BAGRA_ARMY],
    digixros: &[XrosReq {
        // DigiXros -3: [DarkKnightmon] × [Bagramon] (one of each named material).
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ダークナイトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["バグラモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 3,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Delete 1 of your opponent's Digimon. Then, you may place up to 5 Digimon cards with the [Bagra Army] trait from your trash as digivolution cards of this Digimon.",
                "【登場時】【進化時】相手のデジモン1体を消滅させる。その後、自分のトラッシュから、特徴に「バグラ軍」を持つデジモンカード5枚までをこのデジモンの進化元に置ける。",
                "【登場時】【進化時】消滅對方1隻數碼寶貝。之後，從我方廢卡區中，可將至多5張擁有「巴古拉軍」特徵的數碼寶貝卡放置在此數碼寶貝的進化元。",
                "【登场时】【进化时】消灭对方的1只数码宝贝。此后，可以从我方的废弃区中，将最多5张拥有“巴格拉军”特征的数码宝贝卡牌置于此数码宝贝的进化源中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an opponent's Digimon digivolves or attacks, by trashing 5 cards in this Digimon's digivolution cards, return all Tamers to their owners' hands.",
                "【相手のターン】相手のデジモンが進化したときか、アタックしたとき、このデジモンの進化元を、選んで5枚破棄することで、テイマー全てを手札に戻す。",
                "【對方回合】對方的數碼寶貝進化時、或攻擊時，選擇並廢除5張此數碼寶貝的進化元卡，並將全數馴獸師放回手牌。",
                "【对方的回合】当对方的数码宝贝进化时，或进行攻击时，可选择并丢弃此数码宝贝的5张进化源，并将所有的驯兽师放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentDigivolvesOrStackAdded,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &REACTOR_ON_OPP_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &REACTOR_ON_OPP_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE6: CardDef = CardDef {
        number: "T-P6",
        name: "Purple6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BAGRA: CardDef = CardDef {
        number: "T-BA",
        name: "バグラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: delete an opponent Digimon, then place up to 5 [Bagra Army] from trash.
    #[test]
    fn when_digivolving_deletes_then_places_bagra() {
        let reg = Registry::new(vec![&CARD, &PURPLE6, &BAGRA, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P6"])); // a Lv.6 purple source
        g.players[0].hand = vec!["BT12-111".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-BA".into(), "T-BA".into(), "T-FOE".into()]; // 2 [Bagra Army] + 1 not
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    assert!(
                        e.game().players[1]
                            .trash
                            .iter()
                            .any(|card| card.number() == "T-FOE")
                    );
                    // place both [Bagra Army] (the non-Bagra is not offered)
                    let idxs: Vec<usize> = (0..options.len()).collect();
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(idxs))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon deleted"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        // top (BT12-111) + the original P6 dv-card + 2 placed Bagra = 4.
        assert_eq!(
            me.stack().len(),
            4,
            "2 [Bagra Army] placed as dv-cards (over P6 + the form)"
        );
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_deletes_then_places_bagra() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT12-111".into()];
        g.players[0].trash = vec!["T-BA".into(), "T-BA".into(), "T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    assert!(
                        e.game().players[1]
                            .trash
                            .iter()
                            .any(|card| card.number() == "T-FOE")
                    );
                    let idxs: Vec<usize> = (0..options.len()).collect();
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(idxs))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon deleted"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT12-111"))
            .expect("alive");
        assert_eq!(
            me.stack().len(),
            3,
            "2 [Bagra Army] placed as dv-cards (over the printed top)"
        );
    }

    // DigiXros -3: [DarkKnightmon] × [Bagramon] — needs one of each (a max-matching of 2 name slots).
    #[test]
    fn digixros_three_requires_one_of_each() {
        static DARKKNIGHT: CardDef = CardDef {
            number: "T-DK",
            name: "ダークナイトモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DARKKNIGHT, &BAGRA, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-DK"])); // DarkKnightmon on field
        g.players[0].battle.push(inst(2, &["T-BA"])); // Bagramon on field
        g.players[0].hand = vec!["BT12-111".into()];
        g.players[0].deck = vec!["T-FOE".into(); 3];
        g.players[1].battle.push(inst(20, &["T-FOE"])); // a delete target for the On-Play
        let before = g.memory;
        // Both materials present → DigiXros legal; each placed material reduces cost 3 (16 - 6 = 10).
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-111")),
            "DarkKnightmon × Bagramon DigiXrosed into DarknessBagramon"
        );
        assert_eq!(
            before - c.memory,
            10,
            "DigiXros -3 ×2: 16 − 6 = 10 memory paid"
        );
    }

    // [Opponent's Turn]: when an opponent's Digimon DIGIVOLVES, trash 5 dv-cards → all Tamers bounce.
    #[test]
    fn opponent_digivolve_returns_all_tamers() {
        let reg = Registry::new(vec![&CARD, &PURPLE6, &BAGRA, &FOE, &TAMER, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 11;
        g.memory = -3;
        g.next_iid = 40;
        // p0's DarknessBagramon with ≥5 dv-cards to pay the cost.
        g.players[0].battle.push(inst(
            1,
            &["T-BA", "T-BA", "T-BA", "T-BA", "T-BA", "BT12-111"],
        ));
        // A Tamer on each side (both should bounce).
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[1].battle.push(inst(3, &["T-TAM"]));
        // p1's Lv.3 source + Lv.4 hand card to digivolve (drives the reactor).
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].hand = vec!["T-L4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 10,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { min, max, .. } => {
                    assert_eq!((min, max), (5, 5));
                    e.answer_choice(Answer::Indices(vec![0, 1, 2, 3, 4]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                } // pay the cost to bounce Tamers
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Both Tamers returned to hand.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "p0 Tamer bounced"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "p1 Tamer bounced"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TAM".to_string()),
            "p0 Tamer in hand"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TAM".to_string()),
            "p1 Tamer in hand"
        );
        // 5 dv-cards trashed → the stack lost 5 (was 6, now 1).
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .len(),
            1,
            "5 dv-cards trashed"
        );
    }

    // The printed cost is 「進化元を、選んで5枚破棄」, so the pick is offered every digivolution card
    // — an [X Antibody] among them included (Q1923). Declaring it spends one of the five on a card
    // an effect can't trash (Q1920), so only four really go. Whether a cost that came up short may
    // still return the Tamers is a §15-7-3 question this test does not pin.
    #[test]
    fn the_cost_pick_offers_a_guarded_digivolution_card() {
        let reg = Registry::new(vec![
            &CARD,
            &BAGRA,
            &FOE,
            &TAMER,
            &LV3,
            &LV4,
            &crate::cards::card_bt9_109::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 11;
        g.memory = -3;
        g.next_iid = 40;
        // Six digivolution cards, the bottom one guarded.
        g.players[0].battle.push(inst(
            1,
            &[
                "BT9-109", "T-BA", "T-BA", "T-BA", "T-BA", "T-BA", "BT12-111",
            ],
        ));
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].hand = vec!["T-L4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 10,
        });
        let mut offered: Option<Vec<String>> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered = Some(options);
                    assert_eq!(e.decision().unwrap().prompt.untrashable_options, vec![0]);
                    assert_eq!(
                        e.answer_choice(Answer::Indices(vec![0, 1, 2, 3, 4])),
                        StepResult::AwaitDecision
                    );
                    e.answer_choice(Answer::Indices(vec![1, 2, 3, 4, 5]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            offered.as_deref().map(<[String]>::len),
            Some(6),
            "all six digivolution cards are candidates"
        );
        assert_eq!(
            offered.as_ref().and_then(|o| o.first()).map(String::as_str),
            Some("BT9-109"),
            "the guarded card is offered at its own position"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["BT9-109".to_string(), "BT12-111".to_string()]),
            "all five payable sources went; the protected card stayed"
        );
    }

    // effect[3] [Opponent's Turn]: when an opponent's Digimon ATTACKS, trash 5 dv-cards → all Tamers
    // bounce.
    #[test]
    fn opponent_attack_returns_all_tamers() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &FOE, &TAMER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 11;
        g.memory = -3; // §16-16: not already on p0's side, or the attack is illegal
        g.next_iid = 40;
        // p0's DarknessBagramon with ≥5 dv-cards to pay the cost.
        g.players[0].battle.push(inst(
            1,
            &["T-BA", "T-BA", "T-BA", "T-BA", "T-BA", "BT12-111"],
        ));
        // A Tamer on each side (both should bounce).
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[1].battle.push(inst(3, &["T-TAM"]));
        g.players[1].battle.push(inst(10, &["T-FOE"])); // p1's attacker
        g.players[0].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { min, max, .. } => {
                    assert_eq!((min, max), (5, 5));
                    e.answer_choice(Answer::Indices(vec![0, 1, 2, 3, 4]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                } // pay the cost to bounce Tamers
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "p0 Tamer bounced"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "p1 Tamer bounced"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .len(),
            1,
            "5 dv-cards trashed"
        );
    }

    // [Opponent's Turn]: fewer than 5 dv-cards → the cost can't be paid → no bounce.
    #[test]
    fn reactor_fail_closed_without_five_undercards() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &FOE, &TAMER, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 11;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BA", "BT12-111"])); // only 1 dv-card
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].hand = vec!["T-L4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 10,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "Tamer NOT bounced (cost unpayable)"
        );
    }
}
