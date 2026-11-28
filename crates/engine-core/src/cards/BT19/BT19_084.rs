//! BT19-084 Winr（サイキヨ） — Tamer / Green / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] If you have face-up security cards, gain 1 memory.
//!   [Main] By suspending this Tamer, 1 of your Digimon may digivolve into a Digimon card in your face-up
//!     security cards. If this effect digivolved, you may place 1 Digimon card with the [Royal Base] trait
//!     from your hand face up as the bottom security card.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q3147-Q3150 — a card placed face up in security stays revealed (its {Security}/[Security] rules
//!   otherwise apply as normal); a shuffle flips face-up cards face down.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! JA 「…自分のデジモン1体を…進化させる」: the digivolution after the suspend is mandatory; EN/繁中/簡中
//! print "may" (docs/official-card-text-overrides.md, JA takes priority).
//!
//! References: Q2372, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_084::DIGIVOLVE_DIGIMON_PICK;
use crate::decision::prompt::catalog::bt19_084::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt19_084::DIGIVOLVE_SEC_PICK;
use crate::decision::prompt::catalog::bt19_084::PLACE_PICK;

/// A [Royal Base]-trait Digimon card (the hand-place rider candidate).
fn royal_base_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt19_084::TRAIT_EXACT_1.matches(&d)
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let has_faceup = ctx.game.security_face_up(p).next().is_some();
    if !has_faceup {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: p,
        delta: 1,
    }]))
}

const MAIN_DIGIVOLVE_FROM_FACEUP_SECURITY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer; can't pay ⇒ no-op.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: "1 of your Digimon digivolves into a Digimon card in your FACE-UP security cards"
        // is the BENEFIT — an empty face-up stack, or no Digimon a line accepts, does not withhold the
        // cost's offer. The pairing is found in the continuation, on the board the cost left.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // Pick which of your Digimon digivolves, then which face-up security card into.
            let eligible: Vec<Iid> = ctx
                .game
                .battle(p)
                .filter(|i| {
                    !ctx.face_up_security_digivolution_candidates(&i.iid(), |_| true)
                        .is_empty()
                })
                .map(|i| i.iid())
                .collect();
            // JA「…進化させる」: once the suspend is paid the digivolution is not optional (the EN
            // "may" is the minority reading; see docs/official-card-text-overrides.md). Only the
            // pairing is chosen; no eligible pairing means the benefit simply cannot happen.
            if eligible.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(eligible, 1, 1, &DIGIVOLVE_DIGIMON_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let sec_cands = ctx.face_up_security_digivolution_candidates(&target, |_| true);
            let opts: Vec<CardId> = sec_cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&j) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_SEC_PICK)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&(sec_index, _)) = sec_cands.get(j) else {
                return Ok(Outcome::Nothing);
            };
            // "If this effect DIGIVOLVED, you may place 1 [Royal Base] Digimon from hand face up
            // as the BOTTOM security card." — the rider follows the digivolve op's own report; a
            // digivolve the board refused buys nothing.
            Ok(Outcome::then_sequence(
                vec![Op::DigivolveFromSecurity {
                    target,
                    sec_index,
                    // No "without paying" in the text, so the cost is paid (Q2372).
                    payment: Payment::FULL,
                }],
                move |ctx, applied| {
                    if !applied.took_effect(0) {
                        return Ok(Outcome::Nothing);
                    }
                    let place_cands: Vec<(usize, CardId)> = ctx
                        .game
                        .own_hand()
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| ctx.registry.get(c).is_some_and(royal_base_digimon))
                        .map(|(i, c)| (i, c.clone()))
                        .collect();
                    if !place_cands.is_empty()
                        && let Some(&k) = ctx
                            .pick_from_cards_prompt(
                                place_cands.iter().map(|(_, c)| c.clone()).collect(),
                                0,
                                1,
                                &PLACE_PICK,
                            )?
                            .first()
                        && let Some(&(index, _)) = place_cands.get(k)
                    {
                        return Ok(Outcome::Sequence(vec![
                            Op::PlaceHandCardOnSecurityTopFacedown {
                                player: p,
                                index,
                                bottom: true,
                                face_up: true,
                            },
                        ]));
                    }
                    Ok(Outcome::Nothing)
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-084",
    name: "サイキヨ",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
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
                "[Start of Your Main Phase] If you have face-up security cards, gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の表向きのセキュリティがあるなら、メモリー+1。",
                "【我方主要階段開始時】若我方安全區有正面朝上的卡片，記憶體+1。",
                "【我方的主要阶段开始时】若我方持有正面朝上的安防卡牌，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By suspending this Tamer, 1 of your Digimon may digivolve into a Digimon card in your face-up security cards. If this effect digivolved, you may place 1 Digimon card with the [Royal Base] trait from your hand face up as the bottom security card.",
                "【メイン】このテイマーをレストさせることで、自分のデジモン1体を自分の表向きのセキュリティのデジモンカードに進化させる。この効果で進化したなら、自分の手札から、特徴に「ローヤルベース」を持つデジモンカード1枚をセキュリティの下に表向きで置ける。",
                "【主要】使此馴獸師休息，我方1隻數碼寶貝可以進化成我方安全區正面朝上的數碼寶貝卡。若以此效果進化，從我方手牌中，可將1張擁有「皇家基地」特徵的數碼寶貝卡正面朝上放置在安全區下面。",
                "【主要】可将此驯兽师转换为休息状态，并将我方1只数码宝贝进化成我方安防区中正面朝上的数码宝贝卡牌。若通过此效果进化，则可以从我方的手牌中，将1张拥有“皇家基地”特征的数码宝贝卡牌正面朝上置于安防区最下方。",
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
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
                // performed — an already-suspended or suspend-locked source cannot pay.
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| {
                        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                    })
                })),
                stages: &MAIN_DIGIVOLVE_FROM_FACEUP_SECURITY_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.4 Digimon source (the one that digivolves).
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A green Lv.5 Digimon that digivolves from a green Lv.4 — placed FACE UP in security as the target.
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A [Royal Base] Digimon in hand (the rider).
    static ROYAL_BASE: CardDef = CardDef {
        number: "T-RB",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    // [Start of Your Main Phase]: a face-up security card → gain 1 memory.
    #[test]
    fn start_main_faceup_security_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.phase = Phase::Breeding; // one AdvancePhase → Main fires [Start of Your Main Phase]
        g.memory = 3;
        g.players[0].battle.push(on_field(1, "BT19-084"));
        g.players[0].security = vec![SecCard::up("T-FILL".into()), SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            4,
            "+1 memory for having a face-up security card"
        );
    }

    // No face-up security → no memory.
    #[test]
    fn start_main_no_faceup_no_memory() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.phase = Phase::Breeding;
        g.memory = 3;
        g.players[0].battle.push(on_field(1, "BT19-084"));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "no face-up security → no memory");
    }

    // [Main]: suspend Winr → a green Lv.4 digivolves into the FACE-UP Lv.5 security card, then place a
    // [Royal Base] from hand face up as the bottom security card (N2).
    #[test]
    fn main_digivolves_from_faceup_security_then_places_royal_base() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &GREEN5, &ROYAL_BASE, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT19-084")); // Winr (the [Main] activator)
        g.players[0].battle.push(on_field(2, "T-G4")); // green Lv.4 source
        g.players[0].hand = vec!["T-RB".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
        // Security: bottom (index 0) face down, then the FACE-UP Green5 target on top.
        g.players[0].security = vec![SecCard::down("T-FILL".into()), SecCard::up("T-G5".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // Pick the Green5 (digivolve target) or the Royal Base (place rider), whichever this is.
                    let pos = options
                        .iter()
                        .position(|c| c == "T-G5" || c == "T-RB")
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The green Lv.4 (iid 2) digivolved into the Green5 security card.
        let mon = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the source");
        assert_eq!(
            mon.stack_top().map(String::as_str),
            Some("T-G5"),
            "digivolved into the face-up security Digimon"
        );
        assert!(
            mon.stack().contains(&"T-G4".to_string()),
            "the source is now a digivolution card"
        );
        // Winr suspended as the cost.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Winr suspended"
        );
        // The [Royal Base] from hand was placed FACE UP at the bottom (index 0) of security.
        let bottom = c.players[0]
            .security
            .first()
            .expect("a bottom security card");
        assert_eq!(
            bottom.card, "T-RB",
            "[Royal Base] placed at the bottom of security"
        );
        assert!(bottom.faceup, "N2: placed FACE UP");
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-RB"),
            "the placed card left the hand"
        );
    }

    #[test]
    fn paid_suspend_commits_the_digivolution() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &GREEN5, &ROYAL_BASE, &FILLER]);
        let mut g = game();
        g.players[0].battle = vec![on_field(1, CARD.number), on_field(2, GREEN4.number)];
        g.players[0].hand = vec![ROYAL_BASE.number.into()];
        g.players[0].deck = vec![FILLER.number.into()];
        g.players[0].security = vec![SecCard::up(GREEN5.number.into())];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::ActivateMain { iid: 1 });
        let mut picked_digimon = false;
        for _ in 0..12 {
            if result == StepResult::Idle {
                break;
            }
            let decision = e.decision().expect("question").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && decision
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(decision.prompt.label.as_ref())
                    != Some(DIGIVOLVE_GATE.text())
            {
                result = e.resume(Answer::Optional(None));
                continue;
            }
            result = match decision.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm
                    if decision
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(decision.prompt.label.as_ref())
                        == Some(&DIGIVOLVE_GATE) =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                // No second yes/no after the cost: JA 「進化させる」.
                DecisionKind::ChooseDigimon { min, .. }
                    if decision.prompt.label.as_ref() == Some(&DIGIVOLVE_DIGIMON_PICK) =>
                {
                    assert!(e.game().players[0].battle[0].suspended);
                    assert_eq!(
                        min, 1,
                        "the digivolution is mandatory once the cost is paid"
                    );
                    picked_digimon = true;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the [Royal Base] rider
                other => panic!("unexpected question {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert!(picked_digimon);
        assert!(e.committed().players[0].battle[0].suspended);
        assert_eq!(
            e.committed().players[0].battle[1].stack(),
            &[GREEN4.number.to_string(), GREEN5.number.to_string()],
            "the face-up security card became the new top"
        );
    }

    // "If this effect digivolved" reads the digivolve op's report: a source that "can't digivolve"
    // (§15-1-3, ST17-08) makes the op fail, and then the [Royal Base] rider does not happen.
    #[test]
    fn a_refused_digivolve_withholds_the_royal_base_placement() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &GREEN5, &ROYAL_BASE, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT19-084"));
        let mut src = on_field(2, "T-G4");
        src.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Digivolve),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["T-RB".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down("T-FILL".into()), SecCard::up("T-G5".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options
                        .iter()
                        .position(|c| c == "T-G5" || c == "T-RB")
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-G4"),
            "the locked source did not digivolve"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RB"),
            "so the [Royal Base] rider never placed anything"
        );
        assert!(
            c.players[0].security.iter().all(|s| s.card != "T-RB"),
            "and nothing reached the security stack"
        );
    }

    // §15-7-5: an empty face-up security stack is the benefit being empty — the cost's gate is still
    // offered, the Tamer really suspends, and no "processing condition unmet" is reported.
    #[test]
    fn the_digivolve_gate_is_offered_with_no_faceup_security() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT19-084"));
        g.players[0].battle.push(on_field(2, "T-G4"));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down("T-FILL".into())]; // face DOWN — nothing to digivolve into
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DIGIVOLVE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DIGIVOLVE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the digivolve gate was still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Main] is a no-op when Winr is already suspended (can't pay the cost).
    #[test]
    fn main_no_op_when_suspended() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &GREEN5, &FILLER]);
        let mut g = game();
        let mut winr = on_field(1, "BT19-084");
        winr.suspended = true;
        g.players[0].battle.push(winr);
        g.players[0].battle.push(on_field(2, "T-G4"));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::up("T-G5".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle,
            "no-op while suspended"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack()
                .last()
                .map(String::as_str),
            Some("T-G4"),
            "the source did not digivolve"
        );
    }

    #[test]
    fn security_plays_winr_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT19-084".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-084")),
            "Winr played from security for free"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: an activation-type box is not declarable while its cost cannot be performed.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &GREEN5, &ROYAL_BASE, &FILLER]);
        let mut g = game();
        g.players[0]
            .battle
            .push(suspend_locked(on_field(1, "BT19-084")));
        g.players[0].battle.push(on_field(2, "T-G4"));
        g.players[0].hand = vec!["T-RB".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down("T-FILL".into()), SecCard::up("T-G5".into())];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Winr cannot declare the [Main]: {legal:?}"
        );
    }
}
