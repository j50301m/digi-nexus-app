//! BT8-046 Terriermon（テリアモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beast], Vaccine.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [On Play] You may reveal the top 5 cards of your deck. Add 1 card with [Gargomon] or
//!         [Rapidmon] in its name among them to your hand. Place the remaining cards at the bottom
//!         of your deck in any order.
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt8_046 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_046::REVEAL_GATE;

/// "[Gargomon] OR [Rapidmon] in its name" — the OR predicate (alias-aware §A7 name view).
fn gargomon_or_rapidmon(r: &RevealedCard) -> bool {
    r.matches_name(&query::NAME_CONTAINS_GARGOMON) || r.matches_name(&query::NAME_CONTAINS_RAPIDMON)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    // The entire reveal is "you may" — gate first, no reveal at all on decline.
    ctx.activate_selection(&REVEAL_GATE, |ctx| {
        Ok(Outcome::reveal(
            ctx.controller,
            5,
            RevealRemainder::DeckBottom,
            move |ctx, batch| {
                let revealed = ctx.revealed(&batch);
                let chosen = pick_one_revealed(ctx, &revealed, gargomon_or_rapidmon)?;
                Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                    rest: RevealRemainder::DeckBottom,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-046",
    name: "テリアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
            "[On Play] You may reveal the top 5 cards of your deck. Add 1 card with [Gargomon] or [Rapidmon] in its name among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から5枚オープンできる。その中の名称に「ガルゴモン」か「ラピッドモン」を含むカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面可翻開5張卡片。將其中1張名稱包含「加魯哥獸」或「拉比獸」的卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】可以翻开我方卡组最上方的5张卡牌。将其中1张名称中包含“加鲁哥兽”或“拉比兽”的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARGOMON: CardDef = CardDef {
        number: "T-GAR",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RAPIDMON: CardDef = CardDef {
        number: "T-RAP",
        name: "ラピッドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn game_with_deck(deck: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT8-046".into()];
        // Deck top = Vec tail; push reversed so the first listed is the deck top (offset 0).
        g.players[0].deck = deck
            .iter()
            .rev()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }

    // [On Play]: opt in, reveal 5, add the [Gargomon] (offset 0); the rest go to the deck bottom.
    #[test]
    fn reveals_and_adds_a_gargomon() {
        let reg = Registry::new(vec![&CARD, &GARGOMON, &FILLER]);
        // Top 5 = GARGOMON, FILLER×4.
        let g = game_with_deck(&["T-GAR", "T-FILL", "T-FILL", "T-FILL", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // opt in
        // Only one match (offset 0) → forced add.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GAR"),
            "Gargomon added to hand"
        );
        // A FILLER (offset 1..4) went to the deck BOTTOM (index 0).
        assert_eq!(
            c.players[0].deck.first().map(|card| card.number()),
            Some(&"T-FILL".to_string())
        );
    }

    // Either name qualifies (Q-style: [Gargomon] OR [Rapidmon]); here only [Rapidmon] is present.
    #[test]
    fn adds_a_rapidmon_when_only_rapidmon_present() {
        let reg = Registry::new(vec![&CARD, &RAPIDMON, &FILLER]);
        let g = game_with_deck(&["T-FILL", "T-RAP", "T-FILL", "T-FILL", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        ); // [Rapidmon] at revealed offset 1 → only match
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RAP"),
            "Rapidmon added to hand"
        );
    }

    // "You may" decline → no reveal at all; the deck is untouched.
    #[test]
    fn declining_does_not_reveal() {
        let reg = Registry::new(vec![&CARD, &GARGOMON, &FILLER]);
        let mut g = game_with_deck(&["T-GAR", "T-FILL", "T-FILL", "T-FILL", "T-FILL"]);
        g.ensure_card_ids();
        let deck_before = g.players[0].deck.clone();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-GAR"),
            "nothing added"
        );
        assert_eq!(c.players[0].deck, deck_before, "deck untouched (no reveal)");
    }

    // No matching card among the revealed 5 → the add is skipped; all 5 go to the deck bottom.
    #[test]
    fn no_match_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let g = game_with_deck(&["T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // opt in → no candidate → no add pick → resolves immediately.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Bool(true)),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().all(|x| x != "T-FILL"),
            "nothing added to hand"
        );
        assert_eq!(
            c.players[0].deck.len(),
            5,
            "all 5 returned to the deck bottom"
        );
    }
}
