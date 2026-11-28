//! ST9-02 Veemon（ブイモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mini Dragon], Free.
//! Digivolve: cost 0 from a Lv.2 Blue or Green.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Free] in its traits
//!         among them to your hand. Place the remaining cards at the bottom of your deck in any
//!         order.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Play]` reveals the top 3 and the player adds 1 card whose §2-3-2 attribute cell is `Free`
//! (the bracket "[Free]" is the attribute, per the ja「特徴にフリー」/ zh「自由種特徴」). "1
//! card" (any card type, not only Digimon). the owned reveal batch routes the chosen offset to the
//! hand, the rest to the deck bottom (template ST4-10; B: attribute filter).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st9_02::ADD_FREE;

fn reveal_three_free(ctx: &Ctx) -> RunResult {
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
                |d| crate::card_query::catalog::st9_02::TRAIT_EXACT_1.matches(&d),
                1,
                1,
                &ADD_FREE,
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
    number: "ST9-02",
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Free] in its traits among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「フリー」を持つカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「自由種」特徵的卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“自由”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_three_free(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Free-attribute card and a non-Free one.
    static FREE: CardDef = CardDef {
        number: "T-FREE",
        name: "Freemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Free,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VACC: CardDef = CardDef {
        number: "T-VACC",
        name: "Vaccmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn setup(deck: &[&str]) -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &FREE, &VACC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["ST9-02".into()];
        g.players[0].deck = deck.iter().map(|c| c.to_string()).map(Into::into).collect();
        (reg, g)
    }

    #[test]
    fn adds_the_sole_free_card_to_hand() {
        // deck index 0 = bottom, last = top. Top-3 window: VACC (top), FREE, VACC.
        let (reg, g) = setup(&["T-VACC", "T-VACC", "T-FREE", "T-VACC"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // The single Free candidate (index 0) is the forced add-to-hand pick.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-FREE"));
        assert_eq!(c.players[0].deck.len(), 3); // 1 below window + 2 non-Free to bottom
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FREE".to_string())
        );
    }

    #[test]
    fn no_free_in_window_adds_nothing() {
        let (reg, g) = setup(&["T-VACC", "T-VACC", "T-VACC"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(e.committed().players[0].hand.is_empty());
    }
}
