//! EX4-023 Agumon Expert（アグモン博士） — Digimon / Yellow / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine /
//!   [Dinosaur]. Digivolve: Yellow 0 from Lv.2.
//! [Effect]
//!   [Opponent's Turn] [Once Per Turn] When an opponent plays a Digimon, by revealing 1 card of the
//!     same level in your hand, place that card on top of your security stack face down.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3463 — place the originally revealed hand card, not the opponent's played Digimon.
//! Q3464 — Kongou allows the reveal cost, but prevents the security placement; the revealed card
//!   is then trashed BY RULE. Q3465 — a card without a level never matches another level-less card.
//! Source: https://digimoncard.com/rule/?card_no=EX4-023
//!
//! The optional public reveal is paid before routing its actual held card to security. Declining
//! discloses nothing. Once per turn; only an opponent's Digimon played on their turn qualifies.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_023::REVEAL_GATE;
use crate::decision::prompt::catalog::ex4_023::REVEAL_PICK;

static ON_OPPONENT_PLAYS_DIGIMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() != ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&REVEAL_GATE),
        payment: CostPlan::One(CostPart::RevealHand {
            accept: |ctx, d| {
                d.printed_level().matches(|level| {
                    ctx.event
                        .digimon_plays()
                        .filter(|play| play.player != ctx.controller)
                        .any(|play| {
                            top_card_def(ctx.game, ctx.registry, play.iid.clone())
                                .map_or(CardNumber::ABSENT, |d| d.effective_level())
                                == level
                        })
                })
            },
            then: CostRevealAction::Hold,
            prompt: &REVEAL_PICK,
        }),
        benefit: &EffectStage::Process(|_ctx, input| {
            let Some(paid) = input.paid() else {
                return Ok(Outcome::Nothing);
            };
            let applied = paid.applied();
            let Some(card) = applied.revealed_hand_card(0) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlaceRevealedHandOnSecurity {
                card,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX4-023",
    name: "アグモン博士",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Opponent's Turn][Once Per Turn]",
            "【相手のターン】[ターンに1回]",
            "【對方回合】［每回合1次］",
            "【对方的回合】［每回合1次］",
        )),
        text: PromptText::new(
            "[Opponent's Turn][Once Per Turn] When an opponent plays a Digimon, by revealing 1 card of the same level in your hand, place that card on top of your security stack face down.",
            "【相手のターン】[ターンに1回]相手のデジモンが登場したとき、自分の手札から、そのデジモンと同じLv.のカード1枚をオープンすることで、そのカードをセキュリティの上に裏向きで置く。",
            "【對方回合】［每回合1次］對方的數碼寶貝登場時，從我方手牌中，公開1張與該數碼寶貝相同Lv.的卡片，並將該卡片背面朝上放置在安全區上。",
            "【对方的回合】［每回合1次］当对方的数码宝贝登场时，可从我方手牌中翻开1张与该数码宝贝Lv.相同的卡牌，并将该卡牌正面朝下置于安防区的最上方。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenPlayed,
        StagedEffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &ON_OPPONENT_PLAYS_DIGIMON_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static HAND3: CardDef = CardDef {
        number: "T-HAND3",
        name: "Hand3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HAND4: CardDef = CardDef {
        number: "T-HAND4",
        name: "Hand4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn][OPT]: the opponent plays a Lv.3 Digimon → reveal a Lv.3 hand card and place
    // it face down on top of your security (Q3463 = the revealed hand card).
    #[test]
    fn reveals_same_level_and_places_on_security() {
        let reg = Registry::new(vec![&CARD, &OPP3, &HAND3, &HAND4]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // p1's side (their turn)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-023"])); // Agumon Expert (p0)
        g.players[0].hand = vec!["T-HAND3".into(), "T-HAND4".into()]; // a Lv.3 + a Lv.4
        let sec_before = g.players[0].security.len();
        g.players[1].hand = vec!["T-OPP3".into()]; // p1 plays a Lv.3 Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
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
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&REVEAL_GATE)))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Lv.3
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let reveal = e
            .events()
            .iter()
            .position(|event| {
                matches!(event,
                    ClientEvent::Revealed { player: 0, cards } if cards == &["T-HAND3"]
                )
            })
            .expect("public reveal of the selected hand card");
        let landing = e.events().iter().position(|event| matches!(event,
            ClientEvent::Moved { player: 0, from: Zone::Hand, to: Zone::Security, cards, .. }
                if cards == &[Some("T-HAND3".into())]
        )).expect("the same revealed card lands in security");
        assert!(reveal < landing);
        let c = e.committed();
        assert_eq!(c.players[0].security.last().unwrap().card, "T-HAND3");
        assert!(!c.players[0].security.last().unwrap().faceup);
        assert_eq!(
            c.players[1].battle.last().unwrap().stack_top().unwrap(),
            "T-OPP3"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "the revealed Lv.3 hand card was placed on top of security"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HAND3".to_string()),
            "the Lv.3 card left the hand"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HAND4".to_string()),
            "the non-matching Lv.4 card stays in hand"
        );
    }

    // No same-level card in hand → the effect is not usable (nothing added to security).
    #[test]
    fn no_matching_level_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP3, &HAND4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-023"]));
        g.players[0].hand = vec!["T-HAND4".into()]; // only a Lv.4 (played is Lv.3)
        g.players[1].hand = vec!["T-OPP3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0].security.is_empty(),
            "no same-level card → no placement"
        );
    }

    // Synthetic observer: a rule discard must never masquerade as hand trash by an effect.
    static TRASH_OBSERVER: CardDef = CardDef {
        number: "T-EX4-023-OBSERVER",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        effects: &[Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn reveal_game() -> Game {
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = -8;
        game.next_iid = 30;
        game.players[0].battle.push(inst(1, &["EX4-023"]));
        game.players[0]
            .battle
            .push(inst(2, &[TRASH_OBSERVER.number]));
        game.players[0].hand = vec!["T-HAND3".into(), "T-HAND4".into()];
        game.players[1].hand = vec!["T-OPP3".into()];
        game
    }

    fn finish_reveal(engine: &mut Engine<'_>, mut result: StepResult, accept: bool) -> usize {
        let mut gates = 0;
        for _ in 0..15 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().expect("decision");
            let answer = match decision.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(decision.prompt.label.as_ref(), Some(REVEAL_GATE.text()));
                    gates += 1;
                    Answer::Bool(accept)
                }
                DecisionKind::ChooseCards { .. } => {
                    gates += 1;
                    assert_eq!(
                        decision.prompt.processing_label.as_ref(),
                        Some(REVEAL_GATE.text())
                    );
                    assert_eq!(decision.prompt.label.as_ref(), Some(REVEAL_PICK.text()));
                    if accept {
                        Answer::Indices(vec![0])
                    } else {
                        Answer::Bool(false)
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected decision: {other:?}"),
            };
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        gates
    }

    #[test]
    fn kongou_reveal_is_paid_but_unplaced_card_is_trashed_by_rule() {
        let kongou = crate::cards::card("BT9-103").unwrap();
        let registry = Registry::new(vec![&CARD, &OPP3, &HAND3, &HAND4, &TRASH_OBSERVER, kongou]);
        let mut game = reveal_game();
        game.players[1]
            .battle
            .push(inst(3, &[TRASH_OBSERVER.number]));
        game.players[1].hand.insert(0, "BT9-103".into());
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let memory = engine.committed().memory;
        let result = engine.act(Action::PlayFromHand { player: 1, idx: 0 });
        assert_eq!(finish_reveal(&mut engine, result, true), 1);
        let events = engine.events();
        let reveal = events
            .iter()
            .position(|event| {
                matches!(event,
                    ClientEvent::Revealed { player: 0, cards } if cards == &["T-HAND3"]
                )
            })
            .expect("Kongou does not prevent public reveal");
        let trash = events
            .iter()
            .position(|event| {
                matches!(event,
                    ClientEvent::Moved { player: 0, from: Zone::Hand, to: Zone::Trash, cards, .. }
                        if cards == &[Some("T-HAND3".into())]
                )
            })
            .expect("the held card is rule-trashed");
        assert!(reveal < trash);
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. })),
            "the reveal cost was paid even though the benefit failed"
        );
        let game = engine.committed();
        assert!(game.players[0].security.is_empty());
        assert_eq!(game.players[0].hand, ["T-HAND4"]);
        assert_eq!(game.players[0].trash, ["T-HAND3"]);
        assert_eq!(game.memory, memory, "no HandTrashedByEffect observer fired");
        assert!(!events.iter().any(|event| matches!(event,
            ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some(TRASH_OBSERVER.number)
        )));
    }

    #[test]
    fn declining_reveal_has_zero_public_exposure() {
        let registry = Registry::new(vec![&CARD, &OPP3, &HAND3, &HAND4, &TRASH_OBSERVER]);
        let mut game = reveal_game();
        game.ensure_card_ids();
        let hand = game.players[0].hand.clone();
        let mut engine = Engine::new(game, &registry);
        let result = engine.act(Action::PlayFromHand { player: 1, idx: 0 });
        assert_eq!(finish_reveal(&mut engine, result, false), 1);
        assert_eq!(engine.committed().players[0].hand, hand);
        assert!(engine.committed().players[0].security.is_empty());
        assert!(engine.committed().players[0].trash.is_empty());
        assert!(!engine.events().iter().any(|event| matches!(
            event,
            ClientEvent::Revealed { player: 0, .. } | ClientEvent::Moved { player: 0, .. }
        )));
    }

    #[test]
    fn q3465_calumon_does_not_match_calumon_without_a_level() {
        let calumon = crate::cards::card("EX2-045").unwrap();
        let registry = Registry::new(vec![&CARD, &TRASH_OBSERVER, calumon]);
        let mut game = reveal_game();
        game.players[0].hand = vec!["EX2-045".into()];
        game.players[1].hand = vec!["EX2-045".into()];
        let mut engine = Engine::new(game, &registry);
        let result = engine.act(Action::PlayFromHand { player: 1, idx: 0 });
        assert_eq!(finish_reveal(&mut engine, result, true), 0);
        assert_eq!(engine.committed().players[0].hand, ["EX2-045"]);
        assert!(engine.committed().players[0].security.is_empty());
        assert!(
            !engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Revealed { player: 0, .. }))
        );
    }
}
