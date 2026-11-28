//! BT21-071 Scopemon（スコープモン） — Digimon / Purple / Lv.4 / DP 4000 / play 4 / Sup./Appmon / Tool / [Monitoring].
//! Digivolve: 紫 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [On Play] [When Digivolving] By placing 1 card with the [Appmon] or [Three Musketeers] trait from
//!     your hand or trash as 1 of your Digimon's bottom digivolution card, gain 1 memory.
//!   [Link DP] +3000 DP
//! [Link Effect]
//!   ＜Link＞ [Appmon] trait: Cost 2
//!   [When Linking] ＜Draw 2＞ and trash 2 cards in your hand.
//! [Security] (none)
//! Q&A: Q4577 — "[X] in its text" = the §X superset. The digivolve "[Three Musketeers] in text" line is
//!   an `in_text` slot: the source needs the token in its TEXT, not the trait.
//!
//! - "Tool" attribute is not a §2-6 `Attribute` variant → `Attribute::Absent`, the word carried in `traits`. Type [Monitoring].
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (§15-7 "by placing X, gain memory"): place 1
//!   [Appmon]/[Three Musketeers] TRAIT card from hand/trash under a chosen Digimon as its BOTTOM
//!   digivolution card, then gain 1 memory. Labeled yes/no gate (offered when a placeable card AND a
//!   host Digimon exist), then which-card / which-host picks.
//! - link ＜Link＞ + `[When Linking]` (`ActiveAt::Link`, HOST acting): ＜Draw 2＞ as step 1, then
//!   a forced trash of 2 cards out of the hand it produced (§3-1-2-2-1: the deck is private, so the
//!   cards about to be drawn are not candidates).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_071::HOST_PICK;
use crate::decision::prompt::catalog::bt21_071::LINK_TRASH_PICK;
use crate::decision::prompt::catalog::bt21_071::PLACE_GATE;
use crate::decision::prompt::catalog::bt21_071::PLACE_PICK;

/// "a card with the [Appmon] or [Three Musketeers] trait" (the TRAIT — any card type, per "1 card").
fn appmon_or_3m_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt21_071::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt21_071::TRAIT_EXACT_2.matches(&d)
}

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: appmon_or_3m_trait,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
            prompt: &HOST_PICK,
            auto_single: true,
        },
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }
    }),
});

/// `[Link Effect] [When Linking]`: ＜Draw 2＞ as step 1, then trash 2 cards of the hand it produced.
fn when_linking_draw2_trash2(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            let want = hand.len().min(2);
            let picks = if want == 0 {
                Vec::new()
            } else {
                ctx.pick_from_cards_prompt(hand, want as u8, want as u8, &LINK_TRASH_PICK)?
            };
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: p,
                indices: picks,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-071",
    name: "スコープモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Three Musketeers] in text: Cost 2.
        DigivolveReq {
            level: Some(3),
            in_text: Some(TextToken::ThreeMusketeers),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MONITORING],
    attribute: Attribute::Tool,
    form: Form::AppSuper,
    link_dp: 3000,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 card with the [Appmon] or [Three Musketeers] trait from your hand or trash as 1 of your Digimon's bottom digivolution card, gain 1 memory.",
                "【登場時】【進化時】自分の手札/トラッシュから、特徴に「アプモン」/「三銃士」を持つカード1枚を自分のデジモン1体の進化元の下に置くことで、メモリー+1。",
                "【登場時】【進化時】從我方手牌/廢卡區中，將1張擁有「APP獸」/「三槍手」特徵的卡片放置在我方1隻數碼寶貝的進化元下面，記憶體+1。",
                "【登场时】【进化时】可从我方的手牌/废弃区中，将1张拥有“应用兽”/“三枪手”特征的卡牌置于我方1只数码宝贝的进化源最下方，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[2],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] ＜Draw 2＞ and trash 2 cards in your hand.",
                "【リンク時】≪2ドロー≫し、自分の手札2枚を破棄する。",
                "【連線時】《2抽》、並廢除我方手牌2張。",
                "【链接时】《抽2张卡》，并丢弃我方的2张手牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_draw2_trash2(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APPMON: CardDef = CardDef {
        number: "T-APP",
        name: "Appmonish",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::ThreeMusketeers) && r.cost == 2)
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::ThreeMusketeers).matches(&CARD),
            "071 whitelisted as [3M]-in-text"
        );
    }

    // [When Digivolving]: place an [Appmon] card from hand under a Digimon → gain 1 memory (separate
    // effect slot from [On Play]'s identical body).
    #[test]
    fn when_digivolving_place_and_gain_memory() {
        static SRC3: CardDef = CardDef {
            number: "T-S3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &APPMON, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].battle.push(inst(2, &["T-HOST"])); // host Digimon
        g.players[0].hand = vec!["BT21-071".into(), "T-APP".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    options, locations, ..
                } => {
                    let card = options
                        .iter()
                        .position(|card| card == "T-APP")
                        .expect("Appmon source");
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("chosen host");
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(
            host.stack().iter().any(|x| x == "T-APP"),
            "[Appmon] placed under the host on digivolve"
        );
    }

    #[test]
    fn when_linking_draws_two_trashes_two() {
        static HOST71: CardDef = CardDef {
            number: "T-H71",
            name: "Host71mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST71, &APPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-H71"])); // an [Appmon] host
        g.players[0].hand = vec!["BT21-071".into()]; // Scopemon as a link card
        g.players[0].deck = vec!["T-APP".into(), "T-APP".into()]; // the 2 to-be-drawn cards
        let hand_before = 0; // after playing Scopemon as the link source, hand is empty pre-draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    e.answer_choice(Answer::Indices((0..options.len()).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "drew 2 then trashed the same 2 (net hand size unchanged)"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-APP").count(),
            2,
            "the 2 drawn cards were trashed"
        );
    }

    // [On Play]: place an [Appmon] card from hand under a Digimon → gain 1 memory.
    #[test]
    fn on_play_place_and_gain_memory() {
        let reg = Registry::new(vec![&CARD, &APPMON, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST"])); // host Digimon
        g.players[0].hand = vec!["BT21-071".into(), "T-APP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            host.stack().iter().any(|x| x == "T-APP"),
            "[Appmon] placed under the host"
        );
        // memory: 4 − 4 (play) + 1 (effect) = 1.
        assert_eq!(c.memory, 1, "gained 1 memory");
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the link trash picks out of the hand ＜Draw 2＞ produced. With an
    // empty hand nothing is picked, however full the deck is.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &APPMON]);
        let mut g = Game::new();
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-APP".into(); 4];
        let answers = [Answer::Indices(vec![0, 1])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT21-071".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::WhenLinking,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            when_linking_draw2_trash2(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 2 }]
        ));
        let crate::OutcomeData::Sequence(tail) = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause") else {
            panic!("the trash op is always emitted");
        };
        assert!(
            matches!(
                tail.as_slice(),
                [crate::OpData::TrashFromHand { player: 0, indices }] if indices.is_empty()
            ),
            "an empty hand has nothing to trash; the deck top is not a candidate: {tail:?}"
        );
    }
}
