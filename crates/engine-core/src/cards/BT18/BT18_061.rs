//! BT18-061 Trailmon（トレイルモン） — Digimon / Black / Lv.4 / DP 4000 / play cost 4 / Champion / Data / [Machine].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect] [On Play] Reveal the top 3 cards of your deck. You may place 1 Tamer card or 1 level 4 or
//!   lower black card among them as this Digimon's bottom digivolution card. Return the rest to the top
//!   or bottom of the deck.
//!   [End of Opponent's Turn] [Once Per Turn] You may play 1 Tamer card from this Digimon's
//!   digivolution cards without paying the cost.
//! [Inherited] [Your Turn] This Digimon with the [Machine] trait gains ＜Collision＞.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_061::MODE_DECK_BOTTOM;
use crate::decision::prompt::catalog::bt18_061::MODE_DECK_TOP;
use crate::decision::prompt::catalog::bt18_061::PLACE_PICK;
use crate::decision::prompt::catalog::bt18_061::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt18_061::PLAY_TAMER_PICK;
use crate::decision::prompt::catalog::bt18_061::REST_MODE;

/// "a Tamer card OR a level 4 or lower black card" (the placeable-among-revealed predicate).
fn tamer_or_le4_black(d: &impl CardFacts) -> bool {
    d.is_tamer_card() || (d.printed_colors().contains(&Color::Black) && d.is_level_at_most(4))
}

/// Inherited `[Your Turn]` ＜Collision＞ grant (BT17-054 idiom): while the CARRIER's top has the
/// [Machine] trait, grant ＜Collision＞. Reads only a static trait (recursion-safe `DpAndKeyword`).
fn inherited_collision_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt18_061::TRAIT_EXACT_1.matches(&d))
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            route_revealed(ctx, batch)
        },
    ))
}

fn route_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let chosen = if ctx.self_iid.clone().is_some() && reveal.iter().any(tamer_or_le4_black) {
        pick_cards_from_revealed_where(ctx, &reveal, tamer_or_le4_black, 0, 1, &PLACE_PICK)?
    } else {
        vec![]
    };
    if let Some(host) = ctx.self_iid.clone().filter(|_| !chosen.is_empty()) {
        Ok(Outcome::then_sequence(
            vec![Op::PlaceRevealedUnder {
                batch: batch.clone(),
                offsets: chosen,
                host,
                below_top: false,
            }],
            move |ctx, _| return_rest(ctx, batch),
        ))
    } else {
        return_rest(ctx, batch)
    }
}

fn return_rest(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let to_top = !reveal.is_empty()
        && ctx.with_revealed(
            &reveal,
            ctx.pick_mode_prompt(&[&MODE_DECK_BOTTOM, &MODE_DECK_TOP], &REST_MODE),
        )? == 1;
    Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
        batch,
        to_top_offsets: if to_top {
            reveal.iter().map(|c| c.offset).collect()
        } else {
            vec![]
        },
    }]))
}

/// `[End of Opponent's Turn][OPT]`: optionally play 1 Tamer card from THIS Digimon's own digivolution
/// cards for free.
fn end_of_opponent_turn(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let accept = |d: LiveCard<'_>| d.printed_card_type() == CardType::Tamer;
    if !any_under_card(ctx, me.clone(), accept) {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_TAMER_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_cards_where_prompt(&me, accept, 1, 1, &PLAY_TAMER_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsTamer {
            card,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-061",
    name: "トレイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[
        EffectText {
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
                "[On Play] Reveal the top 3 cards of your deck. You may place 1 Tamer card or 1 level 4 or lower black card among them as this Digimon's bottom digivolution card. Return the rest to the top or bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中のテイマーカードか黒のLv.4以下のカード1枚をこのデジモンの進化元の下に置ける。残りはデッキの上か下だけに戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。可將其中1張馴獸師卡或黑色Lv.4以下的卡片放置在此數碼寶貝的進化元下面。其餘卡片只放回卡組上面或下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。可以将其中1张驯兽师卡牌或等级不高于Lv.4的黑色卡牌置于此数码宝贝的进化源最下方。剩余的卡牌仅放回到卡组最上方或最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn] [Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] [Once Per Turn] You may play 1 Tamer card from this Digimon's digivolution cards without paying the cost.",
                "【相手のターン終了時】[ターンに1回]このデジモンの進化元から、テイマーカード1枚をコストを支払わずに登場できる。",
                "【對方回合結束時】［每回合1次］從此數碼寶貝的進化元中，1張馴獸師卡不需耗費消耗值即可登場。",
                "【对方的回合结束时】[每回合1次]可以从此数码宝贝的进化源中，不支付费用登场1张驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_opponent_turn(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_collision_condition,
            grants: &[Modifier::Keyword(Property::Collision)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLACK4: CardDef = CardDef {
        number: "T-B4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static MACHINE: CardDef = CardDef {
        number: "T-MCH",
        name: "マッハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 (Tamer, Black4, Fill), place the Tamer under self, rest to deck bottom.
    #[test]
    fn on_play_places_under_self_and_returns_rest() {
        let reg = Registry::new(vec![&CARD, &TAMER, &BLACK4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-061".into()];
        // revealed top 3 (tail = top): Tamer(o0), Black4(o1), Fill(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-B4".into(), "T-TAM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // place
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Tamer
                DecisionKind::ChooseMode { .. } => {
                    let me = e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
                        .unwrap();
                    assert_eq!(me.stack_bottom().map(String::as_str), Some(TAMER.number));
                    assert!(e.game().players[0].hand.is_empty());
                    e.answer_choice(Answer::Number(0))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT18-061"))
            .expect("Trailmon on field");
        assert_eq!(
            me.stack_bottom(),
            Some(&"T-TAM".to_string()),
            "the Tamer was placed under Trailmon as the bottom dv-card"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-FILL"),
            "the rest went to the deck"
        );
    }

    // [End of Opponent's Turn]: play the under-Tamer for free.
    #[test]
    fn end_of_opp_turn_plays_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn → end-of-opponent-turn fires for p0
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TAM", "BT18-061"])); // Tamer under Trailmon
        let battle_before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack(),
            vec!["BT18-061".to_string()],
            "the under-Tamer left Trailmon's stack"
        );
        assert!(
            c.players[0].battle.len() > battle_before,
            "the Tamer re-entered as its own instance"
        );
    }

    // Inherited [Your Turn] ＜Collision＞ granted while the carrier has the [Machine] trait.
    #[test]
    fn inherited_grants_collision_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &MACHINE]);
        let mut g = Game::new();
        g.turn = 0; // controller p0's turn
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-061", "T-MCH"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Collision,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "granted ＜Collision＞ while [Machine]"
        );
    }

    // The ＜Collision＞ grant is [Your Turn] only.
    #[test]
    fn collision_only_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &MACHINE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-061", "T-MCH"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Collision),
            "no ＜Collision＞ on the opponent's turn"
        );
    }
    #[test]
    fn no_place_can_return_the_public_batch_to_top() {
        let reg = Registry::new(vec![&CARD, &TAMER, &BLACK4, &FILL]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![
            FILL.number.into(),
            FILL.number.into(),
            BLACK4.number.into(),
            TAMER.number.into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseMode { .. }
        ));
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Number(1)),
            StepResult::Idle
        );
        assert!(e.game().players[0].hand.is_empty());
        assert_eq!(
            e.game().players[0].deck,
            vec![
                FILL.number.to_string(),
                FILL.number.to_string(),
                BLACK4.number.to_string(),
                TAMER.number.to_string()
            ]
        );
        assert_eq!(
            e.game().players[0].battle[0].stack(),
            vec![CARD.number.to_string()]
        );
    }
}
