//! BT5-049 Kiwimon（キウイモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion, [Ancient Bird], Data.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [On Play] Reveal 3 cards from the top of your deck. Add all Digimon cards with
//!         ＜Digisorption＞ among them to your hand. Place the remaining cards at the bottom of your
//!         deck in any order.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last `Vec` element; `o < look <= len` ⇒ index safe. Add EVERY
            // matching offset (mass auto-add — no player choice, "add all").
            let to_hand_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, |d| {
                d.card_type() == CardType::Digimon && d.has_digisorption()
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
    number: "BT5-049",
    name: "キウイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::ANCIENT_BIRD],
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
            "[On Play] Reveal 3 cards from the top of your deck. Add all Digimon cards with ＜Digisorption＞ among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の≪吸収進化≫を持つデジモンカード全てを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中持有《吸收進化》的數碼寶貝卡全數加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中所有拥有《吸收进化》效果的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    // Two ＜Digisorption＞ Digimon and one plain Digimon among the revealed 3.
    static DS1: CardDef = CardDef {
        number: "T-DS1",
        name: "Digisorp1",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Digisorption(-3)],
        ..CardDef::EMPTY
    };
    static DS2: CardDef = CardDef {
        number: "T-DS2",
        name: "Digisorp2",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Digisorption(-2)],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: reveal 3 (DS1, DS2, PLAIN). Both ＜Digisorption＞ cards are added (mass, no pick);
    // the plain card goes to the deck bottom.
    #[test]
    fn adds_all_digisorption_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &DS1, &DS2, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT5-049".into()];
        // top→bottom: offsets 0/1/2 = DS1/DS2/PLAIN.
        g.players[0].deck = vec!["T-PLN".into(), "T-DS2".into(), "T-DS1".into()];
        let mut e = Engine::new(g, &reg);
        // No decision — mass auto-add resolves directly.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DS1"),
            "added Digisorption #1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DS2"),
            "added Digisorption #2"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PLN"),
            "plain card NOT added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|s| s.as_str()),
            Some("T-PLN"),
            "rest to bottom"
        );
    }
}
