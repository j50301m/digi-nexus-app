//! BT9-058 Dorumon（ドルモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beast]/[X-Antibody], Data.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Play] You may trash 1 card with [X Antibody] in its traits in your hand to ＜Draw 2＞.
//!         (Draw 2 cards from your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[On Play]`: a single optional "you may trash 1 [X Antibody]-TRAIT card in your hand
//!   to ＜Draw 2＞". "[X Antibody] in its traits" is a TRAIT check → the engine-canonical
//!   `"X-Antibody"` (hyphen). A labeled yes/no GATE first (offered only when ≥1 such card is in
//!   hand), then a mandatory labeled hand pick → `Op::TrashFromHand` + `Op::Draw { n: 2 }`. No
//!   eligible hand card ⇒ the whole clause is skipped (no gate, decision-UX rule). On an empty deck
//!   `Op::Draw` simply draws nothing; §1-2-3-2 deck-out is judged only at the draw phase
//!   (`sim/turn.rs`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_058::TRASH_GATE;
use crate::decision::prompt::catalog::bt9_058::TRASH_PICK;

/// The hand indices of cards with the [X-Antibody] trait (§A7 rule-trait view via `base_traits`).
fn x_antibody_hand_indices(ctx: &Ctx) -> Vec<usize> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| crate::card_query::catalog::bt9_058::TRAIT_EXACT_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect()
}

const ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let cands = x_antibody_hand_indices(ctx);

        if cands.is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-058",
    name: "ドルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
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
            "[On Play] You may trash 1 card with [X Antibody] in its traits in your hand to ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【登場時】自分の手札から、特徴に「X抗体」を持つカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【登場時】從我方手牌中，廢除1張擁有「X抗體」特徴的卡片，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【登场时】可从我方手牌中丢弃1张拥有“X抗体”特征的卡牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [X-Antibody]-trait card (a valid trash cost).
    static XCARD: CardDef = CardDef {
        number: "T-X",
        name: "Xmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A non-X card (not eligible to trash).
    static PLAIN: CardDef = CardDef {
        number: "T-P",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // [On Play]: trash an [X-Antibody] hand card → draw 2.
    #[test]
    fn on_play_trash_x_then_draw_two() {
        let reg = Registry::new(vec![&CARD, &XCARD, &PLAIN]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT9-058".into(), "T-X".into()];
        g.players[0].deck = vec!["T-P".into(), "T-P".into(), "T-P".into()];
        let mut e = Engine::new(g, &reg);
        // Play Dorumon (the On-Play card is hand idx 0).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "yes/no gate"
        );
        // Answer yes to the gate.

        // Pick the [X-Antibody] card to trash (the only candidate).
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-X".to_string()),
            "the X card was trashed"
        );
        // Hand: started 2 (Dorumon + X), Dorumon played, X trashed, then +2 drawn = 2.
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "drew 2 after trashing the X card"
        );
        assert_eq!(c.players[0].deck.len(), 1, "2 of 3 deck cards drawn");
    }

    // [On Play] decline at the gate → no trash, no draw.
    #[test]
    fn on_play_decline_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &XCARD, &PLAIN]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT9-058".into(), "T-X".into()];
        g.players[0].deck = vec!["T-P".into(), "T-P".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-X".to_string()),
            "X card kept (declined)"
        );
        assert_eq!(c.players[0].deck.len(), 2, "no draw");
    }

    // [On Play] with no [X-Antibody] card in hand → the clause is skipped entirely (no gate).
    #[test]
    fn on_play_no_x_card_skips() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT9-058".into(), "T-P".into()];
        g.players[0].deck = vec!["T-P".into(), "T-P".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no eligible card → no gate, no draw"
        );
        assert_eq!(e.committed().players[0].deck.len(), 2, "no draw");
    }
}
