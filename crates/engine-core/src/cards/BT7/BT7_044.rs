//! BT7-044 Betamon（ベタモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Amphibian], Virus.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 green level 4 Digimon card or 1 green
//!         Tamer card among them to your hand. Place the remaining cards at the bottom of your deck
//!         in any order.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_044::ADD_PROMPT;

/// "1 green level 4 Digimon card OR 1 green Tamer card" — the single OR-predicate the add picks from.
fn green_lv4_digimon_or_green_tamer(r: &RevealedCard) -> bool {
    r.has_color(Color::Green)
        && (r.is_digimon_card() && r.is_level(4) || r.card_type() == CardType::Tamer)
}

fn on_play(ctx: &Ctx) -> RunResult {
    // Mandatory add of exactly 1 (forced when one matches); none → add nothing.
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let to_hand_offsets: Vec<DeckOffset> = pick_one_revealed_where(
                ctx,
                &revealed,
                green_lv4_digimon_or_green_tamer,
                &ADD_PROMPT,
            )?
            .into_iter()
            .collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-044",
    name: "ベタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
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
    traits: &[crate::TypeTrait::AMPHIBIAN],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 green level 4 Digimon card or 1 green Tamer card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の緑のLv.4のデジモンカードか緑のテイマーカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張綠色Lv.4的數碼寶貝卡或綠色的馴獸師卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张Lv.4的绿色数码宝贝卡牌或绿色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTMR",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3), // wrong level — not a candidate
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn game_with_deck(deck: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT7-044".into()];
        // Deck top = Vec tail; push reversed so the first three (top→down) are deck[..].
        g.players[0].deck = deck
            .iter()
            .rev()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }

    // Both a green Lv.4 Digimon and a green Tamer are revealed → add exactly ONE (player's choice).
    #[test]
    fn adds_one_of_either_category() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &GREEN_TAMER, &FILLER]);
        // Top 3 = GREEN4 (offset0), GREEN_TAMER (offset1), FILLER (offset2).
        let g = game_with_deck(&["T-G4", "T-GTMR", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Two candidates (offsets 0,1) — pick exactly one (the Tamer at candidate index 1).
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GTMR"),
            "the Tamer was added"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-G4"),
            "only ONE card added"
        );
        // The two unchosen revealed cards went to the deck bottom (indices 0,1).
        assert!(c.players[0].deck.iter().take(2).any(|x| x == "T-G4"));
    }

    // A green Lv.3 (wrong level) and a FILLER → no candidate → add nothing, all 3 to the bottom.
    #[test]
    fn no_candidate_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &FILLER]);
        let g = game_with_deck(&["T-G3", "T-FILL", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        // No matching candidate → the reveal resolves with no add and no pause.
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "nothing added");
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "all three revealed cards returned to the deck"
        );
    }
}
