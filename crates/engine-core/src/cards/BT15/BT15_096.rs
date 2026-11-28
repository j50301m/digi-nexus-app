//! BT15-096 Supreme Connection!（至高のコネクション！！） — Option / Black / play 3
//! [Effect]
//!   [Main] Reveal the top 5 cards of your deck. Among them, add 1 card with the [Machine] or [Cyborg]
//!     trait to the hand and trash 1 such card. Return the rest to the top of the deck. Then, place
//!     this card in the battle area.
//!   [Main] ＜Delay＞
//!     ・You may play 1 level 5 or higher Digimon card with the [Machine] or [Cyborg] trait from your
//!       hand with the play cost reduced by 3.
//! [Inherited] (none)
//! [Security] Reveal the top 5 cards of your deck. Among them, add 1 card with the [Machine] or
//!     [Cyborg] trait to the hand and trash 1 such card. Return the rest to the top of the deck. Then,
//!     place this card in the battle area.
//! Q&A: Q2592 — you may ONLY trash a [Machine]/[Cyborg] card from the revealed set (not a non-trait
//!   card). Q2593 — with exactly 1 such card revealed, it is ADDED to the hand and nothing is trashed.
//!
//! - A single owned public batch routes the add role directly to hand and the trash role directly
//!   to trash, then returns the remaining slots to the deck TOP. There is no hand transit for the
//!   trashed card, and no predicted hand index. Q2593: one candidate is added with no trash role.
//!
//! References: §15-7-5.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt15_096::GROUP_MACHINE_CYBORG_ADD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt15_096::GROUP_MACHINE_CYBORG_TRASH;

use crate::decision::prompt::catalog::bt15_096::ADD_PICK;
use crate::decision::prompt::catalog::bt15_096::DELAY_GATE;
use crate::decision::prompt::catalog::bt15_096::DELAY_PICK;
use crate::decision::prompt::catalog::bt15_096::TRASH_PICK;

/// A card with the [Machine] or [Cyborg] trait (TRAIT = `base_traits`, NOT attribute).
fn machine_or_cyborg(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt15_096::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt15_096::TRAIT_EXACT_2.matches(&d)
}

fn reveal_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        5,
        RevealRemainder::DeckTop,
        route_revealed,
    ))
}

fn route_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    // ONE window: the mandatory add and the "trash 1 such card" are roles over the
    // same [Machine]/[Cyborg] candidates — a DIFFERENT card for the trash is the window's
    // unconditional cross-role exclusion, and a single candidate drains the trash role to empty
    // (Q2593: 1 candidate ⇒ no trash).
    let mc_offsets = revealed_offsets_where(&reveal, machine_or_cyborg);
    let sets = ctx.pick_roles_from_revealed_prompt(
        &reveal,
        vec![
            RevealRoleSpec {
                label: ADD_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_MACHINE_CYBORG_ADD.clone()),
                    eligible: mc_offsets.clone(),
                    min: 1,
                    max: 1,
                }],
            },
            RevealRoleSpec {
                label: TRASH_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_MACHINE_CYBORG_TRASH.clone()),
                    eligible: mc_offsets,
                    min: 1,
                    max: 1,
                }],
            },
        ],
        &REVEAL_ROLES_WINDOW,
    )?;
    let add = sets.first().cloned().unwrap_or_default();
    let trash = sets.get(1).cloned().unwrap_or_default();
    let to_top_offsets = reveal.iter().map(|card| card.offset).collect();
    let mut ops = Vec::new();
    if !add.is_empty() {
        ops.push(Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: add,
        });
    }
    if !trash.is_empty() {
        ops.push(Op::TrashSelectedRevealed {
            batch: batch.clone(),
            offsets: trash,
        });
    }
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets,
    });
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// In-battle ＜Delay＞: trash this Option, then play 1 Lv.5+ [Machine]/[Cyborg] Digimon from hand at
/// play cost −3.
/// The Lv.5+ [Machine]/[Cyborg] Digimon in hand, as (hand index, card).
fn delay_hand_cands(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().matches(|l| l >= 5)
                    && machine_or_cyborg(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

const DELAY_PLAY_MACHINE_CYBORG_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_self_iid) = ctx.self_iid.clone() else {
            return false;
        };

        // §16-17: trashing this Option is the activation cost (paid once they opt in via the gate).
        // §15-8-4-4-1 / §15-7-5: that cost is the whole declaration test — a hand with no Lv.5+
        // [Machine]/[Cyborg] card is the BENEFIT's candidate set and does not withhold the offer.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-8-3-7: the hand is read after the cost was paid.
            let cands = delay_hand_cands(ctx);
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((index, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &DELAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j))
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index,
                payment: Payment::PrintedCost { discount: 3 }, // "with the play cost reduced by 3"
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT15-096",
    name: "至高のコネクション！！",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Reveal the top 5 cards of your deck. Among them, add 1 card with the [Machine] or [Cyborg] trait to the hand and trash 1 such card. Return the rest to the top of the deck. Then, place this card in the battle area.",
                "【セキュリティ】自分のデッキの上から5枚オープンする。その中の特徴に「マシーン型」/「サイボーグ型」を持つカード1枚を手札に加え、1枚を破棄する。残りはデッキの上に戻す。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方卡組最上面翻開5張卡片。將其中擁有「機械型」/「生化型」特徵的卡片1張加入手牌，1張廢除。其餘卡片放回卡組上面。之後，將此卡片放置在戰鬥區。",
                "【安防】翻开我方卡组最上方的5张卡牌。将其中1张拥有“机械型”/“改造型”特征的卡牌加入手牌，1张拥有“机械型”/“改造型”特征的卡牌丢弃。剩余的卡牌放回到卡组最上方。此后，将此卡牌置于战斗区。",
            ),
        },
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
                "[Main] Reveal the top 5 cards of your deck. Among them, add 1 card with the [Machine] or [Cyborg] trait to the hand and trash 1 such card. Return the rest to the top of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から5枚オープンする。その中の特徴に「マシーン型」/「サイボーグ型」を持つカード1枚を手札に加え、1枚を破棄する。残りはデッキの上に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開5張卡片。將其中擁有「機械型」/「生化型」特徵的卡片1張加入手牌，1張廢除。其餘卡片放回卡組上面。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的5张卡牌。将其中1张拥有“机械型”/“改造型”特征的卡牌加入手牌，1张拥有“机械型”/“改造型”特征的卡牌丢弃。剩余的卡牌放回到卡组最上方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・You may play 1 level 5 or higher Digimon card with the [Machine] or [Cyborg] trait from your hand with the play cost reduced by 3.",
                "【メイン】≪ディレイ≫・自分の手札から、特徴に「マシーン型」/「サイボーグ型」を持つLv.5以上のデジモンカード1枚を支払う登場コスト-3で登場できる。",
                "【主要】《延遲》・從我方手牌中，1張擁有「機械型」/「生化型」特徵Lv.5以上的數碼寶貝卡耗費登場消耗值-3即可登場。",
                "【主要】《延迟》\n・可以从我方的手牌中，以需支付的登场费用-3登场1张拥有“机械型”/“改造型”特征且Lv.5或更高等级的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        // On-use [Main] (Hand): reveal-add-trash + place in battle.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_then_place(ctx),
        }),
        // In-battle ＜Delay＞ [Main] (Top): trash this + discounted Machine/Cyborg play.
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PLAY_MACHINE_CYBORG_STAGES,
            },
        ),
        // [Security]: same reveal-add-trash + place in battle.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_then_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MACHINE: CardDef = CardDef {
        number: "T-MACH",
        name: "マッハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static CYBORG5: CardDef = CardDef {
        number: "T-CY5",
        name: "Cyborgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLACK3: CardDef = CardDef {
        number: "T-B3",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &MACHINE, &CYBORG5, &FILLER, &BLACK3])
    }

    // [Main]: reveal 5 (2 Machine/Cyborg + 3 fillers) → add 1, trash 1, rest to deck top, place in battle.
    #[test]
    fn main_adds_one_trashes_one_rest_to_top_and_places() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-B3")); // black §4-22
        g.players[0].hand = vec!["BT15-096".into()];
        // deck top→bottom: MACHINE, CYBORG5, FILLER, FILLER, FILLER (tail = top).
        g.players[0].deck = vec![
            "T-B3".into(), // unrevealed prefix distinguishes top from bottom routing
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-CY5".into(),
            "T-MACH".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut pick = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ONE merged window: add role takes the first candidate, trash role the next.
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    assert!(e.events().iter().any(|ev| matches!(ev, ClientEvent::Revealed { player: 0, cards } if cards.len() == 5)));
                    pick += 1;
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(
            pick, 1,
            "one merged window covered both the add and the trash"
        );
        let c = e.committed();
        // One Machine/Cyborg added to hand, one trashed.
        let added = c.players[0]
            .hand
            .iter()
            .filter(|x| *x == "T-MACH" || *x == "T-CY5")
            .count();
        let trashed = c.players[0]
            .trash
            .iter()
            .filter(|x| *x == "T-MACH" || *x == "T-CY5")
            .count();
        assert_eq!(added, 1, "1 Machine/Cyborg added to hand");
        assert_eq!(trashed, 1, "1 Machine/Cyborg trashed");
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some(BLACK3.number)
        );
        assert!(!e.events().iter().any(
            |ev| matches!(ev, ClientEvent::Moved { to: Zone::Hand, cards, .. }
            if cards.iter().any(|c| c.as_deref() == Some(CYBORG5.number)))
        ));
        // The 3 fillers returned to the deck top (still in deck, none trashed).
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-FILL").count(),
            3,
            "fillers back on the deck top"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-096")),
            "the Option placed in the battle area"
        );
    }

    // Q2593: with exactly 1 [Machine]/[Cyborg] revealed → add it, trash nothing.
    #[test]
    fn single_candidate_adds_no_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-B3"));
        g.players[0].hand = vec!["BT15-096".into()];
        // only 1 Machine among the top 5.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-MACH".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MACH".to_string()),
            "the sole Machine added to hand (Q2593)"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-MACH").count(),
            0,
            "nothing trashed (Q2593)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-096")),
            "placed in battle"
        );
    }

    // ＜Delay＞: a turn after placement, play a Lv.5+ [Machine]/[Cyborg] from hand with cost −3.
    #[test]
    fn delay_plays_lv5_machine_cyborg_at_discount() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        // The Option sits in battle from a PRIOR turn (lock cleared).
        g.players[0]
            .battle
            .push(inst(1, "BT15-096").with_effect_placement());
        g.players[0].hand = vec!["T-CY5".into()]; // Lv.5 Cyborg, play cost 8 → 5 after −3
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { min, max, .. } => {
                    assert_eq!((min, max), (0, 1));
                    let mut declined = Engine::restore(e.snapshot(), &reg);
                    assert_eq!(
                        declined.answer_choice(Answer::Indices(vec![])),
                        StepResult::Idle
                    );
                    assert!(
                        declined.committed().players[0]
                            .trash
                            .iter()
                            .any(|c| c == CARD.number)
                    );
                    assert!(
                        declined.committed().players[0]
                            .hand
                            .iter()
                            .any(|c| c == CYBORG5.number)
                    );
                    assert!(declined.committed().players[0].battle.is_empty());
                    assert_eq!(declined.committed().memory, 10);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option trashed (＜Delay＞ cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CY5")),
            "the Lv.5 Cyborg played from hand"
        );
        assert_eq!(c.memory, 10 - 5, "play cost 8 reduced by 3 = 5 paid");
    }

    // [Security]: same reveal-add-trash + place in battle.
    #[test]
    fn security_reveals_and_places() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-B3")); // p0 attacker
        g.players[1].security = vec!["BT15-096".into()];
        g.players[1].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-MACH".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MACH".to_string()),
            "[Security] added the Machine to hand"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-096")),
            "[Security] placed the Option in p1's battle area"
        );
    }

    // §15-7-5: the ＜Delay＞ trash cost is payable, so the gate is offered (and the [Main] stays
    // declarable) with no Lv.5+ [Machine]/[Cyborg] in hand. Opting in really trashes the Option, the
    // play half finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_delay_gate_is_offered_with_nothing_to_play() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, "BT15-096").with_effect_placement());
        g.players[0].hand = vec!["T-FILL".into()]; // no Lv.5+ [Machine]/[Cyborg] to play
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "the [Main] stays declarable — only the trash cost decides"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost really was paid — the Option left the battle area"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "nothing was played from hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
