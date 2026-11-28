//! EX1-045 Hagurumon（ハグルモン） — Digimon / Black / Lv.3 / DP 2000 / play 3 / Rookie / Virus / [Machine].
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect] [On Play] You may trash 1 Digimon card with [Machine] or [Cyborg] in its traits in your
//!   hand to ＜Draw 2＞. (Draw 2 cards from your deck.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! - effect[0] `[On Play]`: a single optional §15-7 "you may trash 1 [Machine]/[Cyborg] DIGIMON card
//!   in your hand → ＜Draw 2＞". "[Machine] or [Cyborg] in its traits" is a TRAIT check (rule-trait
//!   view via `base_traits`); the card must ALSO be a Digimon card. A labeled yes/no GATE first
//!   (offered only when ≥1 such card is in hand), then a mandatory labeled pick over the FILTERED
//!   candidate list (so only eligible cards are trashable) → `Op::TrashFromHand` + `Op::Draw { n: 2 }`.
//!   No eligible hand card ⇒ the whole clause is skipped (no gate, decision-UX rule). On an empty deck
//!   `Op::Draw` simply draws nothing; §1-2-3-2 deck-out is judged only at the draw phase
//!   (`sim/turn.rs`). The BT9-058 idiom.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_045::TRASH_GATE;
use crate::decision::prompt::catalog::ex1_045::TRASH_PICK;

/// A Digimon card with [Machine] OR [Cyborg] in its traits (the trash-cost candidate).
fn machine_or_cyborg_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex1_045::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex1_045::TRAIT_EXACT_2.matches(&d))
}

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| machine_or_cyborg_digimon(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX1-045",
    name: "ハグルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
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
    traits: &[crate::TypeTrait::MACHINE],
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
            "[On Play] You may trash 1 Digimon card with [Machine] or [Cyborg] in its traits in your hand to ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【登場時】自分の手札から、特徴に「マシーン型」か「サイボーグ型」を持つデジモンカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【登場時】從我方手牌中，廢除1張擁有「機械型」或「生化型」特徴的數碼寶貝卡，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【登场时】可从我方的手牌中丢弃1张拥有“机械型”或“改造型”特征的数码宝贝卡牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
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

    // A [Machine]-trait Digimon card — a valid trash cost.
    static MACHINE_DGM: CardDef = CardDef {
        number: "T-MCH",
        name: "マッハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // A [Cyborg]-trait Digimon card — also a valid trash cost.
    static CYBORG_DGM: CardDef = CardDef {
        number: "T-CYB",
        name: "Cybmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A non-Machine/Cyborg card — NOT eligible.
    static PLAIN: CardDef = CardDef {
        number: "T-P",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };

    // [On Play]: trash the [Cyborg] hand card → draw 2.
    #[test]
    fn on_play_trashes_cyborg_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &MACHINE_DGM, &CYBORG_DGM, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX1-045".into(), "T-CYB".into(), "T-P".into()];
        g.players[0].deck = vec!["T-P".into(), "T-P".into(), "T-P".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The filtered candidate list has exactly the [Cyborg] card — pick index 0.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-CYB"),
            "the [Cyborg] card was trashed"
        );
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-P").count(),
            3,
            "drew 2 (1 kept + 2 drawn)"
        );
    }

    // No eligible hand card → the clause is skipped entirely (no draw, no gate hang).
    #[test]
    fn no_eligible_card_skips() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX1-045".into(), "T-P".into()];
        g.players[0].deck = vec!["T-P".into(), "T-P".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 2, "no draw — nothing to trash");
    }

    // Declining the gate draws nothing and trashes nothing.
    #[test]
    fn declining_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &MACHINE_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX1-045".into(), "T-MCH".into()];
        g.players[0].deck = vec!["T-MCH".into(), "T-MCH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MCH"),
            "the [Machine] card stayed in hand"
        );
        assert_eq!(c.players[0].deck.len(), 2, "no draw on decline");
    }
}
