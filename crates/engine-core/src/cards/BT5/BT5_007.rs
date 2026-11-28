//! BT5-007 Agumon（アグモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile], Vaccine.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [On Play] Reveal 3 cards from the top of your deck. Add 1 Digimon card with [Greymon] in
//!         its name (other than [DoruGreymon], [BurningGreymon], or [DexDoruGreymon]) and 1 Digimon
//!         card with [Omnimon] in its name among them to your hand. Place the remaining cards at the
//!         bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1284.

use crate::card_query::catalog::bt5_007 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt5_007::GROUP_GREYMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt5_007::GROUP_OMNIMON;

use crate::decision::prompt::catalog::bt5_007::REVEAL_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_GREYMON.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Digimon
                            && greymon_named(
                                d,
                                &crate::card_query::catalog::bt5_007::NAME_CONTAINS_1,
                            )
                    }),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_OMNIMON.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Digimon
                            && d.matches_name(&query::NAME_CONTAINS_OMNIMON)
                    }),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-007",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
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
            "[On Play] Reveal 3 cards from the top of your deck. Add 1 Digimon card with [Greymon] in its name (other than [DoruGreymon], [BurningGreymon], or [DexDoruGreymon]) and 1 Digimon card with [Omnimon] in its name among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「グレイモン」を含むデジモンカードと名称に「オメガモン」を含むデジモンカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中名稱包含「暴龍獸」的數碼寶貝卡和名稱包含「奧米加獸」的數碼寶貝卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中的1张名称中包含“暴龙兽”的数码宝贝卡牌和1张名称中包含“奥米加兽”的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OMNIMON: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(20),
        ..CardDef::EMPTY
    };
    static DORU: CardDef = CardDef {
        number: "T-DORU",
        name: "ドルグレモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn game_with_deck(deck: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT5-007".into()];
        g.players[0].deck = deck
            .iter()
            .rev()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }

    #[test]
    fn adds_one_greymon_and_one_omnimon() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &OMNIMON, &DORU, &FILLER]);
        // Top 3 = GREYMON(0), OMNIMON(1), FILLER(2).
        let g = game_with_deck(&["T-GREY", "T-OMNI", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-GREY"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-OMNI"));
        assert_eq!(
            c.players[0].deck.first().map(|card| card.number()),
            Some(&"T-FILL".to_string()),
            "rest → deck bottom"
        );
    }

    #[test]
    fn excluded_greymon_is_not_eligible() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &OMNIMON, &DORU, &FILLER]);
        // Top 3 = ドルグレモン(0, holds no 「グレイモン」), OMNIMON(1), FILLER(2) — only the Omnimon group has an
        // option (Q1284: add only the one present).
        let g = game_with_deck(&["T-DORU", "T-OMNI", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-OMNI"));
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-DORU"),
            "ドルグレモン stays — it holds no 「グレイモン」"
        );
    }
}
