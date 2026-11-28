//! ST4-10 Lillymon（リリモン） — Green Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Fairy], Data.
//! Digivolve: cost 3 from a Lv.4 Green.
//! Effect: [When Digivolving] Reveal the top 5 cards of your deck. Add 1 level 6 or higher
//!         Digimon card among them to your hand. Place the remaining cards at the bottom of
//!         your deck in any order.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st4_10::PICK_LV6;

fn reveal_five(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // "Add 1 ... among them": mandatory pick of exactly 1 (forced when only one matches, no-op
            // pause when none do).
            let to_hand_offsets = pick_cards_from_revealed_where(
                ctx,
                &reveal,
                |d| d.is_digimon_card() && d.is_level_at_least(6),
                1,
                1,
                &PICK_LV6,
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
    number: "ST4-10",
    name: "リリモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Ultimate,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::FAIRY],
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
            "[When Digivolving] Reveal the top 5 cards of your deck. Add 1 level 6 or higher Digimon card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【進化時】自分のデッキの上から5枚オープンする。その中のLv.6以上のデジモンカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【進化時】從我方卡組最上面翻開5張卡片。將其中1張LV6以上的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【进化时】翻开我方卡组最上方的5张卡牌。将其中1张Lv.6或更高等级的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_five(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 green base to digivolve Lillymon from.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static M6: CardDef = CardDef {
        number: "T-M6",
        name: "Mega6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static M6B: CardDef = CardDef {
        number: "T-M6B",
        name: "Mega6Bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A non-matching filler (Lv.5 Digimon — below the level-6 bar).
    static N: CardDef = CardDef {
        number: "T-N",
        name: "Nmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // The card the §8-1-3 digivolve bonus draw consumes (kept off the reveal window).
    static DRAW: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &BASE, &M6, &M6B, &N, &DRAW])
    }

    // A game ready to digivolve Lillymon onto a Lv.4 base over `deck` (index 0 = bottom,
    // last = top). The top card is consumed by the §8-1-3 bonus draw before the reveal.
    fn setup(deck: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom so the cost-3 digivolve doesn't end the turn
        g.players[0].battle.push(on_field(1, "T-BASE"));
        g.players[0].hand = vec!["ST4-10".into()];
        g.players[0].deck = deck.iter().map(|c| c.to_string()).map(Into::into).collect();
        g
    }

    #[test]
    fn adds_a_level6_to_hand_rest_to_bottom() {
        // After the §8-1-3 draw consumes the top (T-DRAW), the reveal window is the next 5:
        // top→down M6, N, N, N, N — exactly one level-6 Digimon ⇒ forced add to hand.
        let reg = registry();
        let mut e = Engine::new(setup(&["T-N", "T-N", "T-N", "T-N", "T-M6", "T-DRAW"]), &reg);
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
        // The single level-6 candidate (index 0) is the forced add-to-hand pick.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-M6")); // added to hand
        assert!(!c.players[0].deck.iter().any(|x| x == "T-M6")); // not left in the deck
        assert_eq!(c.players[0].deck.len(), 4); // the 4 non-matches at the bottom
    }

    #[test]
    fn no_level6_sends_all_five_to_bottom() {
        let reg = registry();
        let mut e = Engine::new(setup(&["T-N", "T-N", "T-N", "T-N", "T-N", "T-DRAW"]), &reg);
        assert_eq!(
            act_with_reveal_order(
                &mut e,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }
            ),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 5); // all five revealed cards placed at the bottom
        // only the §8-1-3 bonus draw (T-DRAW) reached the hand; no reveal card did.
        assert!(c.players[0].hand.iter().all(|x| x != "T-N"));
    }

    #[test]
    fn two_level6_candidates_is_a_choice() {
        // Two level-6 Digimon in the window ⇒ the player picks which one to add.
        let reg = registry();
        let mut e = Engine::new(
            setup(&["T-N", "T-N", "T-N", "T-M6B", "T-M6", "T-DRAW"]),
            &reg,
        );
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
        // options are the two level-6 cards (presented as a card list); pick the first.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        // exactly one of the two level-6 cards went to hand; the other to the bottom.
        let in_hand = c.players[0]
            .hand
            .iter()
            .filter(|x| *x == "T-M6" || *x == "T-M6B")
            .count();
        assert_eq!(in_hand, 1);
        assert_eq!(c.players[0].deck.len(), 4);
    }
}
