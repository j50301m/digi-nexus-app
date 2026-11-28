//! ST4-03 Tentomon（テントモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Insectoid], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Green.
//! Effect: [On Play] Reveal the top card of your deck. If it's a green Digimon card, add it
//!         to your hand. Otherwise, place it at the bottom of your deck.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn reveal_top_to_hand_or_bottom(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        1,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            if revealed.is_empty() {
                return Ok(Outcome::Nothing); // empty deck — nothing to reveal
            }
            let to_hand_offsets = revealed_offsets_where(&revealed, |c| {
                c.is_digimon_card() && c.has_color(Color::Green)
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
    number: "ST4-03",
    name: "テントモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::INSECTOID],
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
            "[On Play] Reveal the top card of your deck. If it's a green Digimon card, add it to your hand. Otherwise, place it at the bottom of your deck.",
            "【登場時】自分のデッキの上から1枚オープンする。そのカードが緑のデジモンカードなら手札に加える。残ったカードはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開1張卡片。若是綠色的數碼寶貝卡則將其加入手牌。其餘卡片依任意順序放回卡組下面。",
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
            run: |ctx| reveal_top_to_hand_or_bottom(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_DIGI: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED_DIGI: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // Returns the committed game after Tentomon's [On Play] resolves. `extras` are the
    // deck cards below the revealed `top` (deck top = the LAST `Vec` element).
    fn play_with_top(top: &str, extras: &[&str]) -> Game {
        let reg = Registry::new(vec![&CARD, &GREEN_DIGI, &RED_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom so the cost-3 play doesn't end the turn
        g.players[0].hand = vec!["ST4-03".into()];
        let mut deck: Vec<CardId> = extras.iter().map(|c| c.to_string()).collect();
        deck.push(top.to_string());
        g.players[0].deck = (deck).into_iter().map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        e.committed().clone()
    }

    #[test]
    fn green_digimon_top_goes_to_hand() {
        let c = play_with_top("T-GRN", &["T-RED"]);
        assert!(c.players[0].hand.iter().any(|x| x == "T-GRN")); // added to hand
        assert_eq!(c.players[0].deck, vec!["T-RED".to_string()]); // top consumed, bottom untouched
    }

    #[test]
    fn non_green_digimon_top_goes_to_bottom() {
        // Red Digimon top → bottom of deck (index 0), the rest stays above it.
        let c = play_with_top("T-RED", &["T-GRN"]);
        assert!(!c.players[0].hand.iter().any(|x| x == "T-RED")); // NOT added to hand
        // T-RED moved under T-GRN: deck bottom (index 0) = T-RED, top = T-GRN.
        assert_eq!(
            c.players[0].deck,
            vec!["T-RED".to_string(), "T-GRN".to_string()]
        );
    }
}
