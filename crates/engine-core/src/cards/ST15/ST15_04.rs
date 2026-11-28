//! ST15-04 Solarmon（ソーラーモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Machine], Vaccine.
//! Digivolve: black Lv.2 cost 0.
//! Effect: [On Play] Reveal the top card of your deck. If it's a black card, add it to your hand.
//!         Trash the rest.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn reveal_top_to_hand_or_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        1,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            if revealed.is_empty() {
                return Ok(Outcome::Nothing); // empty deck — nothing to reveal
            }
            // offset 0 = the very top: black → hand, else it falls into the "rest" and is trashed.
            let to_hand_offsets = revealed_offsets_where(&revealed, |c| c.has_color(Color::Black));
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::Trash,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST15-04",
    name: "ソーラーモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::MACHINE],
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
            "[On Play] Reveal the top card of your deck. If it's a black card, add it to your hand. Trash the rest.",
            "【登場時】自分のデッキの上から1枚オープンする。そのカードが黒のカードなら手札に加える。残りは破棄する。",
            "【登場時】從我方卡組最上面翻開1張卡片。若該張卡片是黑色卡片便加入手牌。廢除其餘卡片。",
            "【登场时】翻开我方卡组最上方的1张卡牌。若翻开的卡牌为黑色卡牌则将其加入手牌。剩余的卡牌丢弃。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_top_to_hand_or_trash(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK_DIGI: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A black NON-Digimon (Option) — proves "a black card" is colour-only, not Digimon-gated.
    static BLACK_OPT: CardDef = CardDef {
        number: "T-BLKOPT",
        name: "BlackOpt",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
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

    // Returns the committed game after Solarmon's [On Play] resolves. `extras` are the deck cards
    // below the revealed `top` (deck top = the LAST `Vec` element).
    fn play_with_top(top: &str, extras: &[&str]) -> Game {
        let reg = Registry::new(vec![&CARD, &BLACK_DIGI, &BLACK_OPT, &RED_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom so the cost-3 play doesn't end the turn
        g.players[0].hand = vec!["ST15-04".into()];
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
    fn black_digimon_top_goes_to_hand() {
        let c = play_with_top("T-BLK", &["T-RED"]);
        assert!(c.players[0].hand.iter().any(|x| x == "T-BLK")); // added to hand
        assert!(!c.players[0].trash.iter().any(|x| x == "T-BLK")); // not trashed
        assert_eq!(c.players[0].deck, vec!["T-RED".to_string()]); // top consumed, rest of deck intact
    }

    #[test]
    fn black_non_digimon_top_also_goes_to_hand() {
        // "a black card" is colour-only — a black Option still qualifies.
        let c = play_with_top("T-BLKOPT", &["T-RED"]);
        assert!(c.players[0].hand.iter().any(|x| x == "T-BLKOPT")); // added to hand
        assert_eq!(c.players[0].deck, vec!["T-RED".to_string()]);
    }

    #[test]
    fn non_black_top_is_trashed() {
        let c = play_with_top("T-RED", &["T-BLK"]);
        assert!(!c.players[0].hand.iter().any(|x| x == "T-RED")); // NOT added to hand
        assert!(c.players[0].trash.iter().any(|x| x == "T-RED")); // trashed
        assert_eq!(c.players[0].deck, vec!["T-BLK".to_string()]); // the card below stays on top
    }

    #[test]
    fn empty_deck_is_a_noop() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["ST15-04".into()];
        // no deck
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].trash.iter().all(|x| x != "ST15-04")); // Solarmon hit the field, not trash
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST15-04".to_string()])
        );
    }
}
