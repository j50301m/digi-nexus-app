//! EX9-070 Meat（肉） — Red Option, play cost 2, [DM].
//! [Effect]
//!   While you have a [DM] trait Digimon or Tamer on the field, you can ignore this card's color
//!   requirements.
//!   [Main] ＜Draw 1＞. Then, place this card in the battle area.
//!   [Main] ＜Delay＞
//!   ・By placing 1 card from your hand face down as any of your [DM] trait Digimon's bottom
//!     digivolution card, it may digivolve into a [DM] trait Digimon card in the hand with the
//!     digivolution cost reduced by 2.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] ＜Draw 1＞. Then, place this card in the battle area.
//! Q&A: Q4831, Q4832.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_070::DELAY_GATE;
use crate::decision::prompt::catalog::ex9_070::PLACE_CARD;
use crate::decision::prompt::catalog::ex9_070::PLACE_HOST;

use crate::decision::prompt::catalog::ex9_070::DIGIVOLVE_TARGET;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::ex9_070::TRAIT_EXACT_1.matches(card)
}

/// effect[0] `[Main]` / effect[2] `[Security]`: ＜Draw 1＞, then place this Option in the battle area.
fn draw_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// A hand [DM] Digimon card whose printed line accepts `host` as the digivolve source.
fn dm_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex9_070::TRAIT_EXACT_1.matches(&d)
}

/// §15-8-4-4-1: the cost places a hand card face down under a [DM] host, so both halves must
/// exist to declare.
fn can_declare_delay(ctx: &Ctx) -> bool {
    !ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::ex9_070::TRAIT_EXACT_1),
    )
    .is_empty()
        && !ctx.game.own_hand().is_empty()
}

/// effect[1] `[Main] ＜Delay＞`: trash this Option, place 1 hand card face down under a chosen [DM]
/// Digimon, then that Digimon may digivolve into a [DM] hand card (cost -2).
static DELAY_PLACE_THEN_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| can_declare_delay(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Required,
            payment: CostPlan::One(CostPart::PlaceOwnHandFacedownUnder {
                host: CostPlacementHost::Field {
                    candidates: |ctx| {
                        ctx.all_digimons(
                            Filter::your_digimon()
                                .with_trait(&crate::card_query::catalog::ex9_070::TRAIT_EXACT_1),
                        )
                    },
                    prompt: &PLACE_HOST,
                    auto_single: false,
                },
                prompt: &PLACE_CARD,
            }),
            benefit: &EffectStage::Process(|ctx, input| {
                let p = ctx.controller;
                let Some(host) = input.paid().and_then(|p| p.placement_host(0)) else {
                    return Ok(Outcome::Nothing);
                };
                // "it may digivolve into a [DM] Digimon card in the hand with the cost reduced by 2."
                // Read on the hand the cost left: the placed card is gone from it and every remaining
                // index is the live one.
                let into_cands: Vec<usize> = ctx.effect_digivolve_candidates(
                    &host,
                    CardZone::Hand,
                    &crate::effect_evolution::catalog::ex9_070::RESPECT.mode(),
                    LineScope::PrintedRequirements,
                    None,
                    &dm_digimon,
                );
                if into_cands.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                let opts: Vec<CardId> = into_cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect();
                let Some(&hand_index) = ctx
                    .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_TARGET)?
                    .first()
                    .and_then(|&j| into_cands.get(j))
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                    controller: p,
                    target: host,
                    hand_index,
                    payment: Payment::PrintedCost { discount: 2 },
                    requirements: crate::effect_evolution::catalog::ex9_070::RESPECT.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            }),
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-070",
    name: "肉",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::DM],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] ＜Draw 1＞. Then, place this card in the battle area.",
                "【セキュリティ】≪1ドロー≫。その後、このカードをバトルエリアに置く。",
                "【安全區】《1抽》。之後，將這張卡片放置在戰鬥區。",
                "【安防】《抽1张卡》。此后，将此卡牌置于战斗区。",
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
                "[Main] ＜Draw 1＞. Then, place this card in the battle area.",
                "【メイン】≪1ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】《1抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】《抽1张卡》。此后，将此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞・By placing 1 card from your hand face down as any of your [DM] trait Digimon's bottom digivolution card, it may digivolve into a [DM] trait Digimon card in the hand with the digivolution cost reduced by 2.",
                "【メイン】≪ディレイ≫・自分の手札1枚を特徴に「DM」を持つ自分のデジモンの進化元の下に裏向きで置くことで、そのデジモンを手札の特徴に「DM」を持つデジモンカードに支払う進化コスト-2で進化できる。",
                "【主要】《延遲》・將我方1張手牌背面朝上放置在我方擁有「DM」特徵的數碼寶貝進化元下面，該數碼寶貝可以耗費進化消耗值-2進化成手牌中擁有「DM」特徵的數碼寶貝卡。",
                "【主要】《延迟》\n·可将我方1张手牌正面朝下置于我方拥有“DM”特征的数码宝贝进化源最下方，并可以将该数码宝贝以需支付的进化费用-2进化成手牌中拥有“DM”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| draw_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(can_declare_delay)),
                stages: &DELAY_PLACE_THEN_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_then_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [DM] Digimon host (Lv.3), and a hand [DM] Lv.4 target whose line accepts the Lv.3 red host.
    static DM3: CardDef = CardDef {
        number: "T-DM3",
        name: "Dm3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static DM4: CardDef = CardDef {
        number: "T-DM4",
        name: "Dm4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DM],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A non-[DM] Tamer (red) that satisfies ONLY the waiver — never the red colour requirement here
    // (both are red, so use a Tamer/Digimon of a different colour to prove waiver vs colour).
    static DM_TAMER_BLUE: CardDef = CardDef {
        number: "T-DMTB",
        name: "DmTamerBlue",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DM3, &DM4, &DM_TAMER_BLUE, &FILLER])
    }

    // [Security] (effect index 2): the checked Option resolves its security body.
    #[test]
    fn security_body_resolves() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[1].battle.push(inst(9, &["T-DM4"]));
        g.players[1].deck = vec!["T-DM4".into(); 3];
        g.players[0].security = vec![SecCard::down("EX9-070".into())];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "the [Security] body drew 1"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX9-070")),
            "Meat was placed in the battle area by its [Security] body"
        );
    }

    // [Main]: ＜Draw 1＞ + place this Option in the battle area; the ＜Delay＞ is §16-17-locked the
    // placing turn. The waiver is on because a [DM] Tamer (blue) is on the field (the red Option can
    // be used with only a blue [DM] Tamer present).
    #[test]
    fn main_draws_and_places_in_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-DMTB"])); // a blue [DM] Tamer → waiver on
        g.players[0].hand = vec!["EX9-070".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 3, "use cost 2 paid");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "＜Draw 1＞ (drew 1 to replace the used Option)"
        );
        let opt = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-070"))
            .expect("the Option in the battle area");
        assert_eq!(opt.entered_turn, 1, "§16-17: placing turn recorded");
        assert!(
            !legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: opt.iid }),
            "the ＜Delay＞ can't activate the turn this card entered play"
        );
    }

    // Without any [DM] Digimon/Tamer and no red field card, the waiver is off → the use is a no-op.
    #[test]
    fn no_waiver_without_dm_cannot_use() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // blue, non-[DM]
        g.players[0].hand = vec!["EX9-070".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "the use was a no-op");
        assert_eq!(c.memory, 5, "nothing paid");
    }

    // ＜Delay＞ (a turn after placement): trash the Option, place 1 hand card face down under the [DM]
    // host, then digivolve that host into the [DM] Lv.4 hand card with the cost reduced by 2
    // (5 - 2 = 3 paid).
    #[test]
    fn delay_places_facedown_then_digivolves_host_at_minus_two() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-070"]).with_effect_placement()); // placed a prior turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-DM3"])); // the [DM] host
        // hand: the place-facedown cost card (idx 0) + the [DM] Lv.4 digivolve target (idx 1).
        g.players[0].hand = vec!["T-FILL".into(), "T-DM4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 2])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // the host
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The place-facedown cost pick offers ["T-FILL","T-DM4"] (index 0 = T-FILL, the cost
                // card); the digivolve-target pick offers only ["T-DM4"] (index 0). Both are index 0.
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
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host survives");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-DM4"),
            "the host digivolved into the [DM] Lv.4 hand card"
        );
        assert_eq!(
            host.facedown_digivolution().len(),
            1,
            "the placed hand card sits face down under the host"
        );
        assert_eq!(
            c.memory,
            10 - (5 - 2),
            "digivolve cost 5 reduced by 2 → 3 paid"
        );
    }

    #[test]
    fn declining_the_digivolve_keeps_both_delay_costs_paid() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-070"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-DM3"]));
        g.players[0].hand = vec!["T-FILL".into(), "T-DM4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 2])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("T-DM3"));
        assert_eq!(host.facedown_digivolution().len(), 1);
    }

    // §15-7-4: declining the ＜Delay＞ gate trashes nothing and places nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-070"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-DM3"]));
        g.players[0].hand = vec!["T-FILL".into(), "T-DM4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision: {other:?}"), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert_eq!(c.players[0].hand.len(), 2, "no hand card was placed");
        assert_eq!(c.memory, 10, "nothing was paid");
    }

    // §15-8-4-4-1: the cost places a hand card under a [DM] host — with an empty hand there is
    // nothing to declare.
    #[test]
    fn delay_not_declarable_with_an_empty_hand() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-070"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-DM4"]));
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
        );
        g.players[0].hand = vec!["T-FILL".into()];
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
        );
    }
}
