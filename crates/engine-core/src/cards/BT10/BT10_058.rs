//! BT10-058 Monitamon（モニタモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [CRT]/[Twilight]/[Xros
//! Heart], Data.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 2 cards that are either black with
//!           [Knightmon] or [DeadlyAxemon] in their names or with [Twilight] in their traits among
//!           them to your hand. Place the rest at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[On Play]`: reveal top 4, add UP TO 2 cards matching ONE unified predicate —
//!   (black AND name contains [Knightmon] or [DeadlyAxemon]) OR ([Twilight] trait). Q1984/Q1985: add
//!   as MANY as possible (can't under-add), so this is a single `RevealGroup` with `min = min(2,
//!   eligible)` and `max = 2` (forced when ≤2 eligible; a free choice of WHICH 2 when >2). The rest
//!   go to the deck bottom (the owned reveal batch). Off-field revealed cards → printed name/colour/traits.

use crate::card_query::catalog::bt10_058 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_058::GROUP_MONITAMON_ADD;

use crate::decision::prompt::catalog::bt10_058::REVEAL_PROMPT;

/// "black with [Knightmon]/[DeadlyAxemon] in its name OR with [Twilight] in its traits" (alias-aware
/// names; rule-trait view).
fn monitamon_add_target(d: &impl CardTraits) -> bool {
    (d.printed_colors().contains(&Color::Black)
        && (d.matches_name(&query::NAME_CONTAINS_KNIGHTMON)
            || d.matches_name(&query::NAME_CONTAINS_DEADLYAXEMON)))
        || crate::card_query::catalog::bt10_058::TRAIT_EXACT_1.matches(&d)
}

fn on_play_reveal_add_two(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, monitamon_add_target);
            // "Add 2 … among them" — add as many as possible (Q1984/Q1985): min = min(2, eligible), max = 2.
            let take = eligible.len().min(2);
            let offsets = if take == 0 {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_MONITAMON_ADD.clone()),
                        eligible,
                        min: take as u8,
                        max: 2,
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
    number: "BT10-058",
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
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::CRT,
        crate::TypeTrait::TWILIGHT,
        crate::TypeTrait::XROS_HEART,
    ],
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
            "[On Play] Reveal the top 4 cards of your deck. Add 2 cards that are either black with [Knightmon] or [DeadlyAxemon] in their names or with [Twilight] in their traits among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の名称に「ナイトモン」か「デッドリーアックスモン」を含む黒のカードか特徴に「トワイライト」を持つカード2枚を手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中2張名稱包含「騎士獸」或「致命巨斧獸」的黑色卡片或擁有「Twilight」特徵的卡片加入手牌。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中2张名称中包含“骑士兽”或“致命巨斧兽”的黑色卡牌或拥有“黑军”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal_add_two(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KNIGHT: CardDef = CardDef {
        number: "T-KNT",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TWI: CardDef = CardDef {
        number: "T-TWI",
        name: "Twimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TWILIGHT],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: reveal 4 = Knightmon(black-name), Twi(Twilight), filler, filler → add BOTH eligible
    // (forced, Q1985); the two fillers go to the deck bottom.
    #[test]
    fn on_play_adds_two_eligible() {
        let reg = Registry::new(vec![&CARD, &KNIGHT, &TWI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT10-058".into()];
        // tail = top: revealed top 4 = KNIGHT(o0), TWI(o1), FILL(o2), FILL(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TWI".into(),
            "T-KNT".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let offs: Vec<usize> = groups
                        .first()
                        .map(|gr| gr.eligible.clone())
                        .unwrap_or_default();
                    e.answer_choice(Answer::Indices(offs))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-KNT".to_string()),
            "Knightmon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TWI".to_string()),
            "Twilight card added"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the 2 fillers returned to the deck bottom"
        );
    }

    // Only 1 eligible among the revealed → add just that one (Q1984).
    #[test]
    fn on_play_adds_one_when_only_one_eligible() {
        let reg = Registry::new(vec![&CARD, &KNIGHT, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT10-058".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-KNT".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let offs: Vec<usize> = groups
                        .first()
                        .map(|gr| gr.eligible.clone())
                        .unwrap_or_default();
                    e.answer_choice(Answer::Indices(offs))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-KNT".to_string()),
            "the single eligible card added"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "the 3 fillers returned to deck bottom"
        );
    }
}
