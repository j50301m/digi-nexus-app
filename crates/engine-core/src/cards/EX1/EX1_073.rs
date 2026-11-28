//! EX1-073 Machinedramon（ムゲンドラモン） — Digimon / Black / Lv.6 / DP 11000 / play 12 /
//!   digivolve Black/Red 3 from Lv.5 / Mega / Virus / [Machine].
//! [Effect]
//!   [On Play] You may place up to 5 level 5 red and/or black cards with [Cyborg] in their traits and
//!     different card numbers from your hand and/or trash in this Digimon's digivolution cards to gain
//!     1 memory for each card placed.
//!   [All Turns] This Digimon's DP can't be reduced.
//!   [All Turns] When this Digimon would be deleted, you may prevent it by trashing 2 level 5 Digimon
//!     cards in this Digimon's digivolution cards.
//! [Inherited] (none)
//! [Security] (none)
//!
//! Q&A references: Q3267, Q3268, Q6030.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_073::ON_PLAY_PICK;
use crate::decision::prompt::catalog::ex1_073::PREVENT_GATE;
use crate::decision::prompt::catalog::ex1_073::PREVENT_PICK;

/// Q3267: a LEVEL-5 RED-or-BLACK Digimon card with [Cyborg] in its traits (off-field zones read the
/// printed `def.colors`; the [Cyborg] read is A7-trait-aware via `base_traits`).
fn cyborg_lv5_red_or_black(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(5)
        && d.printed_colors()
            .iter()
            .any(|c| matches!(c, Color::Red | Color::Black))
        && crate::card_query::catalog::ex1_073::TRAIT_EXACT_1.matches(&d)
}

static PLACE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: true,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: cyborg_lv5_red_or_black,
        count: CostCardCount::UpTo(5),
        pick: CostMixedCardPick::Together(&ON_PLAY_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: input.paid().unwrap().applied().count(0) as i32,
        }]))
    }),
});
/// `[All Turns]` `When::WouldBeDeleted` (§15-8-5 immediate): "you may prevent it by trashing 2 level 5
/// Digimon cards in this Digimon's digivolution cards." No cause gate (any deletion). Q6030 per-
/// deletion is engine-native (the delete choke polls this per `Op::Delete`).
static WOULD_BE_DELETED_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // `When::WouldBeDeleted` is subject-keyed (the deleted instance), so iid == host; guard anyway.
        if iid != host {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
            hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
            accept: Some(|d| {
                d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(5)
            }),
            count: CostCardCount::Exact(2),
            prompt: &PREVENT_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX1-073",
    name: "ムゲンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    // "Black/Red Lv.5 cost 3" = §4-24 colour OR → two single-colour Lv.5 lines.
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may place up to 5 level 5 red and/or black cards with [Cyborg] in their traits and different card numbers from your hand and/or trash in this Digimon's digivolution cards to gain 1 memory for each card placed.",
                "【登場時】自分の手札かトラッシュから、特徴に「サイボーグ型」を持つ赤か黒のLv.5のカードナンバーの異なる5枚までをこのデジモンの進化元に置くことで、置いた1枚ごとにメモリー+1。",
                "【登場時】從我方的手牌或廢卡區中，將至多5張不同卡片編號擁有「生化型」特徴的紅色或黑色Lv.5數碼寶貝卡放置在此數碼寶貝的進化元，每放置1張記憶體+1。",
                "【登场时】可从我方的手牌或废弃区中，将最多5张卡牌编号不同且拥有“改造型”特征的红色或黑色的Lv.5卡牌置于此数码宝贝的进化源，每放置1张内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted, you may prevent it by trashing 2 level 5 Digimon cards in this Digimon's digivolution cards.",
                "【お互いのターン】このデジモンが消滅するとき、このデジモンの進化元のLv.5のデジモンカード2枚を破棄することで、このデジモンは消滅しない。",
                "【雙方回合】此數碼寶貝將消滅時，廢除2張此數碼寶貝Lv.5的進化元數碼寶貝卡，則此數碼寶貝不會消滅。",
                "【双方的回合】当此数码宝贝将要被消灭时，可丢弃此数码宝贝进化源中的2张Lv.5数码宝贝卡牌，并使此数码宝贝不会被消灭。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "upper-passive",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon's DP can't be reduced.",
                "【お互いのターン】このデジモンのDPはマイナスされない。",
                "【雙方回合】此數碼寶貝的DP值不會減少。",
                "【双方的回合】此数码宝贝的DP不会减少。",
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
                stages: &PLACE,
            },
        ),
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_BE_DELETED_PREVENT_STAGES,
            },
        ),
    ],
    // [All Turns] This Digimon's DP can't be reduced (§15-1-3 prohibiting, continuous self-grant).
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Immune(Immunity::DpReduction)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Lv.5 [Cyborg] Digimon: one black, one red — both qualify.
    static CYB5_BLACK: CardDef = CardDef {
        number: "T-C5B",
        name: "Cyborg5Black",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static CYB5_RED: CardDef = CardDef {
        number: "T-C5R",
        name: "Cyborg5Red",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // Non-qualifying: right level/colour but no [Cyborg]; and a Lv.4 [Cyborg].
    static PLAIN5: CardDef = CardDef {
        number: "T-P5",
        name: "Plain5",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A generic Lv.5 Digimon for the digivolution-cost / would-be-deleted tests.
    static U5A: CardDef = CardDef {
        number: "T-U5A",
        name: "Under5A",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static U5B: CardDef = CardDef {
        number: "T-U5B",
        name: "Under5B",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A tiny activator whose [Main] deletes iid 1 (stand-in for a deletion effect, Cause::Effect).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // [On Play]: place a Lv.5 [Cyborg] from HAND and another from TRASH under Machinedramon; gain +2
    // memory (1 per placed card); the placed cards leave their zones.
    #[test]
    fn on_play_places_from_hand_and_trash_gains_memory() {
        let reg = Registry::new(vec![&CARD, &CYB5_BLACK, &CYB5_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 15;
        g.next_iid = 50;
        // Play Machinedramon from hand (idx 0); T-C5B stays in hand, T-C5R sits in trash.
        g.players[0].hand = vec!["EX1-073".into(), "T-C5B".into()];
        g.players[0].trash = vec!["T-C5R".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Candidates are [hand T-C5B (pos0), trash T-C5R (pos1)] — pick both.
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseMaterials { .. } => {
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
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX1-073"))
            .expect("Machinedramon played");
        assert!(
            host.stack().contains(&"T-C5B".to_string())
                && host.stack().contains(&"T-C5R".to_string()),
            "both Lv.5 [Cyborg] cards were placed as digivolution cards"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-C5B".to_string()),
            "the hand card left the hand"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-C5R".to_string()),
            "the trash card left the trash"
        );
        // Play cost 12 (15 → 3) then +2 memory for the 2 placed cards → 5.
        assert_eq!(c.memory, 5, "gained 1 memory per placed card (2 total)");
    }

    // [On Play] "different card numbers": picking two copies of the SAME card number places only ONE
    // (the duplicate is dropped) and grants only +1 memory.
    #[test]
    fn on_play_distinct_card_numbers_only() {
        let reg = Registry::new(vec![&CARD, &CYB5_BLACK, &PLAIN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 15;
        g.next_iid = 50;
        // Two copies of T-C5B (same number) + a non-[Cyborg] Lv.5 (never a candidate).
        g.players[0].hand = vec![
            "EX1-073".into(),
            "T-C5B".into(),
            "T-C5B".into(),
            "T-P5".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Candidates are the two T-C5B copies (pos0, pos1); T-P5 is filtered out. Pick both.
                DecisionKind::ChooseCards { options, .. }
                | DecisionKind::ChooseMaterials { options, .. } => {
                    assert_eq!(
                        options.len(),
                        2,
                        "only the two [Cyborg] copies are candidates (T-P5 excluded)"
                    );
                    let snapshot = serde_json::to_value(e.snapshot()).unwrap();
                    assert_eq!(
                        e.answer_choice(Answer::Indices(vec![0, 1])),
                        StepResult::AwaitDecision
                    );
                    assert_eq!(serde_json::to_value(e.snapshot()).unwrap(), snapshot);
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX1-073"))
            .expect("Machinedramon played");
        let placed = host
            .stack()
            .iter()
            .filter(|c| c.as_str() == "T-C5B")
            .count();
        assert_eq!(placed, 1, "only ONE T-C5B placed (different card numbers)");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-C5B".to_string()),
            "the duplicate stayed in hand"
        );
        // Play cost 12 (15 → 3) then +1 memory (only 1 distinct card placed) → 4.
        assert_eq!(c.memory, 4, "only 1 memory gained (1 distinct card placed)");
    }

    // [All Turns] DP can't be reduced: the continuous self-grant contributes the DpReduction immunity.
    #[test]
    fn dp_reduction_immunity_is_granted() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-073"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DpReduction)),
            "Machinedramon carries Immunity::DpReduction ([All Turns] DP can't be reduced)"
        );
    }

    // [All Turns] would-be-deleted prevent: with 2 Lv.5 Digimon digivolution cards, an EFFECT deletion
    // of Machinedramon is prevented by trashing the 2 under-cards (proves the no-cause-gate / all-
    // deletions path via a Cause::Effect deletion).
    #[test]
    fn would_be_deleted_prevented_by_trashing_two_lv5() {
        let reg = Registry::new(vec![&CARD, &U5A, &U5B, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        // Machinedramon (iid 1) over 2 Lv.5 under-cards; a DELETER (iid 2) whose [Main] deletes iid 1.
        g.players[0]
            .battle
            .push(inst(1, &["T-U5A", "T-U5B", "EX1-073"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Machinedramon survived");
        assert_eq!(
            host.stack(),
            &["EX1-073".to_string()],
            "the 2 Lv.5 digivolution cards were trashed as the prevent cost"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-U5A".to_string())
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-U5B".to_string())
        );
    }

    // Q3268 decline: answering "no" to the gate does not prevent — Machinedramon is deleted.
    #[test]
    fn would_be_deleted_declined_is_not_prevented() {
        let reg = Registry::new(vec![&CARD, &U5A, &U5B, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-U5A", "T-U5B", "EX1-073"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "declining the prevent → Machinedramon is deleted"
        );
    }

    // Only 1 Lv.5 digivolution card → the cost can't be met, so the gate isn't offered and the
    // deletion goes through.
    #[test]
    fn would_be_deleted_one_lv5_cannot_prevent() {
        let reg = Registry::new(vec![&CARD, &U5A, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-U5A", "EX1-073"])); // only 1 Lv.5 under-card
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::YesNo | DecisionKind::Confirm
            ) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !saw_gate,
            "no 2-card Lv.5 pair → the prevent gate is never offered"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Machinedramon is deleted"
        );
    }

    // §15-7-2 / Q2006 + Q2002: the controller also has a BT10-084 Tactimon with NO
    // digivolution cards. On the opponent's turn it may take the trash instead, and a redirect onto a
    // bare stack "still resolves, trashing nothing" (Q2002) — so none of the cards the cost asked for
    // are removed, the "by trashing" condition is unmet, and the leave happens after all.
    #[test]
    fn a_tactimon_redirect_onto_a_bare_stack_leaves_the_cost_unmet() {
        let reg = Registry::new(vec![
            &CARD,
            &U5A,
            &U5B,
            &DELETER,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = Game::new();
        // The box is cause-unqualified, but Tactimon's redirect is [Opponent's Turn] — so here the
        // deleter belongs to p1 and it is p1's turn.
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-U5A", "T-U5B", "EX1-073"]));
        g.players[0].battle.push(inst(3, &["BT10-084"])); // bare Tactimon
        g.players[1].battle.push(inst(2, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 25, "the decision loop terminated");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: the redirect trashed 0 of 2 ⇒ the cost is unmet ⇒ Machinedramon was deleted"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .map(|i| i.stack().len()),
            Some(1),
            "Tactimon had nothing to give"
        );
    }

    // §15-7-3: both chosen cards must land before the per-card memory benefit.

    #[test]
    fn memory_requires_every_selected_card_to_land() {
        let reg = Registry::new(vec![&CARD, &CYB5_BLACK, &CYB5_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX1-073"]));
        g.players[0].hand = vec!["T-C5B".into()];
        g.players[0].trash = vec!["T-C5R".into()];
        let answers = [Answer::Indices(vec![0, 1])];
        for complete in [false, true] {
            let ctx = Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("EX1-073".into()),
                0,
                crate::LiveEvent::InvokedOnPlay { iid: 1 },
                When::OnPlay,
                None,
                None,
                None,
                &answers,
                0,
            );
            let ctx = ctx.test_activation();
            let crate::OutcomeData::PaidSequence(crate::PaidContinuationData {
                cost: ops,
                then,
                ..
            }) = CARD.effects[0].test_run(&ctx).expect("no pause")
            else {
                panic!("expected the two-step place-then-gain shape");
            };
            assert!(
                matches!(ops.as_slice(), [crate::OpData::Simultaneous(crate::SimultaneousData::PlaceCardsUnder { cards, .. })] if cards.len() == 2)
            );

            let outcome = then(
                &ctx,
                &crate::AppliedData::test_from_reports(vec![crate::OpReportData::simultaneous(
                    vec![
                        crate::OpReportData::Took,
                        if complete {
                            crate::OpReportData::Took
                        } else {
                            crate::OpReportData::Failed
                        },
                    ],
                )]),
            )
            .expect("no pause");
            if complete {
                assert!(
                    matches!(outcome, crate::OutcomeData::Sequence(ref ops) if matches!(ops.as_slice(), [crate::OpData::GainMemory { player: 0, delta: 2 }])),
                    "complete placement: {outcome:?}"
                );
            } else {
                assert!(
                    matches!(outcome, crate::OutcomeData::Nothing),
                    "incomplete placement: {outcome:?}"
                );
            }
        }
    }
}
