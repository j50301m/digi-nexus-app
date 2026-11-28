//! BT23-062 Dracmon（ドラクモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Undead]·[CS].
//! Digivolve: Purple Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[CS] trait: Cost 0.
//! [Effect]
//!   [Start of Your Main Phase] By trashing 1 card with the [Undead], [Dark Animal] or [CS] trait
//!     from your hand, gain 1 memory.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] 1 of your Digimon may digivolve into a Digimon card with the
//!     [Undead] or [Dark Animal] trait in the trash.
//! [Security] (none)
//! Q&A: (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_062::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt23_062::DIGIVOLVE_SOURCE;
use crate::decision::prompt::catalog::bt23_062::DIGIVOLVE_TARGET;
use crate::decision::prompt::catalog::bt23_062::TRASH_GATE;
use crate::decision::prompt::catalog::bt23_062::TRASH_PICK;

/// "1 card with the [Undead], [Dark Animal] or [CS] trait" (the start-of-Main trash cost).
fn cost_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt23_062::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt23_062::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt23_062::TRAIT_EXACT_3.matches(&d)
}

/// An [Undead] or [Dark Animal] trait Digimon card (the inherited trash-digivolve target).
fn undead_or_dark_animal_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt23_062::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt23_062::TRAIT_EXACT_2.matches(&d))
}

/// `[Start of Your Main Phase]`: by trashing 1 [Undead]/[Dark Animal]/[CS] hand card, gain 1 memory.
const START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| cost_trait(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: p,
            delta: 1,
        }]))
    }),
});

/// The trash slots `source` may digivolve into — the engine's own enumeration on the axes the op
/// below declares, narrowed by the face's own [Undead]/[Dark Animal].
fn trash_slots_for(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt23_062::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &undead_or_dark_animal_digimon,
    )
}

/// Inherited `[When Attacking][OPT]`: 1 of your Digimon may digivolve into an [Undead]/[Dark Animal]
/// Digimon card in the trash, paying the target's digivolution line cost.
fn inherited_when_attacking(ctx: &ActivationCtx) -> RunResult {
    let sources = ctx.all_digimons(Filter::your_digimon());
    // "a Digimon card with the [Undead] or [Dark Animal] trait in the trash" — the slots at least
    // one of those sources can actually digivolve into.
    let mut trash_cands: Vec<usize> = sources
        .iter()
        .flat_map(|s| trash_slots_for(ctx, s.clone()))
        .collect();
    trash_cands.sort_unstable();
    trash_cands.dedup();
    if trash_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                trash_slots_for(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((trash_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Trash,
            &pairs,
            &DIGIVOLVE_TARGET,
            &DIGIVOLVE_SOURCE,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: source,
            trash_index,
            payment: Payment::FULL,
            requirements: crate::effect_evolution::catalog::bt23_062::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-062",
    name: "ドラクモン",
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
        // [Special Digivolution Condition] Lv.2 w/[CS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 card with the [Undead], [Dark Animal] or [CS] trait from your hand, gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「アンデッド型」/「魔獣型」/「CS」を持つカード1枚を破棄することで、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張擁有「不死型」/「魔獸型」/「CS」特徵的卡片，記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“不死型”/“魔兽型”/“CS”特征的卡牌，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your Digimon may digivolve into a Digimon card with the [Undead] or [Dark Animal] trait in the trash.",
                "【アタック時】[ターンに1回]自分のデジモン1体をトラッシュの特徴に「アンデッド型」/「魔獣型」を持つデジモンカードに進化できる。",
                "【攻擊時】［每回合1次］我方1隻數碼寶貝可以進化成廢卡區中擁有「不死型」/「魔獸型」特徵的數碼寶貝卡。",
                "【攻击时】[每回合1次]可以将我方1只数码宝贝进化成废弃区中拥有“不死型”/“魔兽型”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Undead] hand card for the start-of-Main trash cost.
    static UNDEAD3: CardDef = CardDef {
        number: "T-UD3",
        name: "Undeadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // The carrier Dracmon is buried under (Lv.4 purple, DP 5000).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.5 [Undead] trash target whose line accepts a purple Lv.4 source for cost 3.
    static UNDEAD5: CardDef = CardDef {
        number: "T-UD5",
        name: "Undeadlordmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    // A Lv.6 [Undead] trash target NO field source satisfies (needs a Lv.5 source).
    static UNDEAD6: CardDef = CardDef {
        number: "T-UD6",
        name: "Undeadkingmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Start of Your Main Phase]: trash the [Undead] hand card → gain 1 memory.
    #[test]
    fn start_of_main_trashes_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &UNDEAD3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-062"], false));
        g.players[0].hand = vec!["T-UD3".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // Breeding → Main fires the start-of-Main box
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the trait-matching card is offered.
                    assert_eq!(options, vec!["T-UD3".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-UD3".to_string()),
            "the cost card was trashed"
        );
        assert_eq!(crate::memory_from(c, 0), 6, "gained 1 memory");
    }

    // Inherited [When Attacking][OPT]: the carrier attacks → 1 of your Digimon digivolves into the
    // [Undead] trash card, paying its line cost (3).
    #[test]
    fn inherited_digivolves_own_digimon_into_trash_undead() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &UNDEAD5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-062", "T-CAR"], false));
        g.players[0].trash = vec!["T-UD5".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // a suspended attack target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        options.into_iter().take(1).collect()
                    };
                    let host = locations
                        .iter()
                        .position(|location| {
                            location
                                .as_ref()
                                .is_some_and(|location| Some(&location.iid) == wanted.first())
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-UD5"),
            "digivolved into the [Undead] trash card mid-attack"
        );
        assert!(
            c.players[0].trash.iter().all(|c| c != "T-UD5"),
            "the card left the trash"
        );
        // Paid the line cost 3 (5 → 2); revert the line-cost lookup → 0 paid → fail.
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "paid the digivolution line cost"
        );
    }

    // A trash [Undead] no field source satisfies its line → the inherited box never even gates.
    #[test]
    fn inherited_skips_when_no_line_accepts_a_source() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &UNDEAD6, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-062", "T-CAR"], false));
        g.players[0].trash = vec!["T-UD6".into()]; // needs a Lv.5 source — none on the field
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut yes_gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                yes_gates += 1;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yes_gates += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            yes_gates, 0,
            "no digivolve gate offered without a satisfiable line"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-CAR"),
            "the top is unchanged"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-UD6"),
            "the card stayed in the trash"
        );
        assert_eq!(crate::memory_from(c, 0), 5, "no cost paid");
    }

    // Beside a trash [Undead] whose line the Lv.4 carrier does meet, the unreachable Lv.6 one is
    // not offered.
    #[test]
    fn the_line_that_refuses_every_source_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &UNDEAD5, &UNDEAD6, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-062", "T-CAR"], false));
        g.players[0].trash = vec!["T-UD6".into(), "T-UD5".into()];
        g.players[0].deck = vec!["T-OPP".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut offered: Vec<Vec<CardId>> = Vec::new();
        let mut sources: Vec<Vec<crate::Iid>> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    options,
                    locations,
                    combos,
                    ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        {
                            let first = options.first().copied();
                            sources.push(options);
                            first.into_iter().collect()
                        }
                    };
                    let host = locations
                        .iter()
                        .position(|location| {
                            location
                                .as_ref()
                                .is_some_and(|location| Some(&location.iid) == wanted.first())
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let wanted: Vec<usize> = {
                        let options: Vec<CardId> = card_indices
                            .iter()
                            .map(|&index| options[index].clone())
                            .collect();
                        {
                            offered.push(options);
                            vec![0]
                        }
                    };
                    let card = card_indices[wanted[0]];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered.push(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    let first = options.first().copied();
                    sources.push(options);
                    e.answer_choice(Answer::Iids(first.into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            offered,
            vec![vec!["T-UD5".to_string()]],
            "the Lv.6 card no source can reach is not a candidate"
        );
        assert_eq!(sources, vec![vec![1]], "only the Lv.4 carrier is a source");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker on field");
        assert_eq!(host.stack_top().map(String::as_str), Some("T-UD5"));
    }
}
