//! BT1-074 Togemon（トゲモン） — Green Lv.4 Digimon, DP 5000, play cost 6, Champion, [Vegetation].
//! Digivolve: Lv.3 Green: Cost 2.
//! Effect: [When Digivolving] Reveal 3 cards from the top of your deck. Add 1 level 5 or higher
//!         Digimon card among them to your hand. Place the remaining cards at the bottom of your
//!         deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! Attribute omitted — the scraped "Vegetation" belongs in the TYPE cell, not the attribute cell (both are traits — §2-3-2).
//! Reveal-and-add (M-C): reveal 3, the player adds ≤1 matching card (a Digimon with printed level
//! 5 or higher), the rest to the deck bottom (the owned reveal batch).

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed(ctx, &revealed, |r| {
                r.is_digimon_card() && r.is_level_at_least(5)
            })?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-074",
    name: "トゲモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Champion,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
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
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Reveal 3 cards from the top of your deck. Add 1 level 5 or higher Digimon card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【進化時】自分のデッキの上から3枚オープンする。その中のLv.5以上のデジモンカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【進化時】從我方卡組最上面翻開3張卡片。將其中1張Lv.5的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【进化时】翻开我方卡组最上方的3张卡牌。将其中的1张Lv.5或更高等级的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_digivolving_adds_a_level5_plus_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV5, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-G3"]));
        g.players[0].hand = vec!["BT1-074".into()];
        // §8-1-3 draws 1 first (the deck TOP, Vec tail), THEN the reveal sees the next 3.
        // deck (top→bottom): DRAW_CARD, LV5, LV4, LV4. The draw takes LV4(tail), reveal sees LV5,LV4,LV4.
        g.players[0].deck = vec![
            "T-LV4".into(),
            "T-LV4".into(),
            "T-LV5".into(),
            "T-LV4".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(
                &mut e,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }
            ),
            StepResult::AwaitDecision
        );
        // Only the LV5 matches ⇒ forced single-pick prompt.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LV5".to_string())
        );
    }
}
