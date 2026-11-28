//! BT7-078 AncientSphinxmon（エンシェントスフィンクモン） — Purple Digimon, Lv.6, DP 13000, play cost 13, Mega,
//! [Ancient Mythical Beast][Ten Warriors], Virus.
//! Digivolve: Purple Lv.5: Cost 5.
//! Effect: [When Digivolving] You may delete 1 of your Digimon with [Ten Warriors] or [Hybrid] in its
//!         traits to delete 1 of your opponent's Digimon whose level is less than or equal to the
//!         deleted Digimon's level.
//!         [On Deletion] You may play 1 purple level 4 or lower card with [Hybrid] in its traits from
//!         your hand without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1642, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_078::FOE_PICK;
use crate::decision::prompt::catalog::bt7_078::ON_DEL_GATE;
use crate::decision::prompt::catalog::bt7_078::SACRIFICE_GATE;
use crate::decision::prompt::catalog::bt7_078::SACRIFICE_PICK;

/// "1 of your Digimon with [Ten Warriors] or [Hybrid] in its traits" (BOTH are trait strings).
fn ten_warriors_or_hybrid_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt7_078::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt7_078::TRAIT_EXACT_2.matches(&d)
}

/// "1 purple level 4 or lower card with [Hybrid] in its traits".
fn purple_hybrid_le4(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Purple)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt7_078::TRAIT_EXACT_2.matches(&d)
}

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SACRIFICE_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| {
            ctx.all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    top_card_def(ctx.game, ctx.registry, iid)
                        .is_some_and(|d| ten_warriors_or_hybrid_trait(&d))
                })
                .collect()
        },
        prompt: &SACRIFICE_PICK,
        read: Some(DeletedFactKind::Level),
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let applied = paid.applied();
        let Some(sacrifice) = applied.deleted_iids().next() else {
            return Ok(Outcome::Nothing);
        };
        let cap = applied.deleted_level(sacrifice);

        // "delete 1 of your opponent's Digimon whose level is ≤ the deleted Digimon's level."
        // Ruling 57 invariant A: no level on the sacrifice ⇒ no bound ⇒ nothing qualifies.

        if !cap.exists() {
            return Ok(Outcome::Nothing);
        };
        let Some(victim) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(cap), false, &FOE_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
    }),
});

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], purple_hybrid_le4, &ON_DEL_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT7-078",
    name: "エンシェントスフィンクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 5,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_MYTHICAL_BEAST,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may delete 1 of your Digimon with [Ten Warriors] or [Hybrid] in its traits to delete 1 of your opponent's Digimon whose level is less than or equal to the deleted Digimon's level.",
                "【進化時】特徴に「十闘士」か「ハイブリッド体」を持つ自分のデジモン1体を消滅させることで、消滅したデジモンのLv.以下の相手のデジモン1体を消滅させる。",
                "【進化時】消滅我方1隻擁有「十鬥士」或「混合體」特徵的數碼寶貝，並消滅對方1隻低於已消滅數碼寶貝Lv.的數碼寶貝。",
                "【进化时】可消灭我方1只拥有“十斗士”或“混合体”特征的数码宝贝，并消灭对方1只等级不高于被消灭数码宝贝Lv.的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 purple level 4 or lower card with [Hybrid] in its traits from your hand without paying its memory cost.",
                "【消滅時】自分の手札から、特徴に「ハイブリッド体」を持つ紫のLv.4以下のカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張擁有「混合體」特徵的紫色Lv.4以下卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“混合体”特征的等级不高于Lv.4的紫色数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Basefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::TEN_WARRIORS], // a [Ten Warriors] Lv.5 source (so it stays a sacrifice candidate)
        ..CardDef::EMPTY
    };
    // A purple Lv.4 [Hybrid]-trait Digimon (the [On Deletion] play target).
    static HYB4: CardDef = CardDef {
        number: "T-H4",
        name: "Hybridfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        attribute: Attribute::Unknown,
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE7: CardDef = CardDef {
        number: "T-F7",
        name: "Foesevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g
    }

    // Q1642: delete AncientSphinxmon ITSELF (a Lv.6 [Ten Warriors]) to delete an opponent Lv.≤6
    // Digimon (the Lv.5 foe is in range; the Lv.7 foe is not).
    #[test]
    fn delete_self_to_delete_le6_foe() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FOE5, &FOE7]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-B5"])); // Lv.5 [Ten Warriors] source
        g.players[0].hand = vec!["BT7-078".into()];
        g.players[0].deck = vec!["T-B5".into()]; // §8-1-3 draw
        g.players[1].battle.push(on_field(10, &["T-F5"])); // Lv.5 — deletable (≤ Lv.6)
        g.players[1].battle.push(on_field(11, &["T-F7"])); // Lv.7 — out of range
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut sac_gate_done = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!sac_gate_done) {
                sac_gate_done = true;
            }
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo if !sac_gate_done => {
                    sac_gate_done = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the sacrifice
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    // the sacrifice pick — AncientSphinxmon is now iid 1 (digivolved onto the source)
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&11),
                        "the Lv.7 foe is out of the ≤Lv.6 scope"
                    );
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
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "AncientSphinxmon sacrificed itself"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.5 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.7 foe survives"
        );
    }

    // [On Deletion]: play a purple Lv.4 [Hybrid] from hand for free.
    #[test]
    fn on_deletion_plays_purple_hybrid_le4() {
        let reg = Registry::new(vec![&CARD, &HYB4, &SELFDEL]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["BT7-078"]));
        g.players[0].battle.push(on_field(2, &["T-SDEL"])); // the [Main] that deletes AncientSphinxmon
        g.players[0].hand = vec!["T-H4".into()]; // the purple Lv.4 [Hybrid] to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut gate_done = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!gate_done) {
                gate_done = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // delete AncientSphinxmon
                }
                DecisionKind::YesNo if !gate_done => {
                    gate_done = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the [On Deletion] play
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top() == Some(&"T-H4".to_string())),
            "the purple Lv.4 [Hybrid] entered the battle area from the hand"
        );
    }

    // A [Main] Digimon whose effect deletes the controller's AncientSphinxmon (to fire its
    // [On Deletion] via the real delete path).
    static SELFDEL: CardDef = CardDef {
        number: "T-SDEL",
        name: "Selfdelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let cands = ctx.all_digimons(crate::FilterData::your_digimon().matches_name(
                        const {
                            &crate::NameRef::test_contains("エンシェントスフィンクモン")
                        },
                    ));
                    match cands.first() {
                        Some(iid) => {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                iid: iid.clone(),
                            }]))
                        }
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // §15-7-5 (ruling 99): with a sacrifice available the gate is offered even when the opponent has
    // no Digimon at all. Opting in really deletes the sacrifice, the delete half finds nothing, and
    // no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_sacrifice_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FOE5]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-B5"]));
        g.players[0].hand = vec!["BT7-078".into()];
        g.players[0].deck = vec!["T-B5".into()];
        // the opponent's board is empty
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.intent == PickIntent::MayActivate)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo if d.prompt.intent == PickIntent::MayActivate => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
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
            "the cost really was paid — the sacrifice left the field"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
