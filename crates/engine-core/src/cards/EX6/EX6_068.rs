//! EX6-068 Descent of the Three Great Angels（三大天使降臨） — Option / Yellow / play cost 5 / [Three Great Angels].
//! [Effect]
//!   [Main] You may place 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait
//!     from your hand at the bottom of your security stack. Then, place this card in the battle area.
//!   [All Turns] When one of your Digimon with the [Angel] or [Archangel] trait is deleted, ＜Delay＞.
//!     ・Search your security stack. You may play 1 Digimon card with the [Three Great Angels] trait
//!       among them without paying the cost. Then, shuffle your security stack.
//! [Inherited] (none)
//! [Security] [Security] Place this card in the battle area.
//! Q&A:
//!   Q3818 — the `[Main]` "place 1 Angel-family card at the bottom of security" is OPTIONAL; you may
//!     place NOTHING and still place this card in the battle area.

use crate::card_query::catalog::ex6_068 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_068::DELAY_GATE;
use crate::decision::prompt::catalog::ex6_068::DELAY_PICK;
use crate::decision::prompt::catalog::ex6_068::PLACE_PICK;

/// A Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait (the hand-place cand).
fn angel_family_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex6_068::PRINTED_1.matches(&d)
            || crate::card_query::catalog::ex6_068::PRINTED_2.matches(&d)
            || crate::card_query::catalog::ex6_068::TRAIT_EXACT_1.matches(&d))
}

/// `[Main]`: optionally place an Angel-family hand Digimon at the bottom of security, then place this
/// Option in the battle area.
fn main_place_then_battle(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // Q3818: the placement is OPTIONAL — a labeled yes/no gate over the hand candidates (skip if none).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(angel_family_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&j) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first()
            && let Some((index, _)) = cands.get(j)
        {
            ops.push(Op::PlaceHandCardOnSecurityTopFacedown {
                player: p,
                index: *index,
                bottom: true, // "at the bottom of your security stack" (§3-1-3-5 face down)
                face_up: false,
            });
        }
    }
    // "Then, place this card in the battle area." (§16-17 — unconditional, even with no placement.)
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// effect[1] `[All Turns]` ＜Delay＞: when one of your [Angel]/[Archangel] Digimon is deleted, by
/// trashing this Option, play a [Three Great Angels] Digimon from your security free, then shuffle.
const DELAY_WHEN_ANGEL_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.facts.as_ref().is_some_and(|f| {
                    f.is_digimon
                        && (f.matches_trait(&query::PRINTED_1)
                            || f.matches_trait(&query::PRINTED_2))
                })
        }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }

        // §15-7-5: the §16-17 trash cost stands on its own — whether security holds a playable
        // [Three Great Angels] is read after it is paid.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::then_sequence(
                vec![Op::InspectSecurity { player: p }],
                move |ctx, applied| {
                    let Some(batch) = applied.reveal_batch(0) else {
                        return Ok(Outcome::Nothing);
                    };
                    let filter = CardFilter::any().card_type(CardType::Digimon).any_traits(
                        const { &[&crate::card_query::catalog::ex6_068::TRAIT_EXACT_1] },
                    );
                    match ctx.for_play(
                        ctx.controller,
                        CardZone::Security,
                        ctx.pick_inspected_security_card_gated(
                            batch.clone(),
                            filter,
                            &DELAY_GATE,
                            &DELAY_PICK,
                        ),
                    )? {
                        Some(index) => Ok(Outcome::then_sequence(
                            vec![Op::PlayInspectedSecurity {
                                batch: batch.clone(),
                                index,
                                trigger_on_play: true,
                                enters_suspended: false,
                            }],
                            move |_, _| {
                                Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                                    batch,
                                }]))
                            },
                        )),
                        None => Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                            batch,
                        }])),
                    }
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX6-068",
    name: "三大天使降臨",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::THREE_GREAT_ANGELS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may place 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait from your hand at the bottom of your security stack. Then, place this card in the battle area.",
                "【メイン】自分の手札から、特徴に「天使型」/「大天使型」/「三大天使」を持つデジモンカード1枚を自分のセキュリティの下に置ける。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌中，可將1張擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝卡放置在我方安全區下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌中，将1张拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝卡牌置于我方安防区最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your Digimon with the [Angel] or [Archangel] trait is deleted, ＜Delay＞.・Search your security stack. You may play 1 Digimon card with the [Three Great Angels] trait among them without paying the cost. Then, shuffle your security stack.",
                "【お互いのターン】特徴に「天使型」/「大天使型」を持つ自分のデジモンが消滅したとき、≪ディレイ≫。・自分のセキュリティを全て確認する。その中の特徴に「三大天使」を持つデジモンカード1枚をコストを支払わずに登場できる。その後、自分のセキュリティをシャッフルする。",
                "【雙方回合】我方擁有「天使型」/「大天使型」特徵的數碼寶貝消滅時，《延遲》。・確認我方安全區全數卡片。其中1張擁有「三大天使」特徵的數碼寶貝卡不需耗費消耗值即可登場。之後，將我方安全區卡片洗牌。",
                "【双方的回合】当我方拥有“天使型”/“大天使型”特征的数码宝贝被消灭时，《延迟》。\n·确认我方所有的安防卡牌内容。可以不支付费用登场其中1张拥有“三大天使”特征的数码宝贝卡牌。此后，将我方的安防卡牌进行洗牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_place_then_battle(ctx),
        }),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_WHEN_ANGEL_DELETED_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Angel] Digimon — the hand-place candidate + the deletion trigger.
    static ANGEL: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    // A [Three Great Angels] Digimon — the ＜Delay＞ security-play target.
    static TGA: CardDef = CardDef {
        number: "T-TGA",
        name: "マスティモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::THREE_GREAT_ANGELS],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A helper whose [Main] deletes iid 10 (an effect deletion of the Angel).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: place an [Angel] at the bottom of security, then land in the battle area.
    #[test]
    fn main_places_angel_bottom_then_lands() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-068".into(), "T-ANG".into()];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].battle.push(inst(1, &["T-FILL"])); // §4-22: a yellow field card to use the Option
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let bottom = c.players[0]
            .security
            .first()
            .expect("a bottom security card");
        assert_eq!(bottom.card, "T-ANG", "the [Angel] was placed at the bottom");
        assert!(!bottom.faceup, "§3-1-3-5: face down");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-068")),
            "the Option landed in the battle area"
        );
    }

    // Q3818: decline the placement — still place the Option in the battle area (security untouched).
    #[test]
    fn main_declines_placement_still_lands() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-068".into(), "T-ANG".into()];
        g.players[0].security = vec!["T-FILL".into()];
        g.players[0].battle.push(inst(1, &["T-FILL"])); // §4-22: a yellow field card to use the Option
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseCards { min: 0, .. }
            ));
            r = e.answer_choice(Answer::Indices(vec![])); // decline the optional placement
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ANG"),
            "the [Angel] stayed in hand (declined)"
        );
        assert_eq!(c.players[0].security.len(), 1, "security untouched");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-068")),
            "the Option still landed in the battle area"
        );
    }

    // ＜Delay＞: an effect deletes your [Angel] Digimon → the placed Option plays a [Three Great
    // Angels] from security free, then shuffles. Revert-proof: without the observer the TGA stays in
    // security and never enters the battle area.
    #[test]
    fn delay_plays_three_great_angels_from_security() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &TGA, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // [All Turns]
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-068"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(10, &["T-ANG"])); // the [Angel] to be deleted
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the deleter
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TGA".into()), // the [Three Great Angels] to play
            SecCard::down("T-FILL".into()),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-TGA").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ gate fired on the Angel deletion");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TGA")),
            "the [Three Great Angels] was played from security"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_delay_offers_only_the_matching_security_cards() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &TGA, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // [All Turns]
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-068"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(10, &["T-ANG"])); // the [Angel] to be deleted
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the deleter
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TGA".into()), // the [Three Great Angels] to play
            SecCard::down("T-FILL".into()),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(prompts, ["YesNo", "YesNo", "Cards[\"T-TGA\"] 1..1"]);
    }

    // §15-7-5: no [Three Great Angels] still pays ＜Delay＞, privately inspects security, then shuffles.
    #[test]
    fn delay_inspects_no_match_after_paying_and_still_shuffles() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &TGA, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-068"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(10, &["T-ANG"])); // the [Angel] to be deleted
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the deleter
        // Security holds no [Three Great Angels]; the face-up card is the shuffle probe.
        g.players[0].security = vec![SecCard::up("T-FILL".into()), SecCard::down("T-FILL".into())];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_private_ack = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards {
                    options,
                    min: 0,
                    max: 0,
                    ..
                } => {
                    assert!(options.is_empty(), "the nonmatching security stays private");
                    saw_private_ack = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            saw_private_ack,
            "the paid ＜Delay＞ still pauses for the full security inspection"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the §16-17 cost really was paid (the Option was trashed)"
        );
        assert!(
            c.players[0].security.iter().all(|s| !s.faceup),
            "裁決 61: the security stack was still shuffled (every card is face down again)"
        );
    }

    // §16-17: the placing turn, the ＜Delay＞ can't activate — no gate.
    #[test]
    fn delay_same_turn_placement_never_prompts() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &TGA, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        let mut opt = inst(1, &["EX6-068"]).with_effect_placement();
        opt.entered_turn = 6; // placed THIS turn → locked
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(10, &["T-ANG"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].security = vec![SecCard::down("T-TGA".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stays (same-turn lock)"
        );
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-TGA"),
            "the [Three Great Angels] stayed in security"
        );
    }

    // ＜Delay＞ does NOT fire when a NON-Angel Digimon is deleted.
    #[test]
    fn delay_skips_non_angel_deletion() {
        let reg = Registry::new(vec![&CARD, &FILL, &TGA, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-068"]).with_effect_placement());
        g.players[0].battle.push(inst(10, &["T-FILL"])); // a NON-Angel Digimon
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].security = vec![SecCard::down("T-TGA".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option is untouched (non-Angel deletion)"
        );
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-TGA"),
            "the [Three Great Angels] stayed in security"
        );
    }

    // [Security]: place this Option in the battle area.
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["EX6-068".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-068")),
            "the Option was placed in the battle area from security"
        );
    }
}
