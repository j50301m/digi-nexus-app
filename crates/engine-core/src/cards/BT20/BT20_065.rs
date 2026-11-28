//! BT20-065 Wormmon（ワームモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 /
//!   digivolve Purple,Red 0 from Lv.2 / Rookie / Free / [Larva].
//! [Effect]
//!   [On Play] By trashing 1 card in your hand, give 1 of your opponent's Digimon "[On Deletion] Lose
//!     1 memory." until the end of their turn.
//! [Inherited]
//!   ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_065::COST_GATE;
use crate::decision::prompt::catalog::bt20_065::COST_PICK;
use crate::decision::prompt::catalog::bt20_065::GRANT_PICK;

static ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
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
            let mut ops: Vec<Op> = Vec::new();
            // The benefit: grant 1 opponent Digimon the [On Deletion] body (mandatory pick — a target exists).
            if let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)?
            {
                ops.push(Op::GrantEffect {
                    targets: vec![target],
                    source: "BT20-065".to_string(),
                    effect_idx: 1, // the granted [On Deletion] body below
                    expires: until_their_turn_end(ctx),
                });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// effect[1] GRANTED `When::OnDeletion`: "Lose 1 memory." The grant runs with `controller` =
/// the recipient's owner (the opponent), so the opponent loses the memory.
fn granted_on_deletion_lose_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-065",
    name: "ワームモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR-lines (NOT &[Purple, Red]).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LARVA],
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
                "[On Play] By trashing 1 card in your hand, give 1 of your opponent's Digimon \"[On Deletion] Lose 1 memory.\" until the end of their turn.",
                "【登場時】自分の手札1枚を破棄することで、相手のターン終了まで、相手のデジモン1体に「【消滅時】メモリー-1。」の効果を与える。",
                "【登場時】廢除我方手牌1張，在對方回合結束前，造成對方1隻數碼寶貝「【消滅時】記憶體-1。」的效果。",
                "【登场时】可丢弃我方的1张手牌，直到对方的回合结束为止，给与对方的1只数码宝贝“【消灭时】内存值-1。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Lose 1 memory.",
                "【消滅時】メモリー-1。",
                "【消滅時】記憶體-1。",
                "【消灭时】内存值-1。",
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
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion_lose_memory(ctx),
            },
        ),
    ],
    // inherited ＜Retaliation＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn attribute_is_free() {
        assert_eq!(
            CARD.attribute.as_trait(),
            ["フリー"],
            "[Free] is the ATTRIBUTE (relevant for ID DNA)"
        );
    }

    // [On Play]: pay the trash cost → grant an opponent Digimon the [On Deletion] body.
    #[test]
    fn on_play_pays_cost_and_grants() {
        let reg = Registry::new(vec![&CARD, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-065".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the optional cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash filler
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the filler was trashed as cost"
        );
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            foe.installed()
                .iter()
                .any(|i| i.source == "BT20-065" && i.effect_idx == 1),
            "the opponent Digimon got the granted [On Deletion] body"
        );
    }

    // §15-7-4: decline the optional cost → no trash, no grant (revert-proof for the gate).
    #[test]
    fn decline_cost_does_nothing() {
        let reg = Registry::new(vec![&CARD, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-065".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the optional cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "declined → filler kept"
        );
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            !foe.installed().iter().any(|i| i.source == "BT20-065"),
            "declined → no grant"
        );
    }

    // §15-7-5: with no opponent Digimon to receive the grant the gate is still offered, and saying
    // yes really trashes the hand card.
    #[test]
    fn the_cost_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-065".into(), "T-FILL".into()];
        // p1 has no Digimon at all — the grant has no recipient.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the trash gate was offered with an empty benefit");
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // effect[1]: the granted opponent Digimon, when deleted, makes its OWNER (the opponent) lose 1 memory.
    #[test]
    fn granted_on_deletion_opponent_loses_memory() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        let mut foe = inst(10, &["T-FOE"]);
        foe.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT20-065".into(),
            effect_idx: 1,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(foe);
        // A stand-in [Main] that deletes iid 10.
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(10),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE, &DELETER]);
        g.players[0].battle.push(inst(1, &["T-DEL"]));
        let before = crate::memory_from(&g, 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the granted Digimon was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 1) - before,
            -1,
            "the opponent lost 1 memory on deletion"
        );
    }

    // inherited ＜Retaliation＞: a buried Wormmon grants ＜Retaliation＞ to its carrier.
    #[test]
    fn inherited_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-065", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "carrier gains inherited ＜Retaliation＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
