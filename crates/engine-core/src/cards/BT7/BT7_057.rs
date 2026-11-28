//! BT7-057 Monitamon（モニタモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [CRT], Data.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Knightmon] in its name or
//!         1 [DeadlyAxemon] among them to your hand. Place the remaining cards at the bottom of your
//!         deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §2-3-1-1, §2-3-1-3.

use crate::card_query::catalog::bt7_057 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt7_057::GROUP_KNIGHTMON_OR_DEADLY_AXEMON;

use crate::decision::prompt::catalog::bt7_057::REVEAL_PROMPT;

/// "a card with [Knightmon] in its name OR 1 [DeadlyAxemon]" — the add filter.
fn knightmon_name_or_deadlyaxemon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_KNIGHTMON)
        || d.matches_name(&query::NAME_EXACT_DEADLYAXEMON)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Full revealed set in display order (index 0 = deck top = owned reveal routing offset 0).
            let eligible: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, knightmon_name_or_deadlyaxemon);
            let offsets = if eligible.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_KNIGHTMON_OR_DEADLY_AXEMON.clone()),
                        eligible,
                        min: 1,
                        max: 1,
                    }],
                    &REVEAL_PROMPT,
                )?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-057",
    name: "モニタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CRT],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Knightmon] in its name or 1 [DeadlyAxemon] among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ナイトモン」を含むカードか「デッドリーアックスモン」1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「騎士獸」的卡片或「致命巨斧獸」加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“骑士兽”的卡牌或“致命巨斧兽”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static SKULLKNIGHTMON: CardDef = CardDef {
        number: "T-SK",
        name: "スカルナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DEADLYAXEMON: CardDef = CardDef {
        number: "T-DA",
        name: "デッドリーアックスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn game_with_deck(deck: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT7-057".into()];
        // Deck top = Vec tail; push reversed so the first three (top→down) are `deck[..]`.
        g.players[0].deck = deck
            .iter()
            .rev()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }

    // [On Play]: reveal 3 → add a [Knightmon]-name card; the 2 fillers go to the deck bottom.
    #[test]
    fn adds_knightmon_named_card() {
        let reg = Registry::new(vec![&CARD, &SKULLKNIGHTMON, &FILLER]);
        // Top 3 = SkullKnightmon(o0), Filler(o1), Filler(o2).
        let g = game_with_deck(&["T-SK", "T-F", "T-F"]);
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Indices(vec![0]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SK"),
            "SkullKnightmon added"
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-F").count(),
            2,
            "fillers to bottom"
        );
    }

    // [On Play]: a [DeadlyAxemon] is also a valid add (the OR clause).
    #[test]
    fn adds_deadlyaxemon() {
        let reg = Registry::new(vec![&CARD, &DEADLYAXEMON, &FILLER]);
        let g = game_with_deck(&["T-DA", "T-F", "T-F"]);
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Indices(vec![0]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-DA"),
            "DeadlyAxemon added"
        );
    }

    // No eligible card revealed → nothing added, all 3 go to the deck bottom (no prompt).
    #[test]
    fn nothing_eligible_adds_none() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let g = game_with_deck(&["T-F", "T-F", "T-F"]);
        let mut e = Engine::new(g, &reg);
        let r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no eligible card → no decision");
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 0);
        assert_eq!(c.players[0].deck.iter().filter(|x| *x == "T-F").count(), 3);
    }
}
