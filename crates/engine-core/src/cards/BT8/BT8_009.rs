//! BT8-009 Hawkmon（ホークモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Avian], Free.
//! Digivolve: Red/Yellow Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 2-color red card among them to your
//!         hand. Place the remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1698, Q1699, §8-1-2-1.

use crate::cards::prelude::*;

/// "a 2-color red card": exactly two PRINTED colours, one of which is Red (Q1698 — any card type).
fn colors_2_red(c: &impl CardFacts) -> bool {
    c.printed_colors().len() == 2 && c.printed_colors().contains(&Color::Red)
}

fn on_play_reveal_add(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed(ctx, &revealed, colors_2_red)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-009",
    name: "ホークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
    ],
    traits: &[crate::TypeTrait::AVIAN],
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 2-color red card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の赤を含む2色のカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中1張含有紅色的2色卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张包含红色的2色卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal_add(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red/yellow 2-colour Digimon — qualifies.
    static RED_YELLOW: CardDef = CardDef {
        number: "T-RY",
        name: "RedYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A red/blue 2-colour OPTION — qualifies (Q1698: a 2-colour Option counts).
    static RED_BLUE_OPT: CardDef = CardDef {
        number: "T-RBO",
        name: "RedBlueOpt",
        card_type: CardType::Option,
        colors: &[Color::Red, Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A MONO-red card — only one colour, so NOT "2-color red".
    static MONO_RED: CardDef = CardDef {
        number: "T-MR",
        name: "MonoRedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue/yellow 2-colour card — two colours but NO red.
    static BLUE_YELLOW: CardDef = CardDef {
        number: "T-BY",
        name: "BlueYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    #[test]
    fn colors_2_red_predicate() {
        assert!(colors_2_red(&RED_YELLOW), "red/yellow → 2-colour red");
        assert!(
            colors_2_red(&RED_BLUE_OPT),
            "red/blue Option → 2-colour red (Q1698)"
        );
        assert!(!colors_2_red(&MONO_RED), "mono-red is 1 colour");
        assert!(!colors_2_red(&BLUE_YELLOW), "blue/yellow has no red");
    }

    // [On Play]: reveal top 4, add the single 2-colour-red card; the rest go to the deck bottom.
    #[test]
    fn on_play_adds_two_colour_red_card() {
        let reg = Registry::new(vec![&CARD, &RED_YELLOW, &MONO_RED, &BLUE_YELLOW]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT8-009".into()];
        // Deck (index 0 = bottom). Top 4 (tail-first) = [RY(0), MONO(1), BLUE_YELLOW(2), MONO(3)].
        g.players[0].deck = vec!["T-MR".into(), "T-BY".into(), "T-MR".into(), "T-RY".into()];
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the red/yellow card is offered (the mono-red + blue/yellow aren't candidates).
                    assert_eq!(options, vec!["T-RY".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RY"),
            "the 2-colour-red card was added"
        );
        // The other 3 revealed cards went to the deck bottom (deck still holds them, not the trash).
        assert!(
            c.players[0].trash.is_empty(),
            "nothing trashed (rest → deck bottom)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "3 revealed cards returned to the deck bottom"
        );
    }

    // [On Play] with NO 2-colour-red card revealed: no add, the whole top 4 returns to the deck bottom.
    #[test]
    fn on_play_no_candidate_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &MONO_RED, &BLUE_YELLOW]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT8-009".into()];
        g.players[0].deck = vec!["T-MR".into(), "T-BY".into(), "T-MR".into(), "T-BY".into()];
        let mut e = Engine::new(g, &reg);
        // No candidate → no decision raised at all.
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "Hawkmon left the hand; nothing added"
        );
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "all 4 revealed returned to the deck bottom"
        );
    }
}
