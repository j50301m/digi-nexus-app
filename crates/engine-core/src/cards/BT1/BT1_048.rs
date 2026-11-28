//! BT1-048 Patamon（パタモン） — Yellow Lv.3 Digimon, DP 2000, play cost 3, Rookie, [Mammal].
//! Digivolve: cost 0 from a Lv.2 Yellow.
//! Effect: [On Play] Reveal 4 cards from the top of your deck. Add all yellow Tamer cards among
//!         them to your hand. Place the remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn on_play_reveal_4(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Every revealed yellow Tamer (offset 0 = deck top = last Vec element).
            let to_hand_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, |d| {
                d.card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Yellow)
            });
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-048",
    name: "パタモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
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
    }],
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
            "[On Play] Reveal 4 cards from the top of your deck. Add all yellow Tamer cards among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の黄のテイマーカード全てを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中的黃色馴獸師卡全數加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中的所有黄色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal_4(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YTAMER: CardDef = CardDef {
        number: "T-YTMR",
        name: "Ytamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RTAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Rtamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn on_play_adds_all_yellow_tamers_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &YTAMER, &RTAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT1-048".into()];
        // Deck (top = last): top 4 are YTAMER, RTAMER, YTAMER, FILL. Below them: a leftover card.
        // Vec order [bottom..top]: ["F-LEFT", FILL, YTAMER, RTAMER, YTAMER].
        g.players[0].deck = vec![
            "F-LEFT".into(),
            "T-FILL".into(),
            "T-YTMR".into(),
            "T-RTMR".into(),
            "T-YTMR".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        // Both yellow Tamers added to hand; the red Tamer + FILL NOT.
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-YTMR").count(),
            2
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-RTMR"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-FILL"));
        // The remaining 2 revealed (RTAMER, FILL) went to the deck bottom; F-LEFT untouched below.
        assert_eq!(c.players[0].deck.len(), 3); // 5 − 2 added = 3
    }
}
