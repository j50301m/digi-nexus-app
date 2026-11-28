//! EX6-003 Cupimon（キュピモン） — Digimon (Digi-Egg) / Yellow / Lv.2 / In-Training / [Mini Angel].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [When Attacking][Once Per Turn] By adding the top card of your security stack to the hand,
//!            you may place 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait
//!            from your hand at the bottom of your security stack.
//! Security: (none)
//! Q&A:
//!   Q3692 — the place IS "a card added to your security stack" → "when a card is added to your
//!     security stack" effects may activate (handled by the shared `Op::PlaceHandCardOnSecurityTopFacedown`
//!     choke, which fires `CardAddedToSecurity`).
//!   Q3693 — the top-return IS "a card removed from your security stack" → "when a card is removed …"
//!     effects may activate (handled by the shared `Op::MoveToHand{Security}` choke, which fires
//!     `WhenSecurityRemoved`).
//!

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_003::PLACE_PICK;
use crate::decision::prompt::catalog::ex6_003::PLAY_GATE;

/// A Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait (hand-place candidate).
fn angel_family_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex6_003::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex6_003::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex6_003::TRAIT_EXACT_3.matches(&d))
}

/// The [Angel]-family Digimon cards in your hand, with their hand indices.
fn place_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(angel_family_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

static WHEN_ATTACKING_SECURITY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLAY_GATE),
    payment: CostPlan::One(CostPart::AddOwnSecurityTopToHand),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        {
            // §15-8-3-7 / Q3663: the hand is read on the board the cost left behind, so the security
            // card it just added is an ordinary candidate at its real index.
            let cands = place_candidates(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(index) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?
                .first()
                .and_then(|&j| cands.get(j).map(|(i, _)| *i))
            else {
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

pub static CARD: CardDef = CardDef {
    number: "EX6-003",
    name: "キュピモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MINI_ANGEL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] By adding the top card of your security stack to the hand, you may place 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait from your hand at the bottom of your security stack.",
            "【アタック時】[ターンに1回]自分のセキュリティを上から1枚手札に加えることで、自分の手札から、特徴に「天使型」/「大天使型」/「三大天使」を持つデジモンカード1枚を自分のセキュリティの下に置ける。",
            "【攻擊時】［每回合1次］從我方安全區最上面將1張卡片加入手牌，從我方手牌中，可將1張擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝卡放置在我方安全區下面。",
            "【攻击时】[每回合1次]可将我方安防区最上方的1张卡牌加入手牌，并可以从我方的手牌中，将1张拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝卡牌置于我方安防区最下方。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &WHEN_ATTACKING_SECURITY_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Angel] Digimon — the hand-place candidate.
    static ANGEL: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 20;
        g
    }

    // The carrier attacks → add the security top to hand, then place the [Angel] at the bottom.
    #[test]
    fn adds_top_then_places_angel_bottom() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILLER, &ANGEL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX6-003", "T-CAR"]));
        g.players[0].hand = vec!["T-ANG".into()];
        // Security: bottom = index 0, top = tail.
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
        // The placed [Angel] is at the BOTTOM (index 0) of security, face down.
        let bottom = c.players[0]
            .security
            .first()
            .expect("a bottom security card");
        assert_eq!(bottom.card, "T-ANG", "the [Angel] was placed at the bottom");
        assert!(
            !bottom.faceup,
            "§3-1-3-5: an effect placement into security is face down"
        );
        // The former top returned to hand; the [Angel] left the hand. Net security count unchanged (3).
        assert_eq!(
            c.players[0].security.len(),
            3,
            "one removed (top) + one added (bottom)"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-ANG"),
            "the placed [Angel] left the hand"
        );
    }

    // Q3663: with NO [Angel]-family card in hand, the one in security is still reachable — the cost
    // adds it to the hand the place reads, so the gate must be offered.
    #[test]
    fn offered_when_only_the_security_top_qualifies() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILLER, &ANGEL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX6-003", "T-CAR"]));
        g.players[0].hand = vec!["T-FILL".into()]; // no [Angel]-family card in hand
        g.players[0].security = vec!["T-FILL".into(), "T-ANG".into()]; // top = the [Angel]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
            bottom.card, "T-ANG",
            "the added security top was placed back at the bottom"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-ANG"),
            "it left the hand again"
        );
    }

    // REVERT-PROOF: §15-7-2 — with an EMPTY security stack the cost is unpayable, so the box is
    // skipped and the hand is untouched.
    #[test]
    fn no_action_without_a_security_card() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILLER, &ANGEL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX6-003", "T-CAR"]));
        g.players[0].hand = vec!["T-ANG".into()]; // a candidate, but nothing to pay with
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "nothing was placed into security"
        );
        assert_eq!(c.players[0].hand.len(), 1, "hand untouched");
    }

    #[test]
    fn declining_after_the_cost_keeps_the_added_angel_in_hand() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &ANGEL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX6-003", "T-CAR"]));
        g.players[0].security = vec!["T-ANG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. }
                    if d.prompt.label.as_ref() == Some(&PLACE_PICK) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate && guard < 20, "the post-cost choice was reached");
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ANG".to_string())
        );
        assert!(e.committed().players[0].security.is_empty());
    }
}
