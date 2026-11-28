//! BT25-078 Gazimon（ガジモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Mammal]/[Iliad]/[TS].
//! Digivolve: Purple Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Three Musketeers] in text or w/[TS]
//!   trait: Cost 0.
//! [Effect]
//!   [When Moving] [On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with
//!     [Three Musketeers] in its text to the hand, or you may place 1 [Three Musketeers] trait
//!     card as this Digimon's bottom digivolution card. Return the rest to the bottom of the deck.
//! [Inherited]
//!   ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! (ja) 【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の「三銃士」の記述がある
//!   カード1枚を手札に加えるか、特徴「三銃士」を持つカード1枚をこのデジモンの進化元の下に置ける。
//!   残りはデッキの下に戻す。
//! Q&A: Q6379 — "[X] in its text" spans name / traits / effects / inherited / (Rule) /
//!   digivolution requirements etc. (a [Three Musketeers] TRAIT holder qualifies for the text half).
//!
//! Q6379: trait candidates also satisfy the text route. Preserve the printed route choice.

use crate::card_query::catalog::bt25_078 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_078::ADD_PICK;
use crate::decision::prompt::catalog::bt25_078::MODE_ADD_TO_HAND;
use crate::decision::prompt::catalog::bt25_078::MODE_PLACE_UNDER;
use crate::decision::prompt::catalog::bt25_078::MODE_PROMPT;
use crate::decision::prompt::catalog::bt25_078::PLACE_PICK;

fn reveal_route(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        route_owned_reveal,
    ))
}

fn route_owned_reveal(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let mut ops = Vec::new();
    if reveal.iter().any(|candidate| {
        crate::card_query::catalog::bt25_078::TEXT_THREEMUSKETEERS.matches(candidate)
    }) {
        let host = ctx.self_iid.clone();
        let place_available = host.is_some()
            && reveal
                .iter()
                .any(|d| d.matches_trait(&query::TRAIT_EXACT_THREE_MUSKETEERS));
        let mode = if place_available {
            ctx.with_revealed(
                &reveal,
                ctx.pick_mode_prompt(&[&MODE_ADD_TO_HAND, &MODE_PLACE_UNDER], &MODE_PROMPT),
            )?
        } else {
            0
        };
        if mode == 0 {
            let offsets = pick_cards_from_revealed_where(
                ctx,
                &reveal,
                |candidate| {
                    crate::card_query::catalog::bt25_078::TEXT_THREEMUSKETEERS.matches(candidate)
                },
                1,
                1,
                &ADD_PICK,
            )?;
            ops.push(Op::AddRevealedToHand {
                batch: batch.clone(),
                offsets,
            });
        } else if let Some(host) = host {
            let offsets = pick_cards_from_revealed_where(
                ctx,
                &reveal,
                |d| d.matches_trait(&query::TRAIT_EXACT_THREE_MUSKETEERS),
                1,
                1,
                &PLACE_PICK,
            )?;
            // Direct placement must not emit a hand-add event.
            ops.push(Op::PlaceRevealedUnder {
                batch: batch.clone(),
                offsets,
                host,
                below_top: false,
            });
        }
    }
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: Vec::new(),
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-078",
    name: "ガジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] — the [TS]-trait half.
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Three Musketeers] in text: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MAMMAL,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Moving] [On Play]",
            "【移動時】【登場時】",
            "【移動時】【登場時】",
            "【移动时】【登场时】",
        )),
        text: PromptText::new(
            "[When Moving] [On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with [Three Musketeers] in its text to the hand, or you may place 1 [Three Musketeers] trait card as this Digimon's bottom digivolution card. Return the rest to the bottom of the deck.",
            "【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の「三銃士」の記述があるカード1枚を手札に加えるか、特徴「三銃士」を持つカード1枚をこのデジモンの進化元の下に置ける。残りはデッキの下に戻す。",
            "【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「三槍手」的卡片加入手牌，或可將1張擁有「三槍手」特徵的卡片放置在此數碼寶貝的進化元下面。其餘卡片放回卡組下面。",
            "【移动时】【登场时】翻开我方卡组最上方的3张卡牌。可以将其中1张记述有“三枪手”的卡牌加入手牌，或可以将其中1张拥有“三枪手”特征的卡牌置于此数码宝贝进化源最下方。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_route(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_route(ctx),
            },
        ),
    ],
    // [Inherited] ＜Retaliation＞ — a role-scoped keyword grant on the carrier.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Three Musketeers] TRAIT carrier — matches BOTH halves (the trait prints the token).
    static MUSK: CardDef = CardDef {
        number: "T-MUSK",
        name: "Musketmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // A TEXT-only member (real allowlisted number, no trait) — hand-add half only.
    static DEPUTY: CardDef = CardDef {
        number: "BT6-060",
        name: "リボルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MUTANT],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    fn drive(mut g: Game, answers: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &MUSK, &DEPUTY, &PLAIN]);
        g.players[0].hand.insert(0, "BT25-078".into());
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut i = 0;
        while r == StepResult::AwaitDecision && i < answers.len() {
            r = resume_with_reveal_order(&mut e, answers[i].clone());
            i += 1;
        }
        assert_eq!(r, StepResult::Idle, "all decisions answered");
        e.committed().clone()
    }

    // [On Play] mode 0: add the [3M]-text card to the hand; the rest go to the deck bottom.
    #[test]
    fn on_play_adds_text_card_to_hand() {
        let mut g = base();
        // deck top→down: MUSK, PLAIN, PLAIN (top = Vec tail).
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-MUSK".into(),
        ];
        // MUSK carries the trait → both halves available → a mode choice, then the add pick.
        let c = drive(g, &[Answer::Number(0), Answer::Indices(vec![0])]);
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-MUSK"),
            "added to hand"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "the 2 unchosen revealed cards returned to the deck"
        );
        assert!(
            !c.players[0].deck.iter().any(|d| d == "T-MUSK"),
            "not returned to the deck"
        );
    }

    // [When Moving] (effect index 0): the §6-4 breeding→battle promotion runs the same body.
    #[test]
    fn when_moving_adds_text_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &MUSK, &DEPUTY, &PLAIN]);
        let mut g = base();
        g.phase = Phase::Breeding;
        g.players[0]
            .breeding
            .push(Instance::new(7, vec!["BT25-078".to_string()]));
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-MUSK".into(),
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            // §6-4 choice with an empty egg deck is [nothing, move]; then the mode + add pick.
            &[
                Answer::Number(1),
                Answer::Number(0),
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0, 1]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7) && c.players[0].breeding.is_empty(),
            "the breeding Digimon moved to the battle area"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-MUSK"),
            "added to hand"
        );
    }

    // Mode 1: the [3M]-TRAIT card is placed as Gazimon's BOTTOM digivolution card.
    #[test]
    fn on_play_places_trait_card_under_self() {
        let mut g = base();
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-MUSK".into(),
            "T-PLAIN".into(),
        ];
        let c = drive(g, &[Answer::Number(1), Answer::Indices(vec![0])]);
        let gazi = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "BT25-078"))
            .expect("Gazimon on the field");
        assert_eq!(
            gazi.stack_bottom().map(String::as_str),
            Some("T-MUSK"),
            "placed at the stack BOTTOM"
        );
        assert!(
            !c.players[0].hand.iter().any(|h| h == "T-MUSK"),
            "not left in the hand"
        );
    }

    // A TEXT-only candidate (no trait): the add is MANDATORY — no mode choice, just the pick.
    #[test]
    fn text_only_candidate_forces_the_hand_add() {
        let mut g = base();
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "BT6-060".into(),
            "T-PLAIN".into(),
        ];
        let c = drive(g, &[Answer::Indices(vec![0])]);
        assert!(
            c.players[0].hand.iter().any(|h| h == "BT6-060"),
            "the text member was added"
        );
    }

    // No candidate at all: reveal only — no decision, everything back to the deck bottom.
    #[test]
    fn no_candidates_reveals_and_bottoms() {
        let mut g = base();
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let c = drive(g, &[]);
        assert_eq!(c.players[0].hand.len(), 0, "nothing added");
        assert_eq!(c.players[0].deck.len(), 4, "all revealed cards returned");
    }

    #[test]
    fn owned_routes_restore_without_a_false_hand_add() {
        static OBSERVER: CardDef = CardDef {
            number: "T-ADD-OBSERVER",
            name: "Hand add observer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::CardAddedToHand,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MUSK, &PLAIN, &OBSERVER]);
        for mode in [0, 1] {
            let mut g = base();
            g.players[0]
                .battle
                .push(Instance::new(1, vec!["T-ADD-OBSERVER".into()]));
            g.players[0].hand = vec!["BT25-078".into(), "T-PLAIN".into()];
            g.players[0].deck = vec![
                "T-PLAIN".into(),
                "T-PLAIN".into(),
                "T-MUSK".into(),
                "T-PLAIN".into(),
            ];
            let mut e = Engine::new(g, &reg);
            let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
            let mut saw_mode = false;
            let mut saw_pick = false;
            for _ in 0..15 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("decision").clone();
                if d.prompt.label.as_ref() == Some(&MODE_PROMPT) {
                    saw_mode = true;
                    assert_eq!(e.game().players[0].deck, ["T-PLAIN"]);
                    assert_eq!(e.game().players[0].hand, ["T-PLAIN"]);
                    assert_eq!(d.prompt.revealed.len(), 3);
                    assert!(e.events().iter().any(|event| matches!(event,
                        ClientEvent::Revealed { player: 0, cards } if cards == &["T-PLAIN", "T-MUSK", "T-PLAIN"]
                    )));
                    e = Engine::restore(e.snapshot(), &reg);
                    r = e.answer_choice(Answer::Number(mode));
                    continue;
                }
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::ChooseCards {
                        options, min, max, ..
                    } => {
                        saw_pick = true;
                        assert_eq!(options, ["T-MUSK"]);
                        assert_eq!((min, max), (1, 1));
                        assert_eq!(e.game().players[0].hand, ["T-PLAIN"]);
                        assert_eq!(e.game().players[0].deck.len(), 1);
                        e = Engine::restore(e.snapshot(), &reg);
                        resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(saw_mode && saw_pick);
            let c = e.committed();
            assert_eq!(
                c.memory,
                if mode == 0 { 4 } else { 3 },
                "only a real hand add fires the observer"
            );
            assert_eq!(
                c.players[0].hand,
                if mode == 0 {
                    vec!["T-PLAIN", "T-MUSK"]
                } else {
                    vec!["T-PLAIN"]
                }
            );
            let gazi = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 30)
                .expect("ガジモン");
            assert_eq!(gazi.stack().len(), if mode == 0 { 1 } else { 2 });
            if mode == 1 {
                assert_eq!(gazi.stack_bottom().map(String::as_str), Some("T-MUSK"));
            }
            assert_eq!(c.players[0].deck, ["T-PLAIN", "T-PLAIN", "T-PLAIN"]);
        }
    }

    // Static shape: the special line's two halves + the inherited ＜Retaliation＞ grant.
    #[test]
    fn static_shape_and_inherited_retaliation() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::ThreeMusketeers)
                    && r.level == Some(2)
                    && r.cost == 0),
            "the [Three Musketeers]-in-text SDC half"
        );
        // A Lv.2 card whose TRAIT prints the token satisfies the text line (Q6379); a Lv.4 one
        // does not, because the level bound is the slot's own.
        static MUSK2: CardDef = CardDef {
            number: "T-MUSK2",
            name: "Musket2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(2),
            traits: &[crate::TypeTrait::THREE_MUSKETEERS],
            ..CardDef::EMPTY
        };
        assert!(crate::TextRef::test_family(crate::TextFamily::ThreeMusketeers).matches(&MUSK2));
        assert!(crate::TextRef::test_family(crate::TextFamily::ThreeMusketeers).matches(&MUSK));
        assert_eq!(MUSK.level, 4, "the Lv.4 carrier fails the slot's level");

        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT25-078".into(), "T-PLAIN".into()]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "[Inherited] ＜Retaliation＞ while buried"
        );
    }

    // The in-text line, actually taken: it is a claim about a real digivolution, so it is proved
    // by completing one. The source deliberately FAILS every printed requirement, so the line that
    // got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "Muskemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::THREE_MUSKETEERS],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["BT25-078".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.memory, 10,
            "the conditional line is free — memory untouched"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT25-078"),
            "digivolved onto the source"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
