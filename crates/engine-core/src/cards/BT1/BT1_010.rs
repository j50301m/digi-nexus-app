//! BT1-010 Agumon（アグモン） — Red Lv.3 Digimon, DP 2000, play cost 3, Rookie, [Reptile], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Red.
//! Effect: [On Play] Reveal 5 cards from the top of your deck. Add 1 Tamer card among them to
//!         your hand. Place the remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! M-C reveal-and-add: reveal the top 5 (read-only), the player picks 1 Tamer card among them
//! (mandatory if any exists — forced when only one matches), the owned reveal batch routes that
//! offset to the hand and the rest to the deck bottom. No Tamer revealed ⇒ all five to bottom.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_010::PICK_TAMER;

fn reveal_five(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |r| r.card_type() == CardType::Tamer,
                &PICK_TAMER,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-010",
    name: "アグモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::REPTILE],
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
            "[On Play] Reveal 5 cards from the top of your deck. Add 1 Tamer card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から5枚オープンする。その中のテイマーカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開5張卡片。將其中1張馴獸師卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的5张卡牌。将其中的1张驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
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

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn adds_a_tamer_to_hand_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT1-010".into()];
        // top 5 (top→down): TAMER, FIL, FIL, FIL, FIL.
        g.players[0].deck = vec![
            "T-FIL".into(),
            "T-FIL".into(),
            "T-FIL".into(),
            "T-FIL".into(),
            "T-TAM".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        ); // the lone Tamer
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-TAM")); // added to hand
        assert_eq!(c.players[0].deck.len(), 4); // 4 fillers to the bottom
    }

    #[test]
    fn no_tamer_sends_all_to_bottom() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT1-010".into()];
        g.players[0].deck = (0..5).map(|_| "T-FIL".into()).collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().all(|x| x != "T-TAM"));
        assert_eq!(c.players[0].deck.len(), 5); // all five to the bottom
    }
}
