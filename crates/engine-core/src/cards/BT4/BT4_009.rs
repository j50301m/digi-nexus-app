//! BT4-009 Flamemon（フレイモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Hybrid, [Wizard], Variable.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Hybrid] in its
//!         form and/or 1 red Tamer card among them to your hand. Place the remaining cards at the
//!         bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1156.

use crate::card_query::catalog::bt4_009 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt4_009::GROUP_HYBRID_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt4_009::GROUP_RED_TAMER;

use crate::decision::prompt::catalog::bt4_009::REVEAL_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // The full revealed set in display order (index 0 = top of deck = deck offset 0); the index
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_HYBRID_DIGIMON.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Digimon && d.matches_trait(&query::TRAIT_EXACT_1)
                    }),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_RED_TAMER.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Red)
                    }),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-009",
    name: "フレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Hybrid] in its form and/or 1 red Tamer card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「ハイブリッド体」を持つデジモンカードと赤のテイマーカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「混合體」特徵的數碼寶貝卡及紅色馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“混合体”特征的数码宝贝卡牌和1张红色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        form: Form::Rookie,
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
        g.players[0].hand = vec!["BT4-009".into()];
        // Deck top = Vec tail; push so the first three (top→down) are deck[..].
        g.players[0].deck = deck
            .iter()
            .rev()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }

    #[test]
    fn adds_one_hybrid_and_one_red_tamer() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &RED_TAMER, &FILLER]);
        // Top 3 = HYBRID, RED_TAMER, FILLER (offsets 0,1,2).
        let g = game_with_deck(&["T-HYB", "T-RTMR", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Forced add of both eligible (offsets 0 and 1).
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-HYB"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-RTMR"));
        // FILLER (offset 2) went to the deck BOTTOM (index 0).
        assert_eq!(
            c.players[0].deck.first().map(|card| card.number()),
            Some(&"T-FILL".to_string())
        );
    }

    #[test]
    fn adds_only_the_hybrid_when_no_red_tamer() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &FILLER]);
        // Top 3 = HYBRID, FILLER, FILLER — only the Hybrid group has an option (Q1156: either alone ok).
        let g = game_with_deck(&["T-HYB", "T-FILL", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-HYB"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-RTMR"));
    }
}
