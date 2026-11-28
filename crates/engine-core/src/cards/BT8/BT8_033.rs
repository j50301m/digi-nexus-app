//! BT8-033 Armadillomon（アルマジモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Free.
//! Digivolve: Yellow/Blue Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 2-color yellow card among them to
//!         your hand. Place the remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §2-2, §8-1-2-1.

use crate::cards::prelude::*;

/// "a 2-color yellow card" — printed colours include Yellow AND there are ≥2 DISTINCT colours.
/// (A card has no duplicate printed colours, so `len() >= 2` is the "2-colour" test; the §2-2 read
/// is over PRINTED colours — a zone card has no instance to layer "also treated as" onto.)
/// Q1723: a 2-colour OPTION card whose colours include yellow IS a valid add target — so NO
/// card-type restriction here. Q1724: a card with a "this Digimon is also treated as yellow" effect
/// is NOT counted (effects don't activate for cards revealed from the deck — only PRINTED colours
/// matter), which reading `def.colors` already honours.
fn two_color_yellow(c: &impl CardFacts) -> bool {
    c.printed_colors().contains(&Color::Yellow) && c.printed_colors().len() >= 2
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed(ctx, &revealed, two_color_yellow)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-033",
    name: "アルマジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    // oracle: "YellowBlue 0 from Lv.2" — a Lv.2 source of EITHER colour (§8-1-2-1 OR).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        },
        DigivolveReq {
            colors: &[Color::Blue],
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
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL],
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 2-color yellow card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の黄を含む2色のカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中1張含有黃色的2色卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张包含黄色的2色卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    // A 2-colour (yellow+blue) card — a valid add target.
    static YB: CardDef = CardDef {
        number: "T-YB",
        name: "YellowBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A mono-YELLOW card — NOT a "2-color yellow card" (only 1 colour).
    static MONO_Y: CardDef = CardDef {
        number: "T-MY",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 2-colour card WITHOUT yellow (blue+green) — not a target ("yellow" required).
    static BG: CardDef = CardDef {
        number: "T-BG",
        name: "BlueGreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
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

    // [On Play]: one 2-colour-yellow card among the top 4 → added to hand; the other 3 to the deck
    // bottom in revealed order (one owned reveal routing op).
    #[test]
    fn on_play_adds_two_color_yellow_rest_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &YB, &MONO_Y, &BG, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT8-033".into()];
        // tail = top: top4 (top→down) = T-YB(o0), T-MY(o1), T-BG(o2), T-F(o3); B0 stays below.
        g.players[0].deck = vec![
            "B0".into(),
            "T-F".into(),
            "T-BG".into(),
            "T-MY".into(),
            "T-YB".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        // Sole candidate (T-YB) → still prompts; index 0 of the candidate list.
        r = resume_with_reveal_order(&mut e, Answer::Indices(vec![0]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YB".to_string()),
            "the 2-colour-yellow card was added"
        );
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-YB".to_string()),
            "it left the deck"
        );
        // The other three revealed cards went BELOW B0 (the deck bottom = `Vec` head). After
        // popping the top 4, only B0 remained; the 3 returned cards land at the very bottom in
        // revealed top→bottom order (T-MY, T-BG, T-F), so B0 is now the deck TOP (`Vec` tail).
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "1 of 5 to hand, 4 remain in deck"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-F", "T-BG", "T-MY", "B0"],
            "the 3 returned cards sit beneath B0 at the deck bottom (B0 ends up on top)"
        );
    }

    // [On Play] with no 2-colour-yellow card among the top 4: nothing is added; all four return to
    // the deck bottom (no decision).
    #[test]
    fn on_play_no_candidate_returns_all_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &MONO_Y, &BG, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT8-033".into()];
        g.players[0].deck = vec!["T-MY".into(), "T-BG".into(), "T-F".into(), "T-MY".into()];
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no candidate → no pick"
        );
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x != "BT8-033"),
            "nothing added to hand"
        );
        assert_eq!(
            c.players[0].deck.len(),
            before,
            "all four cards stayed in the deck"
        );
    }

    // Q1723: a 2-colour Option card whose colours include yellow is a valid add target.
    static YB_OPTION: CardDef = CardDef {
        number: "T-YBO",
        name: "YellowBlue Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow, Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn on_play_can_add_a_two_color_yellow_option_q1723() {
        let reg = Registry::new(vec![&CARD, &YB_OPTION, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT8-033".into()];
        // top4: T-YBO(o0), T-F(o1), T-F(o2), T-F(o3).
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-F".into(), "T-YBO".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YBO".to_string()),
            "a 2-colour-yellow Option is addable (Q1723)"
        );
    }

    #[test]
    fn predicate_only_accepts_two_color_cards_with_yellow() {
        assert!(two_color_yellow(&YB), "yellow + a second colour");
        assert!(two_color_yellow(&YB_OPTION), "an Option counts too (Q1723)");
        assert!(!two_color_yellow(&MONO_Y), "mono-yellow is not 2-colour");
        assert!(!two_color_yellow(&BG), "2-colour but no yellow");
    }
}
