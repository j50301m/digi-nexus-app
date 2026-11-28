//! BT9-072 Salamon（プロットモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Vaccine.
//! Digivolve: Purple/Yellow Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 2-color purple card among them to
//!         your hand. Place the rest at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the printed `Purple/Yellow Lv.2: Cost 0` line (a single 2-colour line — a purple OR
//!   yellow Lv.2 source qualifies, this codebase models a multi-colour line as colour alternatives).
//!
//! - effect[0] `[On Play]` (BT9-008 reveal idiom): reveal the top 4 of your deck; add 1 card that is
//!   **exactly two colours, one of which is purple** to your hand; the rest go to the deck bottom (the
//!   the owned reveal batch default route). "2-color purple card" = `colors.len() == 2 && colors.contains
//!   (Purple)` — ANY card type (Digimon / Tamer / Option), not just Digimon. A mandatory labeled pick
//!   over the matching offsets (forced when exactly one); no match ⇒ the whole add is skipped and all
//!   4 go to the deck bottom.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_072::GROUP_TWO_COLOR_PURPLE;

use crate::decision::prompt::catalog::bt9_072::ADD_PICK;

/// "2-color purple card" — exactly two printed colours, one of which is purple (Q-analogue: a
/// 2-colour card counts as both its colours; here we need the printed colour set to be size 2 with
/// purple among them). Reads the printed colours (a reveal is a static read of the deck card).
fn two_color_purple(d: &impl CardFacts) -> bool {
    d.printed_colors().len() == 2 && d.printed_colors().contains(&Color::Purple)
}

fn on_play_reveal_add(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, two_color_purple);
            let to_hand_offsets = if eligible.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_TWO_COLOR_PURPLE.clone()),
                        eligible,
                        min: 1,
                        max: 1,
                    }],
                    &ADD_PICK,
                )?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-072",
    name: "プロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL],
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 2-color purple card among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の紫を含む2色のカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中1張含有紫色的2色卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张包含紫色的2色卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal_add(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 2-colour purple/yellow card (eligible to add).
    static PY: CardDef = CardDef {
        number: "T-PY",
        name: "PurpleYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A mono-purple card (NOT eligible — only 1 colour).
    static MONO_P: CardDef = CardDef {
        number: "T-MP",
        name: "MonoPurplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 2-colour card WITHOUT purple (NOT eligible).
    static BG: CardDef = CardDef {
        number: "T-BG",
        name: "BlueGreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [On Play]: reveal 4, add the 2-colour purple card; the rest go to the deck bottom.
    #[test]
    fn on_play_adds_two_color_purple_rest_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &PY, &MONO_P, &BG]);
        let mut g = base();
        g.players[0].hand = vec!["BT9-072".into()];
        // top→down: PY (eligible), MONO_P, BG, MONO_P  (Vec tail = top).
        g.players[0].deck = vec!["T-MP".into(), "T-BG".into(), "T-MP".into(), "T-PY".into()];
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
                // Single-group reveal-add pick: only the 2-colour purple PY is eligible (mono-purple
                // and blue/green are excluded). Answer with the group's own eligible offset.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => {
                    let elig = groups
                        .first()
                        .map(|g| g.eligible.clone())
                        .unwrap_or_default();
                    assert_eq!(elig.len(), 1, "only the PY card is eligible");
                    assert_eq!(options.get(elig[0]).map(String::as_str), Some("T-PY"));
                    e.answer_choice(Answer::Indices(elig))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PY"),
            "the 2-colour purple card was added"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "the other 3 revealed went to the deck bottom"
        );
        assert!(
            !c.players[0].deck.iter().any(|x| x == "T-PY"),
            "the added card is not back in deck"
        );
    }

    // [On Play]: no eligible card → nothing added, all 4 to the deck bottom.
    #[test]
    fn on_play_no_eligible_keeps_all_in_deck() {
        let reg = Registry::new(vec![&CARD, &MONO_P, &BG]);
        let mut g = base();
        g.players[0].hand = vec!["BT9-072".into()];
        g.players[0].deck = vec!["T-MP".into(), "T-BG".into(), "T-MP".into(), "T-BG".into()];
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

            let kind = e.decision().expect("d").kind.selection_kind().clone();
            assert!(
                !matches!(kind, DecisionKind::ChooseCards { .. }),
                "no add pick when none eligible"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "all 4 returned to the deck bottom"
        );
        assert!(c.players[0].hand.is_empty(), "nothing added to hand");
    }
}
