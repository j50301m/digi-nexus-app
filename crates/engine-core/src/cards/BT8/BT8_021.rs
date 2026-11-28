//! BT8-021 Veemon（ブイモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mini Dragon], Free.
//! Digivolve: Blue Lv.2: Cost 0 / Green Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 2-color red card among them to
//!         your hand. Place the remaining cards at the bottom of your deck in any order.
//!         (Oracle: the add is a 2-color BLUE card — "Reveal the top 4 … Add 1 2-color blue card".)
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1711, Q1712.

use crate::cards::prelude::*;

/// "a 2-color blue card" — exactly two printed colours, one of them blue (Q1711: any card type;
/// Q1712: printed colours only).
fn two_color_blue(r: &RevealedCard) -> bool {
    r.printed_colors().len() == 2 && r.has_color(Color::Blue)
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed(ctx, &revealed, two_color_blue)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-021",
    name: "ブイモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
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
        DigivolveReq {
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
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON],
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 2-color blue card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の青を含む2色のカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中1張含有藍色的2色卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张包含蓝色的2色卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 2-colour blue card (blue/green) — a valid add target.
    static BLUEGREEN: CardDef = CardDef {
        number: "T-BG",
        name: "BlueGreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A mono-blue card — NOT 2-colour, so not a candidate.
    static MONOBLUE: CardDef = CardDef {
        number: "T-MB",
        name: "MonoBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 2-colour card WITHOUT blue (red/yellow) — not a candidate.
    static REDYELLOW: CardDef = CardDef {
        number: "T-RY",
        name: "RedYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A 2-colour blue OPTION (Q1711) — also a valid add target.
    static BLUE_OPT: CardDef = CardDef {
        number: "T-BO",
        name: "BlueOptmon",
        card_type: CardType::Option,
        colors: &[Color::Blue, Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    #[test]
    fn on_play_adds_the_two_color_blue_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &BLUEGREEN, &MONOBLUE, &REDYELLOW, &BLUE_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT8-021".into()];
        // Deck tail (= top) order: top..= [BLUEGREEN, MONOBLUE, REDYELLOW, BLUE_OPT] over a filler.
        g.players[0].deck = vec![
            "T-MB".into(), // Bottom filler stays in the deck.
            "T-BO".into(), // top-4 offset 3
            "T-RY".into(), // offset 2
            "T-MB".into(), // offset 1
            "T-BG".into(), // offset 0 = top
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // Two candidates: BLUEGREEN (offset 0) and BLUE_OPT (offset 3). Pick the first option.
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        // BLUEGREEN added to hand (the chosen candidate; BT8-021 itself left the hand on play).
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BG".to_string()),
            "2-colour blue card added to hand"
        );
        // The other 3 revealed went to the deck bottom (deck head); none trashed.
        assert!(c.players[0].trash.is_empty(), "reveal-add never trashes");
    }

    #[test]
    fn no_candidate_reveals_and_bottoms_all() {
        // Top 4 has no 2-colour blue card → no add, all 4 go to the deck bottom.
        let reg = Registry::new(vec![&CARD, &MONOBLUE, &REDYELLOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT8-021".into()];
        g.players[0].deck = vec!["T-MB".into(), "T-RY".into(), "T-MB".into(), "T-RY".into()];
        let mut e = Engine::new(g, &reg);
        // No candidate ⇒ no decision at all (the reveal-add resolves with no pick).
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "all 4 returned to the deck (none added)"
        );
        // Hand: started 1 (Veemon), played it ⇒ 0; nothing added.
        assert!(
            c.players[0].hand.is_empty(),
            "Veemon left the hand on play; nothing added"
        );
    }
}
