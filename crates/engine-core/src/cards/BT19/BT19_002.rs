//! BT19-002 Puyoyomon（プヨヨモン） — Digimon (Digi-Egg) / Blue / Lv.2 / In-Training / [Lesser][LIBERATOR].
//! Effect: (none)
//! Inherited: [Opponent's Turn] When any of your opponent's Digimon attack, by returning this Digimon
//!            with [Aqua] or [Sea Animal] in any of its traits to the bottom of the deck, return 1 of
//!            your opponent's Digimon with as high or lower a level as the returned Digimon to the hand.
//! Security: (none)
//! Q&A: Q3058 — a §4-7-8 return of the carrier (e.g. BT19-024 MarineBullmon) still lets that carrier's
//!      OWN "would leave / on return" effects resolve and then this benefit bounces an opponent Digimon
//!      whose level is ≤ the returned carrier's level. We snapshot the carrier's level BEFORE emitting
//!      the return, so the level reference is stable.
//!
//! References: §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_002::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt19_002::RETURN_GATE;

/// "this Digimon with [Aqua] or [Sea Animal] in any of its traits" — the CARRIER's effective traits.
fn aqua_or_sea_animal(d: &impl CardTraits) -> bool {
    has_aqua_trait(d, &crate::card_query::catalog::bt19_002::TRAIT_CONTAINS_1)
}

static INHERITED_OPP_ATTACKS_BOUNCE_FACT: Capture<(), CardNumber<u8>> = Capture::new(
    |ctx, _| {
        let p = ctx.controller;
        // [Opponent's Turn] guard (the broadcast already scopes to the defending side; honour it explicitly).
        if ctx.game.turn() == p {
            return Ok(None);
        }
        let Event::Attacking { .. } = &ctx.event else {
            return Ok(None);
        };
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(None);
        };
        // Read the CARRIER's top card def: it must have [Aqua] or [Sea Animal], and its level is the
        // bounce ceiling. Snapshot the level BEFORE returning (the carrier leaves as part of the cost).
        let Some((_cp, _cx)) = crate::find_instance(ctx.game, &me) else {
            return Ok(None);
        };
        let Some(def) = top_card_def(ctx.game, ctx.registry, me) else {
            return Ok(None);
        };
        if !aqua_or_sea_animal(&def) {
            return Ok(None); // cost-condition unmet
        }
        let level = def.effective_level();
        if !level.exists() {
            return Ok(None);
        }
        // §15-7-5: the Digimon to bounce is the BENEFIT's candidate — an opponent board with nothing at
        // or below that level does not withhold the cost's offer.

        // Pay the cost (return the carrier) then resolve the benefit (bounce the chosen opponent Digimon).
        Ok(Some(level))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let level = *_input.captured();

            // §15-7-2 / §15-8-3-7: the targets are read, and chosen, on the post-cost board; the
            // level ceiling belongs to the Digimon the cost returned.
            let cands = ctx.all_digimons(Filter::opponent_digimon().max_level(level));
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &BOUNCE_PICK)?
                .into_iter()
                .next()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
        }),
    }),
);
const INHERITED_OPP_ATTACKS_BOUNCE_STAGES: EffectStage = INHERITED_OPP_ATTACKS_BOUNCE_FACT.stage();

pub static CARD: CardDef = CardDef {
    number: "BT19-002",
    name: "プヨヨモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Opponent's Turn]",
            "【相手のターン】",
            "【對方回合】",
            "【对方的回合】",
        )),
        text: PromptText::new(
            "[Opponent's Turn] When any of your opponent's Digimon attack, by returning this Digimon with [Aqua] or [Sea Animal] in any of its traits to the bottom of the deck, return 1 of your opponent's Digimon with as high or lower a level as the returned Digimon to the hand.",
            "【相手のターン】相手のデジモンがアタックしたとき、特徴に「水棲」を含むこのデジモンをデッキの下に戻すことで、戻したデジモンのLv.以下の相手のデジモン1体を手札に戻す。",
            "【對方回合】對方的數碼寶貝攻擊時，將含有「水棲」特徵的此數碼寶貝放回卡組下面，並將對方1隻Lv.低於等於放回的數碼寶貝的數碼寶貝放回手牌。",
            "【对方的回合】当对方的数码宝贝进行攻击时，可将特征中包含“水栖”的此数码宝贝放回到卡组最下方，并将对方1只Lv.数值不高于被放回数码宝贝Lv.数值的数码宝贝放回到手牌中。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenOpponentAttacks,
        StagedEffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &INHERITED_OPP_ATTACKS_BOUNCE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier (Puyoyomon buried) — a Lv.4 水棲型 Digimon.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    // A carrier WITHOUT the trait (cost-condition unmet).
    static DRY_CARRIER: CardDef = CardDef {
        number: "T-DRY",
        name: "Drymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // p1's attacker — also the only opponent Digimon (a Lv.4 target ≤ the carrier's Lv.4).
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.5 opponent Digimon — ABOVE the carrier's level (never a bounce candidate).
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // A Lv.3 opponent Digimon (≤ the carrier's Lv.4, NOT the attacker) — the bounce target.
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // §15-7-5: with every opponent Digimon ABOVE the carrier's level, the benefit is empty — the
    // cost's gate is still offered, the carrier really goes to the deck bottom, and no "processing
    // condition unmet" is reported.
    #[test]
    fn the_return_gate_is_offered_with_no_low_enough_opponent() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT19-002", "T-CAR"], false));
        g.players[0].security = vec!["T-BIG".into()];
        // p1's only Digimon is Lv.5 — above the Lv.4 carrier, so nothing can be bounced.
        g.players[1].battle.push(inst(11, &["T-BIG"], false));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 11,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                        e.answer_choice(Answer::Bool(true))
                    } else {
                        e.answer_choice(Answer::Bool(false))
                    }
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the return gate was still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid (the carrier left the field)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 1,
            "the carrier went to the deck bottom"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Opponent's Turn]: p1's Lv.4 attacks the player; pay the cost (return the Lv.4 [Aqua] carrier to
    // deck bottom) → bounce 1 opponent Digimon of level ≤ the returned Lv.4 (here the non-attacking
    // Lv.3) to p1's hand. The Lv.5 Digimon is above the level and not a candidate.
    #[test]
    fn returns_self_and_bounces_opponent_of_equal_or_lower_level() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &ATTACKER, &BIG, &SMALL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p1 attacks)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // memory on p1's side so the attack is legal (§16-16)
        g.next_iid = 50;
        // p0: the carrier (Puyoyomon buried) — unsuspended; a security so the (continuing) attack lands.
        g.players[0]
            .battle
            .push(inst(1, &["BT19-002", "T-CAR"], false));
        g.players[0].security = vec!["T-BIG".into()];
        // p1: the Lv.4 attacker + a Lv.5 above-level Digimon + a Lv.3 candidate.
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        g.players[1].battle.push(inst(11, &["T-BIG"], false));
        g.players[1].battle.push(inst(12, &["T-SML"], false));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the cost
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && options.contains(&12) && !options.contains(&11),
                        "only the ≤Lv.4 opponent Digimon are offered"
                    );
                    e.answer_choice(Answer::Iids(vec![12]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Carrier returned to deck bottom (Puyoyomon under-card trashed by §4-7-8).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier left the field"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 1,
            "carrier returned to deck bottom"
        );
        // The Lv.3 candidate bounced to p1's hand; the Lv.5 Digimon untouched.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "Lv.3 Digimon bounced"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-SML"),
            "returned to hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 Digimon survives"
        );
    }

    // Carrier lacks [Aqua]/[Sea Animal] → cost-condition unmet, the box never opens.
    #[test]
    fn no_aquatic_carrier_does_nothing() {
        let reg = Registry::new(vec![&CARD, &DRY_CARRIER, &ATTACKER, &SMALL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT19-002", "T-DRY"], false));
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        // A low-DP (3000) security Digimon: the 6000-DP attacker WINS the §13/§14 security battle and
        // survives — so "attacker untouched" tests the box never opened, not a same-DP mutual deletion.
        g.players[0].security = vec!["T-SML".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // The bounce should never be offered.
            assert!(
                !matches!(
                    e.decision().expect("d").kind,
                    DecisionKind::ChooseDigimon { .. }
                ),
                "no bounce offered for a non-aquatic carrier"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier stayed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "attacker untouched"
        );
    }

    // Declining the gate pays nothing (carrier stays, attacker not bounced).
    #[test]
    fn decline_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &ATTACKER, &SMALL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT19-002", "T-CAR"], false));
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        // A low-DP (3000) security Digimon: the 6000-DP attacker WINS the §13/§14 security battle and
        // survives — so "attacker not bounced" reflects the declined gate, not a same-DP mutual deletion.
        g.players[0].security = vec!["T-SML".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier stayed (cost declined)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "attacker not bounced"
        );
    }
}
