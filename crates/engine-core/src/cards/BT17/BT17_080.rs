//! BT17-080 Takato Matsuki.
//! tamer; red; play cost 3; level none; DP none.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Main Phase] If you have a Digimon with [Guilmon], [Growlmon] or [Gallantmon] in its name, gain 1 memory.[End of Your Turn] By placing this Tamer and 1 [Growlmon] and 1 [WarGrowlmon] from your trash as 1 of your [Guilmon]'s bottom digivolution cards, that Digimon may digivolve into [Gallantmon] in the hand, ignoring its digivolution requirements and without paying the cost.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::card_query::catalog::bt17_080 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_080::GALLANTMON_PICK;
use crate::decision::prompt::catalog::bt17_080::GUILMON_PICK;
use crate::decision::prompt::catalog::bt17_080::MAIN_GATE;

/// "a Digimon with [Guilmon], [Growlmon] or [Gallantmon] in its name" (note [Growlmon] is a substring
/// of [WarGrowlmon], but the effect keys on a NAME-CONTAINS match, so any of those substrings counts).
fn guilmon_line_named(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            ctx.matches_name(&iid, &query::PRINTED_1)
                || ctx.matches_name(&iid, &query::PRINTED_2)
                || ctx.matches_name(&iid, &query::PRINTED_3)
        })
}

/// Your battle [Guilmon] (exact-name bracket — the placement host).
fn your_guilmon(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::PRINTED_4))
        .collect()
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller || !guilmon_line_named(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

static END_OF_TURN_COMBO_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
            first: CostTrashCard {
                accept: |d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_EXACT_WARGROWLMON.matches(&d)
                },
                prompt: &CARD_PLACEMENT_PICK,
                auto_single: false,
            },
            second: CostTrashCard {
                accept: |d| {
                    d.printed_card_type() == CardType::Digimon && query::PRINTED_5.matches(&d)
                },
                prompt: &CARD_PLACEMENT_PICK,
                auto_single: false,
            },
            host: CostPlacementHost::Field {
                candidates: your_guilmon,
                prompt: &GUILMON_PICK,
                auto_single: true,
            },
            host_first: false,
            include_self: true,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            {
                // Q2853: the digivolve into [Gallantmon] is "may" — labeled gate, then (only if a
                // [Gallantmon] is in hand) digivolve the host into it, ignoring reqs and without paying
                // the cost (`cost: 0`).
                let gallantmon = ctx.effect_digivolve_candidates(
                    &host,
                    CardZone::Hand,
                    &crate::effect_evolution::catalog::bt17_080::IGNORE_ALL.mode(),
                    LineScope::PrintedRequirements,
                    None,
                    &|d| query::PRINTED_6.matches(&d),
                );
                if gallantmon.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                let opts: Vec<CardId> = gallantmon
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect();
                let Some(hand_index) = ctx
                    .pick_from_cards_prompt(opts, 0, 1, &GALLANTMON_PICK)?
                    .first()
                    .and_then(|&pos| gallantmon.get(pos))
                    .copied()
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: host,
                    hand_index,
                    payment: Payment::WithoutPaying,
                    requirements: crate::effect_evolution::catalog::bt17_080::IGNORE_ALL.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            }
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT17-080",
    name: "松田啓人",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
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
                "[Start of Your Main Phase] If you have a Digimon with [Guilmon], [Growlmon] or [Gallantmon] in its name, gain 1 memory.",
                "【自分のメインフェイズ開始時】名称に「ギルモン」/「グラウモン」/「デュークモン」を含む自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方名稱包含「基爾獸」/「古拉獸」/「紅蓮騎士獸」的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在名称中包含“基尔兽”/“古拉兽”/“公爵兽”的数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By placing this Tamer and 1 [Growlmon] and 1 [WarGrowlmon] from your trash as 1 of your [Guilmon]'s bottom digivolution cards, that Digimon may digivolve into [Gallantmon] in the hand, ignoring its digivolution requirements and without paying the cost.",
                "【自分のターン終了時】このテイマーと自分のトラッシュの「グラウモン」と「メガログラウモン」1枚ずつを自分の「ギルモン」1体の進化元の下に置くことで、そのデジモンを手札の「デュークモン」に進化条件を無視してコストを支払わずに進化できる。",
                "【我方回合結束時】將此馴獸師和我方廢卡區的「古拉獸」和「大古拉獸」各1張放置在我方1隻「基爾獸」的進化元下面，該數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中的「紅蓮騎士獸」。",
                "【我方的回合结束时】可将此驯兽师，和我方废弃区中的1张“古拉兽”和1张“大古拉兽”置于我方1只“基尔兽”的进化源最下方，并可以将该数码宝贝无视进化条件不支付费用进化成手牌中的“公爵兽”。",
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
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_COMBO_STAGES,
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

    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GROWLMON: CardDef = CardDef {
        number: "T-GROW",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WARGROWLMON: CardDef = CardDef {
        number: "T-WAR",
        name: "メガログラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static GALLANTMON: CardDef = CardDef {
        number: "T-GALL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        // a printed line that does NOT accept Guilmon (Lv.3) — proves "ignoring reqs".
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: control a [Guilmon] → +1 memory.
    #[test]
    fn start_of_main_gains_memory() {
        let reg = Registry::new(vec![&CARD, &GUILMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-080"]));
        g.players[0].battle.push(inst(2, &["T-GUIL"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory - before,
            1,
            "+1 memory (have a [Guilmon])"
        );
    }

    // [End of Your Turn]: place this Tamer + Growlmon + WarGrowlmon under Guilmon, then digivolve into
    // Gallantmon (ignore reqs, free).
    #[test]
    fn end_of_turn_places_and_digivolves_into_gallantmon() {
        let reg = Registry::new(vec![
            &CARD,
            &GUILMON,
            &GROWLMON,
            &WARGROWLMON,
            &GALLANTMON,
            &FILL,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0; // free digivolve pays nothing
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-080"])); // Takato (self)
        g.players[0].battle.push(inst(2, &["T-GUIL"])); // the host [Guilmon]
        g.players[0].hand = vec!["T-GALL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        g.players[0].trash = vec!["T-GROW".into(), "T-WAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::Pass); // end the turn → [End of Your Turn]
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // opt into the place + digivolve gates; the [Gallantmon] pick is a forced ChooseCards.
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseMaterials {
                    constraints,
                    locations,
                    min,
                    ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("selected Tamer or Digimon host");
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[host], min)
                            .expect("named pair and selected host"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [Guilmon] stack");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-GALL"),
            "digivolved into Gallantmon"
        );
        assert!(
            host.stack().contains(&"BT17-080".to_string()),
            "Takato placed under as a digivolution card"
        );
        assert!(
            host.stack().contains(&"T-GROW".to_string()),
            "Growlmon placed under"
        );
        assert!(
            host.stack().contains(&"T-WAR".to_string()),
            "WarGrowlmon placed under"
        );
    }

    // Q2853: place but DECLINE the digivolve — the cards stay placed, nothing digivolves.
    #[test]
    fn end_of_turn_places_but_declines_digivolve() {
        let reg = Registry::new(vec![
            &CARD,
            &GUILMON,
            &GROWLMON,
            &WARGROWLMON,
            &GALLANTMON,
            &FILL,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-080"]));
        g.players[0].battle.push(inst(2, &["T-GUIL"]));
        g.players[0].hand = vec!["T-GALL".into()];
        g.players[0].trash = vec!["T-GROW".into(), "T-WAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::Pass);
        let mut guard = 0;
        let mut gate = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 1, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate += 1;
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Bool(gate == 1),
                    ) // place yes, digivolve no
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseMaterials {
                    constraints,
                    locations,
                    min,
                    ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("selected Tamer or Digimon host");
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[host], min)
                            .expect("named pair and selected host"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [Guilmon] stack");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-GUIL"),
            "stayed Guilmon (declined)"
        );
        assert!(
            host.stack().contains(&"BT17-080".to_string()),
            "Takato still placed under (the cost)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GALL".to_string()),
            "Gallantmon stayed in hand"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn placement_cost_offers_every_same_name_copy_and_restores_the_chosen_ones() {
        static WAR2: CardDef = CardDef {
            number: "T-WAR2",
            name: "メガログラウモン",
            card_type: CardType::Digimon,
            ..CardDef::EMPTY
        };
        static GROW2: CardDef = CardDef {
            number: "T-GROW2",
            name: "グラウモン",
            card_type: CardType::Digimon,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &GUILMON,
            &GROWLMON,
            &WARGROWLMON,
            &GALLANTMON,
            &WAR2,
            &GROW2,
            &FILL,
        ]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &[CARD.number]), inst(2, &[GUILMON.number])];
        g.players[0].trash = vec![
            WARGROWLMON.number.into(),
            WAR2.number.into(),
            GROWLMON.number.into(),
            GROW2.number.into(),
        ];
        g.players[0].hand = vec![GALLANTMON.number.into()];
        g.players[1].deck = vec![FILL.number.into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(&mut e, Action::Pass),
            StepResult::AwaitDecision
        );
        match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseMaterials {
                options, locations, ..
            } => {
                assert_eq!(
                    options,
                    &[
                        WARGROWLMON.number,
                        WAR2.number,
                        GROWLMON.number,
                        GROW2.number,
                        CARD.number,
                        GUILMON.number
                    ]
                );
                assert_eq!(locations[5].as_ref().unwrap().iid, 2);
            }
            other => panic!("expected paired cards and destination, got {other:?}"),
        }
        e = Engine::restore(
            serde_json::from_str(&serde_json::to_string(&e.snapshot()).unwrap()).unwrap(),
            &reg,
        );
        assert_eq!(
            crate::cards::common::resume_with_placement_order(
                &mut e,
                Answer::Indices(vec![1, 3, 4, 5])
            ),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseCards { min: 0, .. }
        ));
        assert_eq!(
            crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![])),
            StepResult::Idle
        );
        let state = e.committed();
        assert_eq!(
            state.players[0].trash,
            vec![WARGROWLMON.number, GROWLMON.number]
        );
        let host = state.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(host.stack().iter().any(|c| c == WAR2.number));
        assert!(host.stack().iter().any(|c| c == GROW2.number));
        assert!(host.stack().iter().any(|c| c == CARD.number));
        assert_eq!(state.players[0].hand, vec![GALLANTMON.number]);
    }

    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT17-080".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-080")),
            "Takato was played from security for free"
        );
    }
}
