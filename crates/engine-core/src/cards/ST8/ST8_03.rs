//! ST8-03 Dracomon（ドラコモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Dragon].
//! Digivolve: cost 0 from a Lv.2 Blue.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Dramon] in
//!         its name among them to your hand. Place the remaining cards at the bottom of your
//!         deck in any order.
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::st8_03 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st8_03::ADD_DRAMON;

fn reveal_three(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // "Add 1 ... among them": mandatory pick of exactly 1 (forced when only one matches, no-op
            // pause when none do).
            let to_hand_offsets = pick_cards_from_revealed_where(
                ctx,
                &reveal,
                |d| d.is_digimon_card() && d.matches_name(&query::NAME_CONTAINS_1),
                1,
                1,
                &ADD_DRAMON,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST8-03",
    name: "ドラコモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Rookie,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[crate::TypeTrait::DRAGON],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Dramon] in its name among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ドラモン」を含むデジモンカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「龍獸」的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“龙兽”的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_three(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A "[Dramon]" Digimon (name contains "dramon") and two non-matching fillers.
    static DRA: CardDef = CardDef {
        number: "T-DRA",
        name: "コアドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A Digimon WITHOUT "dramon" in its name — must not be addable.
    static AGU: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn setup(deck: &[&str]) -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &DRA, &AGU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for the cost-3 play
        g.players[0].hand = vec!["ST8-03".into()];
        g.players[0].deck = deck.iter().map(|c| c.to_string()).map(Into::into).collect();
        (reg, g)
    }

    #[test]
    fn adds_the_sole_dramon_digimon_to_hand_rest_to_bottom() {
        // deck index 0 = bottom, last = top. Top-3 window: T-AGU (top), T-DRA, T-AGU.
        let (reg, g) = setup(&["T-AGU", "T-AGU", "T-DRA", "T-AGU"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // The single [Dramon] candidate (index 0) is the forced add-to-hand pick.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-DRA")); // added to hand
        assert_eq!(c.players[0].deck.len(), 3); // 1 below the window + 2 non-matches to bottom
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-DRA".to_string())
        );
    }

    #[test]
    fn no_dramon_in_window_adds_nothing() {
        // Top-3 are all Agumon (no "dramon"): nothing added, all three placed at the bottom.
        let (reg, g) = setup(&["T-AGU", "T-AGU", "T-AGU"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty()); // nothing added
        assert_eq!(c.players[0].deck.len(), 3);
    }

    #[test]
    fn two_dramon_candidates_is_a_choice() {
        let (reg, g) = setup(&["T-AGU", "T-DRA", "T-DRA"]);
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
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-DRA").count(),
            1
        );
        assert_eq!(c.players[0].deck.len(), 2);
    }
}
