//! BT4-051 DoKunemon（ドクネモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Larva], Virus.
//! Digivolve: cost 0 from a Lv.2 Green.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with ＜Digi-Burst＞
//!         among them to your hand. Place the remaining cards at the bottom of your deck in any
//!         order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-15-3.

use crate::cards::prelude::*;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen =
                pick_one_revealed(ctx, &revealed, |r| r.is_digimon_card() && r.has_digiburst())?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-051",
    name: "ドクネモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Rookie,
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
    traits: &[crate::TypeTrait::LARVA],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with ＜Digi-Burst＞ among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の≪デジバースト≫を持つデジモンカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張持有《數碼爆裂》的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有《数码爆裂》效果的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Digimon WITH ＜Digi-Burst＞ (the add target).
    static BURST: CardDef = CardDef {
        number: "T-BURST",
        name: "Burstmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::DigiBurst(2)],
        ..CardDef::EMPTY
    };
    // A Digimon WITHOUT the icon (never added).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An OPTION with no icon — must never match (predicate requires a Digimon).
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &BURST, &PLAIN, &OPT])
    }

    #[test]
    fn adds_the_digiburst_digimon_rest_to_deck_bottom() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT4-051".into()];
        // top→down: T-BURST, T-PLAIN, T-OPT (deck index 0 = bottom).
        g.players[0].deck = vec!["T-OPT".into(), "T-PLAIN".into(), "T-BURST".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        ); // the burst Digimon
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-BURST"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-PLAIN"));
        assert_eq!(c.players[0].deck.len(), 2); // the 2 non-matches to the bottom
    }

    #[test]
    fn no_digiburst_card_adds_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT4-051".into()];
        g.players[0].deck = vec!["T-OPT".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        // No ＜Digi-Burst＞ Digimon among the three ⇒ no add prompt, resolves at once.
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 3); // all 3 returned to the bottom
        assert!(c.players[0].hand.is_empty());
    }
}
