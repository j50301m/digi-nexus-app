//! BT18-013 Deltamon（デルタモン） — Digimon / Red·Purple / Lv.4 / DP 5000 / play 5 / Champion / Virus / [Composite].
//! Digivolve: Red/Purple Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] [Gazimon]/[Gizamon]: Cost 2
//!         ＜Raid＞
//!         [On Play] [When Digivolving] By trashing 1 card in your hand, return 1 card with the
//!         [Composite] or [Wicked God] trait from your trash to the hand.
//! Inherited: ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!            battled.)
//! Security: (none)
//!
//! Q&A references: Q3663.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_013::COST_GATE;
use crate::decision::prompt::catalog::bt18_013::COST_TRASH;
use crate::decision::prompt::catalog::bt18_013::RETURN_PICK;

/// "1 card with the [Composite] or [Wicked God] trait" — any card type, read off the printed `&CardDef`.
fn composite_or_wicked_god(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt18_013::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt18_013::TRAIT_EXACT_2.matches(&d)
}

static COST_THEN_RETURN_STAGES: EffectStage = EffectStage::If {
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
            prompt: &COST_TRASH,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-8-3-7 / Q3663: the return is chosen from the trash the cost left behind, so the
            // card just trashed as the cost is itself a candidate.
            let matching: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(composite_or_wicked_god))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if matching.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let options: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(return_idx, _)) = ctx
                .pick_from_cards_prompt(options, 1, 1, &RETURN_PICK)?
                .first()
                .and_then(|&pos| matching.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![return_idx],
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT18-013",
    name: "デルタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // "Red/Purple Lv.3: Cost 3" = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Gazimon]/[Gizamon]: Cost 2 = TWO name_exact OR lines.
        DigivolveReq {
            cost: 2,
            name_exact: Some("ガジモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 2,
            name_exact: Some("ギザモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE],
    properties: &[Property::Raid],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] By trashing 1 card in your hand, return 1 card with the [Composite] or [Wicked God] trait from your trash to the hand.",
            "【登場時】【進化時】自分の手札1枚を破棄することで、自分のトラッシュから、特徴に「合成型」/「邪神型」を持つカード1枚を手札に戻す。",
            "【登場時】【進化時】廢除我方手牌1張，從我方廢卡區中，將1張擁有「合成型」/「邪神型」特徵的卡片放回手牌。",
            "【登场时】【进化时】可丢弃我方的1张手牌，并从我方的废弃区中，将1张拥有“合成型”/“邪神型”特征的卡牌放回到手牌中。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &COST_THEN_RETURN_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &COST_THEN_RETURN_STAGES,
            },
        ),
    ],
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
    use crate::sim::Reader;

    static GAZIMON: CardDef = CardDef {
        number: "T-GAZ",
        name: "ガジモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GIZAMON: CardDef = CardDef {
        number: "T-GIZ",
        name: "ギザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER3: CardDef = CardDef {
        number: "T-O3",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // off-colour, non-matching name → neither line
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static COMPOSITE_TRASH: CardDef = CardDef {
        number: "T-COMP",
        name: "Compositemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::COMPOSITE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Raid＞ printed.
    #[test]
    fn prints_raid() {
        assert!(CARD.properties.contains(&Property::Raid));
    }

    // Named [Gazimon]/[Gizamon] OR lines (cost 2): legal from either; illegal from a non-matching Lv.3.
    #[test]
    fn named_gazimon_gizamon_lines() {
        let reg = Registry::new(vec![&CARD, &GAZIMON, &GIZAMON, &OTHER3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-GAZ"]));
        g.players[0].battle.push(inst(2, &["T-GIZ"]));
        g.players[0].battle.push(inst(3, &["T-O3"]));
        g.players[0].hand = vec!["BT18-013".into()];
        let reader = Reader::new(&g, &reg);
        assert!(reader.can_digivolve(0, 0, 1), "from [Gazimon] = legal");
        assert!(reader.can_digivolve(0, 0, 2), "from [Gizamon] = legal");
        assert!(
            !reader.can_digivolve(0, 0, 3),
            "from a non-matching Lv.3 = illegal"
        );
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_trash_then_return_composite() {
        let reg = Registry::new(vec![&CARD, &COMPOSITE_TRASH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-013".into(), "T-F".into()]; // a spare card to trash
        g.players[0].trash = vec!["T-COMP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
            c.players[0].hand.iter().any(|x| x == "T-COMP"),
            "[Composite] returned from trash to hand"
        );
    }

    // [When Digivolving]: by trashing 1 hand card, return a [Composite] card from the trash to the hand.
    #[test]
    fn when_digivolving_trash_then_return_composite() {
        let reg = Registry::new(vec![&CARD, &GAZIMON, &COMPOSITE_TRASH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GAZ"])); // a [Gazimon] source (named line cost 2)
        g.players[0].hand = vec!["BT18-013".into(), "T-F".into()]; // a spare card to trash
        g.players[0].deck = vec!["T-F".into(); 3]; // §8-1-3 draw
        g.players[0].trash = vec!["T-COMP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The digivolve cost choice ([Gazimon] cost-2 line vs a colour cost-3 line) — pick
                // the cheaper named line (label "2").
                DecisionKind::ChooseMode { labels, .. } => {
                    let pick = labels.iter().position(|l| l.en == "2").unwrap_or(0);
                    e.answer_choice(Answer::Number(pick as i32))
                }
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
            c.players[0].hand.iter().any(|x| x == "T-COMP"),
            "[Composite] returned from trash to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-COMP"),
            "left the trash"
        );
    }

    // §15-7-5: an empty benefit (nothing with the trait anywhere in the trash) does not withhold
    // the cost's gate — the trash is still paid and no "processing condition unmet" is reported.
    #[test]
    fn the_trash_gate_is_offered_with_no_eligible_return() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-013".into(), "T-F".into()];
        // Empty trash, and the card paid as the cost carries neither trait → the benefit finds nothing.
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the cost gate was still offered");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-F"),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // Inherited ＜Retaliation＞ granted to the carrier while Deltamon is a digivolution card.
    #[test]
    fn inherited_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &COMPOSITE_TRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-013", "T-COMP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
