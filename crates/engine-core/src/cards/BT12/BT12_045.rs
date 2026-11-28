//! BT12-045 EbiBurgamon（エビバーガモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Food], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top card of your deck. Add it to your hand if it's a green Digimon
//!           card. Place the rest at the bottom of your deck.
//! Inherited: (none)
//! Security: (none)
//!
//! - `[On Play]`: reveal the top card; if it is a GREEN Digimon, add it to hand, else it goes to the
//!   bottom of the deck ("place the rest at the bottom"). No player choice — the predicate decides
//!   (N=1, mandatory-as-matching), so a single the owned reveal batch.

use crate::cards::prelude::*;

fn green_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card() && r.has_color(Color::Green)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.deck_len(p) == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::reveal(
        p,
        1,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let to_hand_offsets = revealed_offsets_where(&reveal, green_digimon);
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-045",
    name: "エビバーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FOOD],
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
            "[On Play] Reveal the top card of your deck. Add it to your hand if it's a green Digimon card. Place the rest at the bottom of your deck.",
            "【登場時】自分のデッキの上から1枚オープンする。そのカードが緑のデジモンカードなら手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開1張卡片。若該張卡片是綠色數碼寶貝卡便加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的1张卡牌。若翻开的卡牌为绿色数码宝贝卡牌时将其加入手牌。剩余的卡牌放回到卡组最下方。",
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

    static GREEN_DIGI: CardDef = CardDef {
        number: "T-GD",
        name: "Greendigi",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED_DIGI: CardDef = CardDef {
        number: "T-RD",
        name: "Reddigi",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // Top is a green Digimon → added to hand.
    #[test]
    fn green_digimon_top_added_to_hand() {
        let reg = Registry::new(vec![&CARD, &GREEN_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT12-045".into()];
        g.players[0].deck = vec!["T-GD".into()]; // tail = top
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GD".to_string()),
            "green Digimon added"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "deck emptied (card moved to hand)"
        );
    }

    // Top is a RED Digimon → goes to deck bottom (NOT trashed, NOT to hand).
    #[test]
    fn non_green_top_goes_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &RED_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT12-045".into()];
        g.players[0].deck = vec!["T-RD".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RD".to_string()),
            "red Digimon NOT added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-RD".to_string()),
            "stays in deck (bottom)"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-RD".to_string()),
            "NOT trashed"
        );
    }
}
