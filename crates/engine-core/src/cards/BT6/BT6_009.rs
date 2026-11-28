//! BT6-009 Huckmon（ハックモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mini Dragon], Data.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 5 cards of your deck. Add up to 2 Digimon cards with [Huckmon],
//!         [Jesmon], or [Sistermon] in their names among them to your hand. Place the remaining
//!         cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1405.

use crate::card_query::catalog::bt6_009 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt6_009::GROUP_HUCKMON_JESMON_SISTERMON;

use crate::decision::prompt::catalog::bt6_009::REVEAL_PROMPT;

/// "a Digimon card with [Huckmon], [Jesmon], or [Sistermon] in its name" — the reveal-add filter.
fn huckmon_jesmon_sistermon(d: &impl CardFacts) -> bool {
    d.is_digimon_card()
        && (d.matches_name(&query::NAME_CONTAINS_HUCKMON)
            || d.matches_name(&query::NAME_CONTAINS_JESMON)
            || d.matches_name(&query::NAME_CONTAINS_3))
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, huckmon_jesmon_sistermon);
            let groups = vec![RevealGroup {
                label: GroupLabel::Text(GROUP_HUCKMON_JESMON_SISTERMON.clone()),
                eligible,
                min: 0,
                max: 2,
            }];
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
    number: "BT6-009",
    name: "ハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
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
            "[On Play] Reveal the top 5 cards of your deck. Add up to 2 Digimon cards with [Huckmon], [Jesmon], or [Sistermon] in their names among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から5枚オープンする。その中の名称に「ハックモン」か「ジエスモン」か「シスタモン」を含むデジモンカード2枚までを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開5張卡片。將其中至多2張名稱包含「哈克獸」或「傑斯獸」或「修女獸」的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的5张卡牌。将其中最多2张名称中包含“哈克兽”或“杰斯兽”或“修女兽”的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static HUCK: CardDef = CardDef {
        number: "T-HUCK",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SISTER: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    #[test]
    fn adds_up_to_two_named_digimon_rest_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &HUCK, &SISTER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["BT6-009".into()];
        // Deck top→down (Vec tail = top): FILLER, HUCK, SISTER, FILLER, FILLER (offsets 0..4).
        // offset 0 = T-FILL, offset 1 = T-HUCK, offset 2 = T-SIS, …
        g.players[0].deck = vec![
            "T-FILL".into(), // bottom
            "T-FILL".into(),
            "T-SIS".into(),
            "T-HUCK".into(),
            "T-FILL".into(), // top (offset 0)
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("grouped reveal pick");
        // Eligible offsets among the top 5: T-HUCK and T-SIS.
        match d.kind.selection_kind() {
            DecisionKind::ChooseGrouped {
                options, groups, ..
            } => {
                assert_eq!(options.len(), 5);
                assert_eq!(groups.len(), 1);
                assert_eq!(groups[0].min, 0);
                assert_eq!(groups[0].max, 2);
                // find the offsets of T-HUCK and T-SIS in `options`.
                let huck = options.iter().position(|c| c == "T-HUCK").unwrap();
                let sis = options.iter().position(|c| c == "T-SIS").unwrap();
                assert!(groups[0].eligible.contains(&huck));
                assert!(groups[0].eligible.contains(&sis));
                // Answer: take both.
                assert_eq!(
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![huck, sis])),
                    StepResult::Idle
                );
            }
            other => panic!("expected ChooseGrouped, got {other:?}"),
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HUCK".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SIS".to_string())
        );
        // The 3 fillers went to the deck bottom (deck length: started 5, took 2 ⇒ 3 remain).
        assert_eq!(c.players[0].deck.len(), 3);
        assert!(c.players[0].deck.iter().all(|x| x == "T-FILL"));
    }
}
