//! BT7-008 Flamemon（フレイモン） — Red Digimon, Lv.3, DP 1000, play cost 3, Hybrid, [Hybrid]/[Wizard], Variable.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 card with [Hybrid] in its traits,
//!         [Susanoomon], or [Takuya Kanbara] among them to your hand. Place the remaining cards at
//!         the bottom of your deck in any order.
//! Inherited: [On Deletion] You may play 1 [Takuya Kanbara] from your hand without paying its
//!            memory cost.
//! Security: (none)

use crate::card_query::catalog::bt7_008 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_008::ADD_PICK;
use crate::decision::prompt::catalog::bt7_008::PLAY_GATE;

/// "[Hybrid] in its traits, [Susanoomon], or [Takuya Kanbara]" — the reveal-add filter.
fn add_filter(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_EXACT_1)
        || r.matches_trait(&query::TRAIT_EXACT_1)
        || r.matches_name(&query::NAME_EXACT_SUSANOOMON)
        || r.matches_name(&query::PRINTED_1)
}

/// "1 [Takuya Kanbara]" — the inherited [On Deletion] play filter (alias-aware name).
fn is_takuya(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1)
}

fn on_play(ctx: &Ctx) -> RunResult {
    // Add 1 (mandatory if any match, forced when exactly one); the rest to the deck bottom.
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(ctx, &revealed, add_filter, &ADD_PICK)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], |card| (is_takuya)(&card), &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT7-008",
    name: "フレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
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
    // `form: Form::Hybrid` → `base_traits` derives the "Hybrid" trait (single
    // source), so "[Hybrid] in its traits" matches without listing it in `traits` here.
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Takuya Kanbara] from your hand without paying its memory cost.",
                "【消滅時】自分の手札から、「神原拓也」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張「神原拓也」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张“神原拓也”。",
            ),
        },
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
                "[On Play] Reveal the top 4 cards of your deck. Add 1 card with [Hybrid] in its traits, [Susanoomon], or [Takuya Kanbara] among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「ハイブリッド体」を持つカードか「スサノオモン」か「神原拓也」1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中1張擁有「混合體」特徵的卡片或「須佐之男獸」或「神原拓也」加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“混合体”特征的卡牌或“须佐之男兽”或“神原拓也”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID_CARD: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid, // [Hybrid] FORM ⇒ matches the add filter
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAKUYA: CardDef = CardDef {
        number: "T-TAK",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Rookie,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VICTIM",
        name: "Victimmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An Option whose [Main] deletes 1 opponent Digimon (to trigger Flamemon's [On Deletion]).
    fn kill(ctx: &Ctx) -> RunResult {
        let opp = 1 - ctx.controller;
        let iid = ctx
            .game
            .battle(opp)
            .next()
            .map(|i| i.iid())
            .unwrap_or(ctx.game.test_reference(0));
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid,
        }]))
    }
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| kill(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 4, add the matching card (a [Hybrid]-form card) to hand, rest to bottom.
    #[test]
    fn on_play_adds_a_hybrid_form_card() {
        let reg = Registry::new(vec![&CARD, &HYBRID_CARD, &TAKUYA, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT7-008".into()];
        // Deck bottom→top: [PLAIN, PLAIN, PLAIN, HYBRID]; revealed top 4 include HYBRID (off0).
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-HYB".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HYB"),
            "the [Hybrid]-form card added"
        );
        // The other 3 revealed (all PLAIN) went to the deck bottom.
        assert_eq!(c.players[0].deck.len(), 3);
    }

    // [On Play]: no matching card among the revealed 4 ⇒ nothing added, all 4 to the bottom.
    #[test]
    fn on_play_no_match_bottoms_all() {
        let reg = Registry::new(vec![&CARD, &HYBRID_CARD, &TAKUYA, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT7-008".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().all(|x| x != "T-PLAIN"),
            "nothing added"
        );
        assert_eq!(c.players[0].deck.len(), 4, "all 4 bottomed");
    }

    // Inherited [On Deletion]: p1 deletes p0's Digimon (over Flamemon) on p1's turn → p0 may play a
    // [Takuya Kanbara] from hand for FREE.
    #[test]
    fn inherited_on_deletion_plays_takuya_free() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &PLAIN, &VICTIM, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn → p1 deletes p0's Digimon, firing p0's [On Deletion]
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // the Takuya play must be FREE
        g.next_iid = 50;
        // p0's Digimon (iid 10) with Flamemon underneath; p0 holds a Takuya in hand.
        g.players[0]
            .battle
            .push(stack_of(10, &["BT7-008", "T-VICTIM"]));
        g.players[0].hand = vec!["T-TAK".into()];
        // p1 uses the killer (red Option, free) on p0's Digimon.
        g.players[1].hand = vec!["T-KILL".into()];
        g.players[1].battle.push(stack_of(20, &["T-PLAIN"])); // red top → meets §4-22 colour
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play Takuya
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 10),
            "p0's Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAK")),
            "Takuya played from hand for free via [On Deletion]"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-TAK"),
            "Takuya left the hand"
        );
    }

    // Declining the inherited [On Deletion] "you may" plays nothing.
    #[test]
    fn inherited_on_deletion_decline() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &PLAIN, &VICTIM, &KILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack_of(10, &["BT7-008", "T-VICTIM"]));
        g.players[0].hand = vec!["T-TAK".into()];
        g.players[1].hand = vec!["T-KILL".into()];
        g.players[1].battle.push(stack_of(20, &["T-PLAIN"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-TAK"),
            "Takuya kept in hand"
        );
    }
}
