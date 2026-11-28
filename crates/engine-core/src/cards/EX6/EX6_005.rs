//! EX6-005 Kakkinmon（カッキンモン） — Digimon (Digi-Egg) / Black / Lv.2 / In-Training / [Armor].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [Start of Your Main Phase] By returning 1 card with the [Legend-Arms] trait from this
//!            Digimon's digivolution cards to the hand, gain 1 memory.
//! Security: (none)
//!
//! - Inherited `[Start of Your Main Phase]` (`When::StartOf(Phase::Main)`, `ActiveAt::Inherited`,
//!   turn-player-only) — live while Kakkinmon is a digivolution card under the carrier ("this Digimon"
//!   = `ctx.self_iid`). A §15-7 "By [cost], [benefit]": the COST = return 1 [Legend-Arms] card from
//!   the carrier's digivolution cards (positions strictly below the top) to the hand
//!   (`Op::ReturnDigivolutionCardToHand`); the BENEFIT = gain 1 memory.
//! - "By [cost], gain 1 memory" is an OPTIONAL §15-7 pay (the player may decline — they might prefer
//!   to keep the Legend-Arms card buried, e.g. for a name check). So it is a single labeled yes/no
//!   gate FIRST (only offered when there IS an eligible [Legend-Arms] dv card to return), THEN the
//!   mandatory labeled pick of which card to return. The BT11-087 "by [cost], gain memory" gate shape
//!   is the verified convention.
//! - Not "you may return"; a "you may [pick] 1" would gate on the pick. Here the whole cost-benefit is
//!   the optional unit → gate the pay, then pick.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_005::PAY_GATE;
use crate::decision::prompt::catalog::ex6_005::RETURN_PICK;

static INHERITED_START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| legend_arms(&d, &crate::card_query::catalog::ex6_005::TRAIT_EXACT_1),
        prompt: &RETURN_PICK,
        to_deck_bottom: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX6-005",
    name: "カッキンモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::ARMOR],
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
            "[Start of Your Main Phase] By returning 1 card with the [Legend-Arms] trait from this Digimon's digivolution cards to the hand, gain 1 memory.",
            "【自分のメインフェイズ開始時】このデジモンの進化元から、特徴に「Legend-Arms」を持つカード1枚を手札に戻すことで、メモリー+1。",
            "【我方主要階段開始時】從此數碼寶貝的進化元中，將1張擁有「Legend-Arms」特徵的卡片放回手牌，記憶體+1。",
            "【我方的主要阶段开始时】可从此数码宝贝的进化源中，将1张拥有“Legend-Arms”特征的卡牌放回到手牌中，并使内存值+1。",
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
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Legend-Arms] card under the carrier — the return candidate.
    static LA: CardDef = CardDef {
        number: "T-LA",
        name: "LegendArmsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::WEAPON, crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    // A non-[Legend-Arms] under-card (control: not a candidate).
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires StartOf(Main)
        g.turn_count = 4;
        g.memory = 3; // p0's turn
        g.next_iid = 20;
        g
    }

    // Drive the [Start of Your Main Phase] box by advancing p0 into the Main phase; answer yes to the
    // pay gate, pick the [Legend-Arms] under-card → it returns to hand and +1 memory.
    #[test]
    fn returns_legend_arms_dv_card_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &LA, &PLAIN]);
        let mut g = base();
        // Carrier stack (bottom→top): Kakkinmon (inherited), LA ([Legend-Arms] dv card), Carriermon (top).
        g.players[0]
            .battle
            .push(inst(1, &["EX6-005", "T-LA", "T-CAR"]));
        let before_mem = g.memory;
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        // Enter the turn player's Main phase (fires StartOf(Main) for p0).
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        // The [Legend-Arms] dv card left the stack (only Kakkinmon + Carriermon remain).
        assert!(
            !carrier.stack().iter().any(|x| x == "T-LA"),
            "the [Legend-Arms] dv card was returned"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LA"),
            "it returned to hand"
        );
        assert_eq!(
            c.players[0].hand.len(),
            before_hand + 1,
            "one card returned to hand"
        );
        assert_eq!(c.memory - before_mem, 1, "+1 memory from the paid effect");
    }

    // REVERT-PROOF: with no [Legend-Arms] dv card, the box does nothing (no memory, no gate).
    #[test]
    fn no_gain_without_legend_arms_dv_card() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PLAIN]);
        let mut g = base();
        // Carrier stack: Kakkinmon (inherited), Plainmon (non-LA dv card), Carriermon (top).
        g.players[0]
            .battle
            .push(inst(1, &["EX6-005", "T-PL", "T-CAR"]));
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.memory, before_mem,
            "no [Legend-Arms] dv card → no memory gain"
        );
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert_eq!(carrier.stack().len(), 3, "the stack is untouched");
    }
}
