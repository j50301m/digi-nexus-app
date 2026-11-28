//! EX2-030 Monodramon（モノドラモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine / [Mini Dragon].
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect] [On Play] Reveal the top 4 cards of your deck. Add all black Tamer cards among them to
//!   your hand. Place the remaining cards at the bottom of your deck in any order.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // offset 0 = the very top = the last Vec element; `o < look <= len` so the index is safe.
            let to_hand_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, |d| {
                d.card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Black)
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
    number: "EX2-030",
    name: "モノドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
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
            "[On Play] Reveal the top 4 cards of your deck. Add all black Tamer cards among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の黒のテイマーカード全てを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中黑色馴獸師卡全數加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中的所有黑色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static BLACK_TAMER: CardDef = CardDef {
        number: "T-BTAM",
        name: "Blacktamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTAM",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Two black Tamers among the top 4 → BOTH added; the non-black Tamer + the Digimon go to bottom.
    #[test]
    fn adds_all_black_tamers() {
        let reg = Registry::new(vec![&CARD, &BLACK_TAMER, &RED_TAMER, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX2-030".into()];
        // deck top → bottom: BLACK_TAMER, VANILLA, BLACK_TAMER, RED_TAMER (top = Vec tail).
        g.players[0].deck = vec![
            "T-RTAM".into(),
            "T-BTAM".into(),
            "T-VAN".into(),
            "T-BTAM".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        let black_in_hand = c.players[0]
            .hand
            .iter()
            .filter(|x| x.as_str() == "T-BTAM")
            .count();
        assert_eq!(black_in_hand, 2, "both black Tamers added to hand");
        assert!(
            !c.players[0].hand.iter().any(|x| x.as_str() == "T-RTAM"),
            "the red Tamer is NOT added"
        );
        assert_eq!(c.players[0].hand.len(), 2, "only the two black Tamers");
    }
}
