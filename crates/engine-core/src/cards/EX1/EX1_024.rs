//! EX1-024 Patamon（パタモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Data.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Angel],
//!         [Archangel], or [Three Great Angels] in its traits among them to your hand. Place the
//!         remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Play]` (ST9-02 reveal-add-rest-to-bottom template): reveal the top 4, offer the revealed
//! Digimon cards whose §2-5 traits include "Angel" / "Archangel" / "Three Great Angels" (a labeled
//! single pick over the matches; skip if none), route the chosen offset to the hand and the rest to
//! the deck bottom via the owned reveal batch.

use crate::card_query::catalog::ex1_024 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_024::ADD_ANGEL;

/// A revealed candidate: a Digimon card whose traits include one of the three angel families.
fn is_angel_digimon(c: &impl CardTraits) -> bool {
    c.is_digimon_card()
        && (c.matches_trait(&query::TRAIT_EXACT_ANGEL)
            || c.matches_trait(&query::TRAIT_EXACT_ARCHANGEL)
            || c.matches_trait(&query::TRAIT_EXACT_3))
}

fn reveal_four_add_angel(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let to_hand_offsets =
                pick_cards_from_revealed_where(ctx, &reveal, is_angel_digimon, 1, 1, &ADD_ANGEL)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-024",
    name: "パタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Angel], [Archangel], or [Three Great Angels] in its traits among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「天使型」か「大天使型」か「三大天使」を持つデジモンカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中1張擁有「天使型」或「大天使型」或「三大天使」特徵的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“天使型”或“大天使型”或“三大天使”特征的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_four_add_angel(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL: CardDef = CardDef {
        number: "T-ANGEL",
        name: "エンジェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    // A non-angel Digimon (Mammal only) — NOT a candidate.
    static MAMMAL: CardDef = CardDef {
        number: "T-MAM",
        name: "Mammalmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MAMMAL],
        ..CardDef::EMPTY
    };

    fn setup(deck: &[&str]) -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &ANGEL, &MAMMAL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["EX1-024".into()];
        g.players[0].deck = deck.iter().map(|c| c.to_string()).map(Into::into).collect();
        (reg, g)
    }

    // [On Play]: the sole angel-trait Digimon in the top-4 window is added to hand; the rest go to
    // the deck bottom.
    #[test]
    fn adds_the_angel_digimon_to_hand() {
        // deck index 0 = bottom, last = top. Top-4 window: MAM (top), ANGEL, MAM, MAM.
        let (reg, g) = setup(&["T-MAM", "T-MAM", "T-MAM", "T-ANGEL", "T-MAM"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // The single angel candidate (index 0) is the forced add-to-hand pick.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ANGEL"),
            "the angel Digimon was added to hand"
        );
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-ANGEL".to_string()),
            "not left in the deck"
        );
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "1 below the window + 3 non-picks to the bottom"
        );
    }

    // [On Play] negative: no angel-trait Digimon revealed ⇒ nothing is added, the reveal resolves
    // with no pause.
    #[test]
    fn no_angel_in_window_adds_nothing() {
        let (reg, g) = setup(&["T-MAM", "T-MAM", "T-MAM", "T-MAM"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0].hand.is_empty(),
            "no angel ⇒ hand unchanged"
        );
    }
}
