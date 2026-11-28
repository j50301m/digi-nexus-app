//! BT11-070 Destromon（デストロモン） — Black Digimon, Lv.5, DP 10000, play cost 10, Ultimate, Unknown type, Unknown attr.
//! Digivolve: Black Lv.4: Cost 5.
//! Effect: [Special Digivolution Condition] [Digivolve] 6 from [Vemmon]
//!         [When Digivolving] Reveal the top 3 cards of your deck. Place 1 [Vemmon] among them under
//!           this Digimon as its bottom digivolution card. Trash the rest. Then, if there are 5 or more
//!           [Vemmon] in this Digimon's digivolution cards, delete 1 of your opponent's Tamers.
//! Inherited: [Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, by placing 2 [Vemmon]
//!           from 1 of your [Galacticmon]'s digivolution cards at the bottom of their owners' decks,
//!           switch the target of attack to this Digimon.
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]` (the BT11-061 reveal-place-Vemmon idiom, "Trash the rest"): reveal
//!   top 3 into an owned batch, directly place the selected Vemmon under the source, then trash
//!   the remaining slots. The selected card never enters hand or trash as a waypoint.
//!   THEN if there are ≥5 [Vemmon] in this Digimon's digivolution cards — counted on the stack the
//!   placement left — delete 1 opponent Tamer.
//!
//! References: §1-3-6, §15-11-1.

use crate::card_query::catalog::bt11_070 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_070::GROUP_VEMMON_UNDER;

use crate::decision::prompt::catalog::bt11_070::DELETE_TAMER;
use crate::decision::prompt::catalog::bt11_070::GALACTI_PICK;
use crate::decision::prompt::catalog::bt11_070::SWITCH_GATE;
use crate::decision::prompt::catalog::bt11_070::VEMMON_PICK;

use crate::decision::prompt::catalog::bt11_070::VEMMON_COST_PICK;

/// Count of [Vemmon]-named digivolution cards (strictly below the top) of `host`.
fn vemmon_in_stack(ctx: &Ctx, host: Iid) -> usize {
    ctx.game.instance(&host).map_or(0, |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| query::PRINTED_1.matches(d))
            .count()
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| route_revealed(ctx, batch, me),
    ))
}

fn route_revealed(ctx: &Ctx, batch: RevealBatch, me: Iid) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    // "Place 1 [Vemmon] among them under this Digimon" — MANDATORY when a [Vemmon] is revealed.
    let vemmon_offsets: Vec<DeckOffset> =
        revealed_offsets_where(&reveal, |d| d.matches_name(&query::PRINTED_1));
    let vemmon_chosen = if vemmon_offsets.is_empty() {
        Vec::new()
    } else {
        ctx.pick_grouped_from_revealed_prompt(
            &reveal,
            vec![RevealGroup {
                label: GroupLabel::Text(GROUP_VEMMON_UNDER.clone()),
                eligible: vemmon_offsets,
                min: 1,
                max: 1,
            }],
            &VEMMON_PICK,
        )?
    };
    let mut ops = Vec::new();
    if !vemmon_chosen.is_empty() {
        ops.push(Op::PlaceRevealedUnder {
            batch: batch.clone(),
            offsets: vemmon_chosen,
            host: me.clone(),
            below_top: false,
        });
    }
    ops.push(Op::TrashRevealed { batch });
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        delete_tamer_after_reveal(ctx, me)
    }))
}

fn delete_tamer_after_reveal(ctx: &Ctx, me: Iid) -> RunResult {
    // "Then, if there are 5 or more [Vemmon] in this Digimon's digivolution cards, delete 1 of
    // your opponent's Tamers." Counted on the stack the placement left.
    if vemmon_in_stack(ctx, me) < 5 {
        return Ok(Outcome::Nothing);
    }
    // `Filter::opponent_digimon` is Digimon-only, so an opponent Tamer must be scanned by hand
    // (battle-area top is a Tamer) and picked via iids.
    let opp = 1 - ctx.controller;
    let tamers: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if tamers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Mandatory "delete 1" (no "may") — a single forced pick when ≥1 opponent Tamer exists.
    let Some(t) = ctx
        .pick_from_iids_prompt(tamers, 1, 1, &DELETE_TAMER)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

static INHERITED_SWITCH_TARGET_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.game.turn() != ctx.controller && matches!(ctx.event.clone(), Event::Attacking { .. })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SWITCH_GATE),
        payment: CostPlan::One(CostPart::ReturnDigivolutionToDeck {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(
                        Filter::your_digimon().matches_name(&query::NAME_EXACT_GALACTICMON),
                    )
                },
                prompt: &GALACTI_PICK,
                auto_single: true,
            },
            accept: |d| query::PRINTED_1.matches(&d),
            count: CostCardCount::Exact(2),
            distinct_names: false,
            auto_all: false,
            prompt: &VEMMON_COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
                target: AttackTarget::Digimon(me),
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-070",
    name: "デストロモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 6 from [Vemmon].
        DigivolveReq {
            cost: 6,
            name_exact: Some("ベムモン"),
            ..DigivolveReq::EMPTY
        },
    ],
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
                "[When Digivolving] Reveal the top 3 cards of your deck. Place 1 [Vemmon] among them under this Digimon as its bottom digivolution card. Trash the rest. Then, if there are 5 or more [Vemmon] in this Digimon's digivolution cards, delete 1 of your opponent's Tamers.",
                "【進化時】自分のデッキの上から3枚オープンする。その中の「ベムモン」1枚をこのデジモンの進化元の下に置く。残りは破棄する。その後、このデジモンの進化元の「ベムモン」が5枚以上のとき、相手のテイマー1体を消滅させる。",
                "【進化時】從我方卡組最上面翻開3張卡片。將其中1張「異眼獸」放置在此數碼寶貝的進化元下面。廢除其餘卡片。之後，此數碼寶貝的進化元中有「異眼獸」5張以上時，消滅對方1隻馴獸師。",
                "【进化时】翻开我方卡组最上方的3张卡牌。将其中1张“贝姆兽”置于此数码宝贝的进化源最下方。剩余的卡牌丢弃。此后，当此数码宝贝的进化源中存在5张或更多“贝姆兽”时，消灭对方的1张驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, by placing 2 [Vemmon] from 1 of your [Galacticmon]'s digivolution cards at the bottom of their owners' decks, switch the target of attack to this Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、自分の「ラグナモン」1体の進化元から、「ベムモン」2枚をデッキの下に戻すことで、アタックの対象をこのデジモンに変更する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，從我方1隻「末日浩劫獸」的進化元中，將2張「異眼獸」放回卡組下面，攻擊對象變為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可从我方1只“诸神黄昏兽”的进化源中，将2张“贝姆兽”放回到卡组最下方，并将攻击对象变更为此数码宝贝。",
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
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                stages: &INHERITED_SWITCH_TARGET_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEMMON: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Two more [Vemmon]-named cards with DIFFERENT card numbers — which copy leaves the stack is
    // observable only when the copies are told apart.
    static VEMMON_B: CardDef = CardDef {
        number: "T-VEMB",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VEMMON_C: CardDef = CardDef {
        number: "T-VEMC",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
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
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTMR",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GALACTI: CardDef = CardDef {
        number: "T-GAL",
        name: "ラグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: reveal Vemmon + 2 filler, place the Vemmon under self (5th Vemmon counting
    // the 4 already under), trash the rest, and ≥5 Vemmon → delete an opponent Tamer.
    #[test]
    fn places_vemmon_and_deletes_tamer_at_five() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &FILL, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Four Vemmon including the source become four under-cards after digivolving.
        // Only the actual revealed placement supplies the fifth.
        g.players[0]
            .battle
            .push(inst(1, &["T-VEM", "T-VEM", "T-VEM", "T-VEM"], false));
        g.players[0].hand = vec!["BT11-070".into()];
        // tail = top: reveal VEM(o0), FILL(o1), FILL(o2). +1 §8-1-3 draw fodder.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-VEM".into(),
            "T-FILL".into(),
        ];
        g.players[1].battle.push(inst(10, &["T-OTMR"], false));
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
                DecisionKind::ChooseGrouped { groups, .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "the remaining three cards are publicly held"
                    );
                    let off = groups
                        .first()
                        .and_then(|gr| gr.eligible.first().copied())
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![off]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            me.stack().iter().filter(|x| *x == "T-VEM").count() >= 5,
            "≥5 Vemmon under Destromon"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Tamer deleted (≥5 Vemmon)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the rest were trashed"
        );
    }

    #[test]
    fn whole_source_payment_rejects_mixing_two_galacticmon() {
        let reg = Registry::new(vec![
            &CARD, &VEMMON, &VEMMON_B, &VEMMON_C, &GALACTI, &ATTACKER,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 40;
        g.players[0].battle = vec![
            inst(1, &["BT11-070", "T-GAL"], false),
            inst(2, &["T-VEM", "T-VEM", "T-GAL"], false),
            inst(3, &["T-VEMB", "T-VEMC", "T-GAL"], false),
        ];
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap().clone();
        let DecisionKind::ChooseMaterials {
            options, locations, ..
        } = decision.kind.selection_kind()
        else {
            panic!("expected the complete source payment: {decision:?}");
        };
        assert_eq!(options.len(), 4);
        assert_eq!(decision.prompt.selection_order, vec![0, 1, 2, 3]);
        assert_eq!(locations[0].as_ref().unwrap().iid, 2);
        assert_eq!(locations[2].as_ref().unwrap().iid, 3);
        for invalid in [vec![0], vec![0, 2]] {
            assert_eq!(
                e.resume(Answer::Optional(Some(Box::new(Answer::Indices(invalid))))),
                StepResult::AwaitDecision
            );
            assert_eq!(e.decision(), Some(&decision));
        }
        assert_eq!(
            e.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![
                3, 2
            ]))))),
            StepResult::Idle
        );

        assert_eq!(e.committed().players[0].deck, vec!["T-VEMB", "T-VEMC"]);
        let battle = &e.committed().players[0].battle;
        assert_eq!(
            battle.iter().find(|i| i.iid == 2).unwrap().stack().len() - 1,
            2
        );
        assert_eq!(
            battle.iter().find(|i| i.iid == 3).unwrap().stack().len() - 1,
            0
        );
    }

    // Inherited [Opponent's Turn] switch: on an opponent attack, pay 2 [Vemmon] from a [Galacticmon]'s
    // dv-cards to switch the attack target to this Destromon.
    #[test]
    fn switches_attack_to_self_paying_from_galacticmon() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &GALACTI, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 40;
        // p0: Destromon as a buried inherited box under a top, suspended (so it can become the target);
        // plus a [Galacticmon] holding 2 Vemmon under-cards (the cost source).
        g.players[0]
            .battle
            .push(inst(1, &["BT11-070", "T-GAL"], false)); // Destromon X carries the inherited box
        g.players[0]
            .battle
            .push(inst(2, &["T-VEM", "T-VEM", "T-GAL"], false)); // Galacticmon w/ 2 Vemmon under
        // p1 attacks the player.
        let mut atk = inst(10, &["T-ATK"], false);
        atk.entered_turn = 1;
        g.players[1].battle.push(atk);
        g.players[1].security = vec!["T-ATK".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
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
        // 2 Vemmon returned to the deck bottom from the Galacticmon's stack.
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 2,
            "2 [Vemmon] placed at the deck bottom (cost)"
        );
        let gal = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            gal.stack().iter().filter(|x| *x == "T-VEM").count(),
            0,
            "Galacticmon's 2 Vemmon under-cards left"
        );
    }

    /// §1-3-6 / §15-11-1: with THREE [Vemmon] under the [Galacticmon], the controller chooses which
    /// two pay — the engine must not take the bottom two for them.
    #[test]
    fn the_player_chooses_which_two_vemmon_pay_the_switch() {
        let reg = Registry::new(vec![
            &CARD, &VEMMON, &VEMMON_B, &VEMMON_C, &GALACTI, &ATTACKER,
        ]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT11-070", "T-GAL"], false));
        // Three distinguishable [Vemmon] under the Galacticmon, bottom-first.
        g.players[0]
            .battle
            .push(inst(2, &["T-VEM", "T-VEMB", "T-VEMC", "T-GAL"], false));
        let mut atk = inst(10, &["T-ATK"], false);
        atk.entered_turn = 1;
        g.players[1].battle.push(atk);
        g.players[1].security = vec!["T-ATK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut offered: Vec<CardId> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { options, .. } => {
                    offered = options.clone();
                    // Deliberately NOT the bottom two.
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![1, 2]),
                    )
                }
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
        assert_eq!(
            offered,
            vec![
                "T-VEM".to_string(),
                "T-VEMB".to_string(),
                "T-VEMC".to_string()
            ],
            "all three [Vemmon] were offered"
        );
        let c = e.committed();
        let gal = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Galacticmon still there");
        assert_eq!(
            gal.stack(),
            ["T-VEM".to_string(), "T-GAL".to_string()].as_slice(),
            "the [Vemmon] the controller kept is the one still under it"
        );
    }
}
