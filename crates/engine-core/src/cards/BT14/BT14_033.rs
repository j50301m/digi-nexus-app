//! BT14-033 Patamon（パタモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / digivolve Yellow 0 from Lv.2
//! Traits: Mammal · Form Rookie · Attribute Data
//! [Effect] [Start of Your Main Phase] Search your security stack. This Digimon may digivolve into a
//!   yellow Digimon card with the [Vaccine] trait among them without paying the cost. Then, shuffle
//!   your security stack. If digivolved by this effect, you may place 1 yellow card with the
//!   [Vaccine] trait from your hand at the bottom of your security stack.
//! [Inherited] [Your Turn][Once Per Turn] When a card is added to your security stack, gain 1 memory.
//! [Security] (none)
//! Q&A: Q2407 — you may search your security and choose NOT to digivolve (then just shuffle the
//!   searched cards back). Q2408 — the §8-1-3 digivolution bonus draw happens when the chosen card is
//!   placed on top of this Digimon. Q2409 — the digivolved card's [When Digivolving] resolves AFTER
//!   the rest of this effect (the shuffle + the bottom-of-security placement). Q2410 — if you
//!   digivolved and then place a yellow [Vaccine] from hand into security, THIS card's inherited
//!   [Your Turn] "when a card is added to your security stack" CAN trigger.
//!
//! - Start of Main holds a private Security inspection until routing and shuffle finish. The
//!   selected card uses actual Would/payment/digivolution processing without paying; the bonus
//!   draw completes before the shuffle and the hand-placement question. Failed or declined
//!   digivolution still finishes the inspection, but does not earn the placement rider.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_033::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt14_033::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt14_033::SOURCE_PICK;

use crate::decision::prompt::catalog::bt14_033::PLACE_PICK;

/// A yellow [Vaccine] Digimon card (the security search candidate).
fn yellow_vaccine_digimon() -> CardFilter {
    CardFilter::any()
        .card_type(CardType::Digimon)
        .color(Color::Yellow)
        .with_trait(&crate::card_query::catalog::bt14_033::TRAIT_EXACT_1)
}

/// A yellow [Vaccine] card (any card type — the hand-place rider says "card", not "Digimon").
fn yellow_vaccine(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Yellow)
        && crate::card_query::catalog::bt14_033::TRAIT_EXACT_1.matches(&d)
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::InspectSecurity { player: p }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let Some((target, index)) = ctx.pick_inspected_security_where_gated(
                batch.clone(),
                yellow_vaccine_digimon(),
                &[me],
                |src, card| card.security_digivolution_available(&src),
                &DIGIVOLVE_GATE,
                &SOURCE_PICK,
                &DIGIVOLVE_PICK,
            )?
            else {
                return Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                    batch,
                }]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::DigivolveInspectedSecurity {
                    batch: batch.clone(),
                    index,
                    target,
                    payment: Payment::WithoutPaying,
                }],
                move |_, applied| {
                    let digivolved = applied.took_effect(0);
                    Ok(Outcome::then_sequence(
                        vec![Op::FinishSecurityInspection { batch }],
                        move |ctx, _| {
                            if digivolved {
                                place_yellow_vaccine(ctx)
                            } else {
                                Ok(Outcome::Nothing)
                            }
                        },
                    ))
                },
            ))
        },
    ))
}

fn place_yellow_vaccine(ctx: &Ctx) -> RunResult {
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(yellow_vaccine))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts = hand_cands.iter().map(|(_, c)| c.clone()).collect();
    let picked = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?;
    let Some((index, _)) = picked.first().and_then(|&j| hand_cands.get(j)) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::PlaceHandCardOnSecurityTopFacedown {
            player: ctx.controller,
            index: *index,
            bottom: true,
            face_up: false,
        },
    ]))
}

fn inherited_card_added_gain(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(_added) = ctx.event.security_added_to(ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-033",
    name: "パタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When a card is added to your security stack, gain 1 memory.",
                "【自分のターン】［ターンに1回］自分のセキュリティが増えたとき、メモリー+1。",
                "【我方回合】［每回合1次］我方安全區卡片增加時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的安防卡牌增加时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] Search your security stack. This Digimon may digivolve into a yellow Digimon card with the [Vaccine] trait among them without paying the cost. Then, shuffle your security stack. If digivolved by this effect, you may place 1 yellow card with the [Vaccine] trait from your hand at the bottom of your security stack.",
                "【自分のメインフェイズ開始時】自分のセキュリティを全て確認する。このデジモンをその中の特徴に「ワクチン種」を持つ黄のデジモンカードにコストを支払わずに進化できる。その後、自分のセキュリティをシャッフルする。この効果で進化したなら、手札の特徴に「ワクチン種」を持つ黄のカード1枚を自分のセキュリティの下に置ける。",
                "【我方主要階段開始時】確認我方安全區全數卡片。此數碼寶貝不需耗費消耗值即可進化成其中擁有「疫苗種」特徵黃色的數碼寶貝卡。之後，將我方安全區卡片洗牌。若以此效果進化，可以將1張手牌中擁有「疫苗種」特徵黃色的卡片放置在我方安全區下面。",
                "【我方的主要阶段开始时】确认我方所有的安防卡牌内容。可以不支付费用将此数码宝贝进化成其中拥有“疫苗种”特征的黄色数码宝贝卡牌。此后，将我方的安防卡牌进行洗牌。若选择通过此效果进化，则可以将手牌中1张拥有“疫苗种”特征的黄色卡牌置于我方安防区最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::new(
            When::CardAddedToSecurity,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_card_added_gain(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow [Vaccine] Champion that digivolves from a yellow Lv.3 (so Patamon's top accepts it).
    static ANGEMON: CardDef = CardDef {
        number: "T-ANG",
        name: "エンジェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YV_HAND: CardDef = CardDef {
        number: "T-YV",
        name: "Yellowvac",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: digivolve Patamon into the yellow [Vaccine] security card, then
    // shuffle, then place a yellow [Vaccine] from hand at the bottom of security.
    #[test]
    fn start_of_main_digivolves_from_security_then_places() {
        let reg = Registry::new(vec![&CARD, &ANGEMON, &FILLER, &YV_HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires Start-of-Main
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-033"])); // Patamon (Lv.3) to digivolve
        // The only eligible rider card comes from the actual digivolution draw.
        g.players[0].deck = vec!["T-YV".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-ANG".into()), // the yellow [Vaccine] Champion to digivolve into
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // The digivolve pick offers T-ANG; the place pick offers T-YV.
                    let pos = options
                        .iter()
                        .position(|c| c == "T-ANG" || c == "T-YV")
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Patamon digivolved into Angemon (its top is now T-ANG, with Patamon as a dv-card).
        let pat = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            pat.stack_top().map(String::as_str),
            Some("T-ANG"),
            "digivolved into Angemon"
        );
        assert!(
            pat.stack().contains(&"BT14-033".to_string()),
            "Patamon is now a dv-card"
        );
        // The yellow [Vaccine] from hand was placed at the bottom of security (security index 0).
        assert_eq!(
            c.players[0]
                .security
                .first()
                .map(|s| s.card.number().clone()),
            Some("T-YV".to_string()),
            "yellow [Vaccine] placed at the bottom of security"
        );
    }

    #[test]
    fn inspected_security_is_protected_during_would_and_restores_at_a_question() {
        static OBSERVER_GATE: PromptRef = PromptRef::new(
            "Observe digivolution?",
            "進化を観測する？",
            "觀測進化？",
            "观测进化？",
        );
        static OBSERVER: CardDef = CardDef {
            number: "T-SEC-WOULD",
            name: "Security observer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.pick_yesno_prompt(&OBSERVER_GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                            crate::OpData::GainMemory {
                                player: 0,
                                delta: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ANGEMON, &FILLER, &YV_HAND, &OBSERVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &[CARD.number]));
        g.players[0].battle.push(inst(2, &[OBSERVER.number]));
        g.players[0].security = vec![
            SecCard::down(FILLER.number.into()),
            SecCard::down(ANGEMON.number.into()),
        ];
        g.players[0].deck = vec![YV_HAND.number.into()];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::AdvancePhase);
        let mut saw_would = false;
        for _ in 0..16 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = e.decision().expect("question").clone();
            if decision.prompt.source_iid == Some(1) {
                assert_eq!(
                    decision.prompt.source.as_deref(),
                    Some(CARD.number),
                    "the original printed Start-of-Main effect owns every continuation"
                );
                assert!(decision.prompt.inherited_from.is_none());
                assert!(decision.prompt.invoked_from.is_none());
                if decision.prompt.label.as_ref() == Some(&PLACE_PICK) {
                    assert_eq!(
                        e.game().players[0].battle[0]
                            .stack()
                            .last()
                            .map(String::as_str),
                        Some(ANGEMON.number)
                    );
                    e = Engine::restore(e.snapshot(), &reg);
                    assert_eq!(e.decision(), Some(&decision));
                }
            }
            if decision.prompt.source.as_deref() == Some(OBSERVER.number) {
                assert!(!saw_would, "Would runs once");
                saw_would = true;
                assert_eq!(crate::Board::full(e.game(), 0).security_len(0), 2);
                assert!(e.game().players[0].trash.is_empty());
                e = Engine::restore(e.snapshot(), &reg);
                assert_eq!(e.decision(), Some(&decision));
            }
            result = match decision.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards {
                    options,
                    min: 0,
                    max: 0,
                    ..
                } if options.is_empty() => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChooseCards { options, .. } => {
                    let index = options
                        .iter()
                        .position(|card| card == ANGEMON.number || card == YV_HAND.number)
                        .expect("security card or newly drawn hand card");
                    e.answer_choice(Answer::Indices(vec![index]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert!(saw_would, "free Security digivolution still opens Would");
        assert_eq!(result, StepResult::Idle);
        let board = e.committed();
        assert_eq!(
            board.players[0].battle[0].stack(),
            &[CARD.number, ANGEMON.number]
        );
        assert!(
            board.players[0].trash.is_empty(),
            "other effects cannot trash inspected cards"
        );
        assert!(board.players[0].hand.is_empty());
        assert_eq!(board.players[0].security.len(), 2);
        assert_eq!(board.players[0].security[0].card, YV_HAND.number);
        assert_eq!(board.memory, 5, "Would Gain1 and inherited Gain1");
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_digivolve_offers_only_lines_that_accept_this_digimon() {
        let reg = Registry::new(vec![&CARD, &ANGEMON, &FILLER, &YV_HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires Start-of-Main
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-033"])); // Patamon (Lv.3) to digivolve
        g.players[0].hand = vec!["T-YV".into()]; // a yellow [Vaccine] to place into security
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 digivolution draw
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-ANG".into()), // the yellow [Vaccine] Champion to digivolve into
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
        assert_eq!(
            prompts,
            ["YesNo", "Cards[\"T-ANG\"] 1..1", "Cards[\"T-YV\"] 0..1"]
        );
    }

    // Inherited [Your Turn][OPT]: when a card is added to your security stack, gain 1 memory.
    #[test]
    fn inherited_gains_memory_on_security_add() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 50;
        // Patamon as a dv-card under a host (its inherited box live); an effect adds to security.
        g.players[0].battle.push(inst(1, &["BT14-033", "T-FILL"]));
        g.players[0].deck = vec!["T-FILL".into()]; // a card for ＜Recovery＞ to push to security
        // Drive a security add directly via a helper card.
        // Use a simple Op via a [Main] card: a yellow [Vaccine] in hand placed on security.
        g.players[0].hand = vec!["T-YV".into()];
        let before = g.memory;
        // Apply a ToSecurityFromDeck through a minimal driver: a [Main] effect on a second card.
        // Simpler: assert the trigger by applying RecoveryDeck via a token Main card.
        // Use a small inline card.
        static ADDER: CardDef = CardDef {
            number: "T-ADD",
            name: "Addermon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ToSecurityFromDeck {
                                player: ctx.controller,
                                n: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILLER, &YV_HAND, &ADDER]);
        g.players[0].battle.push(inst(2, &["T-ADD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.memory > before,
            "inherited gained memory off the security add"
        );
    }
}
