//! BT14-084 T.K. Takaishi（高石タケル） — Tamer / Yellow / play 3.
//! [Effect] [On Play] By returning the top card of your security stack to the hand, you may place 1
//!   yellow card with the [Vaccine] trait from your hand at the bottom of your security stack.
//!   [Your Turn] When a card is added to your security stack, by suspending this Tamer, gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q2456 — the place IS a "card added to your security stack", so it can immediately trigger the
//!   [Your Turn] reactor below. Q2457 — the card returned to the hand need NOT be revealed.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: Q3663, §15-7, §15-7-2, §15-7-5, §3-1-3-5, §4-7-9.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_084::PLACE_PICK;
use crate::decision::prompt::catalog::bt14_084::PLAY_GATE;
use crate::decision::prompt::catalog::bt14_084::SUSPEND_GATE;

/// A yellow card with the [Vaccine] trait (the hand-place candidate).
fn yellow_vaccine(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Yellow)
        && crate::card_query::catalog::bt14_084::TRAIT_EXACT_1.matches(&d)
}

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLAY_GATE),
    payment: CostPlan::One(CostPart::AddOwnSecurityTopToHand),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        {
            // §15-8-3-7 / ruling 95 (Q3663): the hand is read after the return, so the card that
            // just came back from security is itself a candidate when it is a yellow [Vaccine].
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(yellow_vaccine))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&j) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first() else {
                return Ok(Outcome::Nothing);
            };
            let Some(&(index, _)) = cands.get(j) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::PlaceHandCardOnSecurityTopFacedown {
                    player: p,
                    index,
                    bottom: true,
                    face_up: false,
                },
            ]))
        }
    }),
});

/// `[Your Turn]` — when a card is added to YOUR security stack, by suspending this Tamer gain 1.
const ON_SECURITY_ADDED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(_added) = ctx.event.security_added_to(ctx.controller) else {
            return false;
        };
        // "YOUR security stack."
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT14-084",
    name: "高石タケル",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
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
                "[On Play] By returning the top card of your security stack to the hand, you may place 1 yellow card with the [Vaccine] trait from your hand at the bottom of your security stack.",
                "【登場時】自分のセキュリティを上から1枚手札に戻すことで、自分の手札から、特徴に「ワクチン種」を持つ黄のカード1枚を自分のセキュリティの下に置ける。",
                "【登場時】從我方安全區最上面將1張卡片放回手牌，並從我方手牌中，可以將1張擁有「疫苗種」特徵黃色的卡片放置在我方安全區下面。",
                "【登场时】可将我方安防区最上方的1张卡牌放回到手牌中，并可以从我方的手牌中，将1张拥有“疫苗种”特征的黄色卡牌置于我方安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When a card is added to your security stack, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】自分のセキュリティが増えたとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】我方安全區卡片增加時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方的安防卡牌增加时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
        Effect::staged(
            When::CardAddedToSecurity,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_SECURITY_ADDED_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A yellow [Vaccine] Digimon card — the hand-place candidate for the [On Play] benefit. "[Vaccine]"
    // is the attribute cell, which §2-3-2 makes a trait — one `base_traits` read covers the printed cell and the
    // fallback for a rule-trait-granted [Vaccine] (the BT14-082 convention). This fixture sets the
    // attribute (no "Vaccine" trait), so it proves the attribute branch (a traits-only read would miss it).
    static YV: CardDef = CardDef {
        number: "T-YV",
        name: "Yvmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        attribute: Attribute::Vaccine,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Your Turn] reactor: when a card is added to your security, suspending T.K. gains 1 memory.
    #[test]
    fn security_add_reactor_gains_memory() {
        // A [Main] Digimon that ＜Recovery +1＞-style adds the top of the deck to security (via
        // Op::ToSecurityFromDeck) → fires CardAddedToSecurity for the controller.
        static RECOVER: CardDef = CardDef {
            number: "T-REC",
            name: "Recovermon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ToSecurityFromDeck {
                                player: ctx.controller,
                                n: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RECOVER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-084"], false)); // T.K.
        g.players[0].battle.push(inst(2, &["T-REC"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend T.K. to gain 1
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 6, "+1 from T.K.'s security-add reactor");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "T.K. suspended as the cost"
        );
    }

    // [On Play] (G1): return the security TOP to hand, then place a yellow [Vaccine] from hand at the
    // BOTTOM of security (index 0, face down). Q2456: the place fires the [Your Turn] reactor too.
    #[test]
    fn on_play_returns_top_and_places_bottom() {
        let reg = Registry::new(vec![&CARD, &FILLER, &YV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        // T.K. in hand to play; a yellow [Vaccine] also in hand to place.
        g.players[0].hand = vec!["BT14-084".into(), "T-YV".into()];
        // Security: bottom = index 0, top = tail.
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into(), "BT14-084".into()]; // top = the last entry
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            // Yes to the [On Play] gate and the reactor's suspend gate; pick the only candidate.
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The placed card is at the BOTTOM (index 0) of security, face down.
        let bottom = c.players[0]
            .security
            .first()
            .expect("a bottom security card");
        assert_eq!(
            bottom.card, "T-YV",
            "the yellow [Vaccine] was placed at the bottom"
        );
        assert!(
            !bottom.faceup,
            "§3-1-3-5: an effect placement into security is face down"
        );
        // The former top ("BT14-084" name in security) returned to hand; T-YV left hand.
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT14-084"),
            "the returned security top is in hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-YV"),
            "the placed card left the hand"
        );
        // Q2456: the bottom-place was a "card added to security" → the [Your Turn] reactor gained 1.
        // 5 start − 3 (T.K. play cost) + 1 (reactor) = 3.
        assert_eq!(c.memory, 3, "reactor gained 1 memory from the security add");
    }

    // Q3663: with NO yellow [Vaccine] in hand, the one in security is still reachable — the cost
    // returns it to the hand the place reads, so the gate must be offered.
    #[test]
    fn on_play_offered_when_only_the_security_top_qualifies() {
        let reg = Registry::new(vec![&CARD, &FILLER, &YV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT14-084".into()]; // no yellow [Vaccine] in hand
        g.players[0].security = vec!["T-FILL".into(), "T-YV".into()]; // top = the yellow [Vaccine]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let bottom = c.players[0]
            .security
            .first()
            .expect("a bottom security card");
        assert_eq!(
            bottom.card, "T-YV",
            "the returned security top was placed back at the bottom"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-YV"),
            "it left the hand again"
        );
    }

    // [Security]: play T.K. for free.
    #[test]
    fn security_plays_tk_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        g.players[1].battle.push(inst(1, &["T-FILL"], false));
        g.players[0].security = vec!["BT14-084".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT14-084")),
            "T.K. played from security for free"
        );
    }
    #[test]
    fn declining_placement_keeps_the_security_return_paid() {
        let reg = Registry::new(vec![&CARD, &FILLER, &YV]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].security = vec![FILLER.number.into(), YV.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(&e.decision().unwrap().kind, DecisionKind::ChooseCards { min: 0, max: 1, options, .. }
            if options == &vec![YV.number.to_string()])
        );
        assert_eq!(e.game().players[0].hand, vec![YV.number]);
        assert_eq!(e.game().players[0].security.len(), 1);
        let mut restored = Engine::restore(e.snapshot(), &reg);
        assert_eq!(
            restored.answer_choice(Answer::Indices(vec![])),
            StepResult::Idle
        );
        let g = restored.committed();
        assert_eq!(g.players[0].hand, vec![YV.number]);
        assert_eq!(g.players[0].security.len(), 1);
        assert!(!g.players[0].battle[0].suspended);
        assert_eq!(
            g.memory, 2,
            "no placement means no security-add reactor benefit"
        );
    }
}
