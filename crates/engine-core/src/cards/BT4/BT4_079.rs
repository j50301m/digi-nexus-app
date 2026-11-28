//! BT4-079 Labramon（ラブラモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beast], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Purple.
//! Effect: [On Play] Trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Play]` "＜Draw 1＞ then trash 1 in hand" = the shared `common::draw_one_then_trash_one`
//! body (the just-drawn card is included among the trashable candidates; the helper carries its
//! own labeled trash prompt).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-079",
    name: "ラブラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEAST],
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
            "[On Play] Trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
            "【登場時】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
            "【登場時】《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方1張手牌。",
            "【登场时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| draw_one_then_trash_one(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DRAWN: CardDef = CardDef {
        number: "T-DRW",
        name: "Drawnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HELD: CardDef = CardDef {
        number: "T-HLD",
        name: "Heldmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn on_play_draws_then_trashes_one() {
        let reg = Registry::new(vec![&CARD, &DRAWN, &HELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT4-079".into(), "T-HLD".into()];
        g.players[0].deck = vec!["T-DRW".into()]; // deck top = the drawn card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Trash the held card (whichever index it ends up at).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Exactly one card was trashed (the draw + trash net out to the same hand size minus the
        // played Labramon), and the deck top was drawn.
        assert!(c.players[0].deck.is_empty(), "drew the deck top");
        assert_eq!(c.players[0].trash.len(), 1, "trashed exactly 1 hand card");
    }

    // The two-step form does not add a window: `resolve_then` runs both steps inside one
    // `run_effect`, and step 1 (the draw) asks nothing. One question, and its options are the hand
    // the draw produced — the just-drawn card included (§15-1-6 order, Q1795).
    #[test]
    fn draw_then_trash_still_asks_exactly_once() {
        let reg = Registry::new(vec![&CARD, &DRAWN, &HELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT4-079".into(), "T-HLD".into()];
        g.players[0].deck = vec!["T-DRW".into(), "T-DRW".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut asked = Vec::new();
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            asked.push(kind.clone());
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            asked.len(),
            1,
            "one window, as before the effect became two steps"
        );
        match &asked[0] {
            DecisionKind::ChooseCards {
                options, min, max, ..
            } => {
                assert_eq!((*min, *max), (1, 1));
                assert_eq!(options.as_slice(), ["T-HLD", "T-DRW"], "the post-draw hand");
            }
            other => panic!("expected the trash pick, got {other:?}"),
        }
    }
}
