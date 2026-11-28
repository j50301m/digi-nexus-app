//! BT14-090 Dragon of Courage（勇気の戦竜） — Option / Red / play 4
//! [Effect]
//!   While you have a Tamer with [Tai Kamiya] in its name, you may ignore this card's color
//!     requirements.
//!   [Main] By placing 1 [Greymon] and 1 [MetalGreymon] from your trash as 1 of your [Agumon]'s
//!     bottom digivolution cards, that Digimon may digivolve into [WarGreymon] in your hand without
//!     paying the cost, ignoring its digivolution requirements.
//! [Inherited] (none)
//! [Security] You may play 1 [Agumon] from your hand or trash without paying the cost. Then, add
//!     this card to the hand.
//! Q&A: Q2466 placing [Greymon]+[MetalGreymon] under [Agumon] is the §15-7 COST (mandatory once you
//!   commit, and unpayable unless you have both in trash + an [Agumon] in play); the digivolve into
//!   [WarGreymon] is OPTIONAL ("may") — you may place and choose NOT to digivolve.

use crate::card_query::catalog::bt14_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_090::SEC_PLAY_GATE;

use crate::decision::prompt::catalog::bt14_090::AGUMON_PICK;
use crate::decision::prompt::catalog::bt14_090::MAIN_GATE;
/// color_waiver: a battle-area Tamer with [Tai Kamiya] in its name.
fn tai_kamiya_in_play(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.is_tamer() && d.matches_name(&query::PRINTED_1)
    })
}

/// A Digimon named [Agumon] (alias-aware).
fn agumon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_2.matches(&d)
}

static MAIN_PLACE_THEN_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
        first: CostTrashCard {
            accept: |d| query::NAME_EXACT_GREYMON.matches(&d),
            prompt: &CARD_PLACEMENT_PICK,
            auto_single: false,
        },
        second: CostTrashCard {
            accept: |d| query::NAME_EXACT_METALGREYMON.matches(&d),
            prompt: &CARD_PLACEMENT_PICK,
            auto_single: false,
        },
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon().matches_name(&query::PRINTED_2))
            },
            prompt: &AGUMON_PICK,
            auto_single: true,
        },
        host_first: false,
        include_self: false,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        {
            // "that Digimon MAY digivolve into [WarGreymon] in your hand without paying the cost,
            // ignoring its digivolution requirements." §16-26-style: cost waived (cost 0),
            // requirements ignored — the fixed-cost ignore-reqs stack op. Only offered (labeled
            // gate) when a [WarGreymon] is in hand.
            let cands = ctx.effect_digivolve_candidates(
                &host,
                CardZone::Hand,
                &crate::effect_evolution::catalog::bt14_090::IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| query::NAME_EXACT_WARGREYMON.matches(&d),
            );
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(&pos) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &OPTIONAL_DIGIVOLVE_CARD_PICK)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let hand_index = cands[pos];
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: host,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt14_090::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }
    }),
});

fn security_play_agumon_add_self(ctx: &ActivationCtx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "You may play 1 [Agumon] from your hand or trash without paying the cost." (gated optional)
    if let Outcome::Sequence(play) =
        play_one_card_from_zones_gated(ctx, &[Zone::Hand, Zone::Trash], agumon, &SEC_PLAY_GATE)?
    {
        ops.extend(play);
    }
    // "Then, add this card to the hand." (the revealed security card itself → hand)
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-090",
    name: "勇気の戦竜",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    color_waiver: Some(tai_kamiya_in_play),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Agumon] from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札かトラッシュから、「アグモン」1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方的手牌或廢卡區中，1張「亞古獸」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张“亚古兽”。此后，此卡牌加入手牌。",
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
                "[Main] By placing 1 [Greymon] and 1 [MetalGreymon] from your trash as 1 of your [Agumon]'s bottom digivolution cards, that Digimon may digivolve into [WarGreymon] in your hand without paying the cost, ignoring its digivolution requirements.",
                "【メイン】自分のトラッシュから、「グレイモン」と「メタルグレイモン」1枚ずつを自分の「アグモン」1体の進化元の下に置くことで、そのデジモンを自分の手札の「ウォーグレイモン」に進化条件を無視してコストを支払わずに進化できる。",
                "【主要】從我方廢卡區中，將「暴龍獸」和「機械暴龍獸」各1張放置在我方1隻「亞古獸」的進化元下面，該數碼寶貝可無視進化條件，不需耗費消耗值即可進化成我方手牌中的「戰鬥暴龍獸」。",
                "【主要】可从我方废弃区中将1张“暴龙兽”和1张“机械暴龙兽”置于我方1只“亚古兽”的进化源最下方，并可以将该数码宝贝无视进化条件且不支付费用进化成我方手牌中的“战斗暴龙兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_PLACE_THEN_DIGIVOLVE_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_agumon_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static METALGREYMON: CardDef = CardDef {
        number: "T-MGREY",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static WARGREYMON: CardDef = CardDef {
        number: "T-WAR",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        // a printed line that DOESN'T accept Agumon (Lv.5) — proving "ignoring reqs".
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: place Greymon+MetalGreymon under Agumon, then digivolve into WarGreymon (ignore reqs).
    #[test]
    fn main_places_then_digivolves_into_wargreymon() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &GREYMON, &METALGREYMON, &WARGREYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AGU"])); // an [Agumon] (red §4-22 colour too)
        g.players[0].hand = vec!["BT14-090".into(), "T-WAR".into()];
        g.players[0].trash = vec!["T-GREY".into(), "T-MGREY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let answer = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => Answer::Indices(
                    constraints
                        .complete_selection(&[0], min.max(1))
                        .expect("pay with the first available material"),
                ),
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    crate::card_test_choices::first_complete_selection(&kind)
                }
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                ref other => panic!("unexpected decision: {other:?}"),
            };
            r = crate::cards::common::resume_with_placement_order(&mut e, answer); // opt into place + digivolve gates
        }
        let c = e.committed();
        let agu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the [Agumon] stack");
        // The Agumon digivolved into WarGreymon: top is WarGreymon, with the placed cards under.
        assert_eq!(
            agu.stack_top().map(String::as_str),
            Some("T-WAR"),
            "digivolved into WarGreymon"
        );
        assert!(
            agu.stack().contains(&"T-GREY".to_string()),
            "Greymon placed under"
        );
        assert!(
            agu.stack().contains(&"T-MGREY".to_string()),
            "MetalGreymon placed under"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-WAR".to_string()),
            "WarGreymon left the hand"
        );
    }

    #[test]
    fn placement_cost_remains_payable_when_real_kokuwamon_blocks_benefit() {
        let reg = Registry::new(vec![
            &CARD,
            &AGUMON,
            &GREYMON,
            &METALGREYMON,
            &WARGREYMON,
            &crate::cards::card_bt8_059::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AGU"])); // an [Agumon] (red §4-22 colour too)
        g.players[1].battle.push(inst(2, &["BT8-059"]));
        g.players[0].hand = vec!["BT14-090".into(), "T-WAR".into()];
        g.players[0].trash = vec!["T-GREY".into(), "T-MGREY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let answer = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => Answer::Indices(
                    constraints
                        .complete_selection(&[0], min.max(1))
                        .expect("pay with the first available material"),
                ),
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    crate::card_test_choices::first_complete_selection(&kind)
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        !options.iter().any(|card| card == "T-WAR"),
                        "blocked evolution must not be offered after paying"
                    );
                    Answer::Indices(vec![0])
                }
                ref other => panic!("unexpected decision: {other:?}"),
            };
            r = crate::cards::common::resume_with_placement_order(&mut e, answer); // opt into place + digivolve gates
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 6);
        let agu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the [Agumon] stack");
        // The Agumon digivolved into WarGreymon: top is WarGreymon, with the placed cards under.
        assert_eq!(
            agu.stack_top().map(String::as_str),
            Some("T-AGU"),
            "blocked benefit leaves Agumon"
        );
        assert!(
            agu.stack().contains(&"T-GREY".to_string()),
            "Greymon placed under"
        );
        assert!(
            agu.stack().contains(&"T-MGREY".to_string()),
            "MetalGreymon placed under"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-WAR".to_string()),
            "WarGreymon stays in hand"
        );
    }

    // [Main]: place but DECLINE the digivolve (Q2466 — the digivolve is optional).
    #[test]
    fn main_places_but_declines_digivolve() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &GREYMON, &METALGREYMON, &WARGREYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AGU"]));
        g.players[0].hand = vec!["BT14-090".into(), "T-WAR".into()];
        g.players[0].trash = vec!["T-GREY".into(), "T-MGREY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        let mut gate = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // first yes/no = place (yes), second yes/no = digivolve (no).
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { min, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(if min == 0 { vec![] } else { vec![0] }),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate += 1;
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Bool(gate == 1),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        let agu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the [Agumon] stack");
        assert_eq!(
            agu.stack_top().map(String::as_str),
            Some("T-AGU"),
            "stayed Agumon (declined)"
        );
        assert!(
            agu.stack().contains(&"T-GREY".to_string()),
            "Greymon still placed under (the cost)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-WAR".to_string()),
            "WarGreymon stayed in hand"
        );
    }

    // [Security]: play an [Agumon] for free, then add Dragon of Courage to hand.
    #[test]
    fn security_plays_agumon_and_adds_self() {
        let reg = Registry::new(vec![&CARD, &AGUMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-AGU"])); // p1 attacker
        g.players[0].hand = vec!["T-AGU".into()];
        g.players[0].security = vec!["BT14-090".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AGU")),
            "an [Agumon] played for free from hand"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT14-090".to_string()),
            "Dragon of Courage added to hand"
        );
    }
    #[test]
    fn two_named_materials_require_distinct_cards_even_when_one_has_both_names() {
        static BOTH: CardDef = CardDef {
            number: "T-BOTH-GREY",
            name: "グレイモン",
            also_named: &["メタルグレイモン"],
            card_type: CardType::Digimon,
            level: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &AGUMON, &GREYMON, &BOTH]);
        for has_spare in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 10;
            game.next_iid = 10;
            game.players[0].battle.push(inst(1, &["T-AGU"]));
            game.players[0].hand = vec!["BT14-090".into()];
            game.players[0].trash = vec!["T-BOTH-GREY".into()];
            if has_spare {
                game.players[0].trash.push("T-GREY".into());
            }
            let mut engine = Engine::new(game, &reg);
            let result = common::act_with_placement_order(
                &mut engine,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
            );
            if !has_spare {
                assert_eq!(
                    result,
                    StepResult::Idle,
                    "one physical card cannot pay both slots"
                );
                assert_eq!(engine.committed().players[0].battle[0].stack().len(), 1);
                assert!(
                    engine.committed().players[0]
                        .trash
                        .iter()
                        .any(|card| card == "T-BOTH-GREY")
                );
                continue;
            }
            assert_eq!(result, StepResult::AwaitDecision);
            let decision = engine.decision().expect("complete payment choice");
            let DecisionKind::ChooseMaterials {
                options,
                constraints,
                min,
                ..
            } = decision.kind.selection_kind()
            else {
                panic!("expected complete material selection");
            };
            assert!(options.contains(&"T-GREY".to_owned()));
            assert!(options.contains(&"T-BOTH-GREY".to_owned()));
            assert_eq!(*min, 3, "two distinct material cards and their destination");
            let selected = constraints
                .complete_selection(&[], *min)
                .expect("both roles have distinct physical cards");
            assert_eq!(selected.len(), 3);
            common::resume_with_placement_order(&mut engine, Answer::Indices(selected));
            assert!(engine.decision().is_none());
            let host = &engine.committed().players[0].battle[0];
            assert_eq!(host.stack().len(), 3);
            assert!(host.stack().contains(&"T-GREY".into()));
            assert!(host.stack().contains(&"T-BOTH-GREY".into()));
        }
    }
}
