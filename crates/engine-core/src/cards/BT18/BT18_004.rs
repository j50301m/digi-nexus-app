//! BT18-004 Puroromon（プロロモン） — Digimon (Digi-Egg) / Green / Lv.2 / In-Training / [Larva][X Antibody][Royal Base].
//! Effect: (none)
//! Inherited: [Start of Your Main Phase] By placing 1 Digimon card with the [Royal Base] trait from
//!            your hand face up as the bottom security card, add your top security card to the hand.
//! Security: (none)
//! Q&A: Q2904-2907 — a card placed face-up in security stays revealed; a face-up security check is
//!      performed with the card left revealed; its [Security] effect still triggers on a check; on a
//!      shuffle, face-up cards are turned face-down first (= the M8 face-up-security semantics, all in
//!      the engine).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_004::PLACE_GATE;
use crate::decision::prompt::catalog::bt18_004::PLACE_PICK;

/// "1 Digimon card with the [Royal Base] trait" — a Digimon whose effective traits include "Royal Base".
fn royal_base_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt18_004::TRAIT_EXACT_1.matches(&d)
}

static INHERITED_START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardOnSecurity {
        sources: CostCardSources::Hand,
        accept: royal_base_digimon,
        prompt: &PLACE_PICK,
        top: false,
        face_up: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        // Then add the TOP security card (the `Vec` tail of the stack the placement left) to
        // the hand. Skipped only when security is empty.
        let sec_len = ctx.game.security_len(p);
        if sec_len == 0 {
            return Ok(Outcome::Nothing);
        }
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![sec_len - 1],
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT18-004",
    name: "プロロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LARVA,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase]",
            "【自分のメインフェイズ開始時】",
            "【我方主要階段開始時】",
            "【我方的主要阶段开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] By placing 1 Digimon card with the [Royal Base] trait from your hand face up as the bottom security card, add your top security card to the hand.",
            "【自分のメインフェイズ開始時】自分の手札から、特徴に「ローヤルベース」を持つデジモンカード1枚をセキュリティの下に表向きで置くことで、自分のセキュリティを上から1枚手札に加える。",
            "【我方主要階段開始時】從我方手牌中，將1張擁有「皇家基地」特徵的數碼寶貝卡正面朝上放置在安全區下面，並從我方安全區最上面將1張卡片加入手牌。",
            "【我方的主要阶段开始时】可从我方的手牌中，将1张拥有“皇家基地”特征的数码宝贝卡牌正面朝上置于安防区最下方，并将我方安防区最上方的1张卡牌加入手牌。",
        ),
    }],
    effects: &[Effect::staged(
        When::StartOf(Phase::Main),
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &INHERITED_START_OF_MAIN_STAGES,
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
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Royal Base] Digimon card in hand (the cost).
    static RB_DIGIMON: CardDef = CardDef {
        number: "T-RB",
        name: "RoyalBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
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

    // [Start of Your Main Phase]: place the [Royal Base] Digimon face-up at the bottom of security,
    // add the top security card to the hand.
    #[test]
    fn places_royal_base_and_adds_top_security() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RB_DIGIMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // about to advance to the turn player's Main
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-004", "T-CAR"])); // Puroromon buried
        g.players[0].hand = vec!["T-RB".into()];
        // security bottom→top: index 0 = T-PLN (bottom), index 1 = T-CAR (top).
        g.players[0].security = vec!["T-PLN".into(), "T-CAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The top security card (T-CAR) was added to the hand.
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CAR"),
            "top security added to hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-RB"),
            "the [Royal Base] card left the hand"
        );
        // The [Royal Base] Digimon sits at the BOTTOM of security (index 0), placed FACE UP.
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("T-RB"),
            "[Royal Base] placed at security bottom"
        );
        assert!(c.players[0].security[0].faceup, "placed FACE UP (Q2904)");
        // T-PLN (was bottom) shifted up by the bottom insert; the original top (T-CAR) is gone.
        assert!(c.players[0].security.iter().any(|s| s.card == "T-PLN"));
        assert!(
            !c.players[0].security.iter().any(|s| s.card == "T-CAR"),
            "old top moved to hand"
        );
    }

    // §15-8-3-7: with an EMPTY security stack the placed card IS the top when the add runs, so it
    // comes back to the hand and security ends empty again.
    #[test]
    fn on_an_empty_security_stack_the_placed_card_comes_straight_back() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RB_DIGIMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-004", "T-CAR"]));
        g.players[0].hand = vec!["T-RB".into()];
        g.players[0].security = Vec::new();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RB"),
            "the card it just placed was the top, so it is what the add takes back"
        );
        assert!(
            c.players[0].security.is_empty(),
            "security ends empty again: {:?}",
            c.players[0].security
        );
    }

    // No [Royal Base] Digimon in hand → the cost is unpayable, the box does nothing (security intact).
    #[test]
    fn does_nothing_without_royal_base_in_hand() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-004", "T-CAR"]));
        g.players[0].hand = vec!["T-PLN".into()]; // no [Royal Base] Digimon
        g.players[0].security = vec!["T-PLN".into(), "T-CAR".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        assert_eq!(r, StepResult::Idle, "cost unpayable → no pause, no-op");
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 2, "security untouched");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLN"),
            "hand untouched"
        );
    }
    #[test]
    fn decline_hand_cost_keeps_hand_and_security() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RB_DIGIMON, &PLAIN]);
        let mut g = Game::new();
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(inst(1, &[CARD.number, CARRIER.number]));
        g.players[0].hand = vec![RB_DIGIMON.number.into()];
        g.players[0].security = vec![PLAIN.number.into(), CARRIER.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(
            e.game().players[0].hand,
            vec![RB_DIGIMON.number.to_string()]
        );
        assert_eq!(e.game().players[0].security.len(), 2);
        assert_eq!(e.game().players[0].security[1].card, CARRIER.number);
    }
}
