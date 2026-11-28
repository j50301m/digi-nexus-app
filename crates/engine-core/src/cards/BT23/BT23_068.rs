//! BT23-068 GranDracmon（グランドラクモン） — Digimon / Purple / Lv.6 / DP 13000 / play 13 / Mega / Virus /
//!   [Dark Animal]·[CS].
//! Digivolve: Purple Lv.5: Cost 5.
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Undead]/[CS] trait: Cost 4.
//! [Effect]
//!   [Start of Your Main Phase] [On Deletion] 1 of your Digimon may digivolve into a level 6 or
//!     lower [Undead] or [Dark Animal] trait Digimon card in the trash without paying the cost.
//!   [When Digivolving] You may play 1 level 4 or lower purple Digimon card from your trash without
//!     paying the cost.
//!   [All Turns] [Once Per Turn] When any of your Digimon digivolve from the trash, delete all of
//!     your opponent's lowest level Digimon.
//! [Security] (none)
//! Q&A: Q5336 — the [All Turns] effect ALSO triggers when one of your Digimon digivolves INTO THIS
//!   card from the trash (the `WhenYouDigivolve` broadcast sweeps the whole board, the new top
//!   included).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_068::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt23_068::DIGIVOLVE_SOURCE;
use crate::decision::prompt::catalog::bt23_068::DIGIVOLVE_TARGET;
use crate::decision::prompt::catalog::bt23_068::PLAY_GATE;

/// A ≤Lv.6 [Undead]/[Dark Animal] Digimon card (the free trash-digivolve target).
fn undead_or_dark_animal_le6(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 6)
        && (crate::card_query::catalog::bt23_068::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt23_068::TRAIT_EXACT_2.matches(&d))
}

/// A ≤Lv.4 purple Digimon card (the [When Digivolving] trash-play target).
fn purple_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && d.printed_colors().contains(&Color::Purple)
}

/// The trash slots `source` may digivolve into — the engine's own enumeration on the axes the op
/// below declares, narrowed by the face's own "≤Lv.6 [Undead]/[Dark Animal]".
fn trash_slots_for(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt23_068::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &undead_or_dark_animal_le6,
    )
}

/// `[Start of Your Main Phase]`/`[On Deletion]`: 1 of your Digimon may digivolve into a ≤Lv.6
/// [Undead]/[Dark Animal] Digimon card in the trash without paying the cost (requirements enforced).
fn free_trash_digivolve(ctx: &ActivationCtx) -> RunResult {
    let sources = ctx.all_digimons(Filter::your_digimon());
    // "a level 6 or lower [Undead] or [Dark Animal] trait Digimon card in the trash" — the slots at
    // least one of those sources can actually digivolve into.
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
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt23_068::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[When Digivolving]`: you may play 1 ≤Lv.4 purple Digimon from the trash for free.
fn when_digivolving_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_le4, &PLAY_GATE)
}

/// `[All Turns][OPT]`: when any of your Digimon digivolve FROM THE TRASH, delete all of your
/// opponent's lowest-level Digimon.
fn on_trash_digivolve_delete_lowest(ctx: &Ctx) -> RunResult {
    // Only a from-trash digivolution qualifies (the broadcast reaches only the digivolving
    // player's board, so "your Digimon" already holds; Q5336: the new top itself included).
    if !matches!(
        ctx.event.clone(),
        Event::Digivolved {
            from_trash: true,
            ..
        }
    ) {
        return Ok(Outcome::Nothing);
    }
    // "lowest level" among LEVELLED opponent Digimon (ST16-12/BT17-073 precedent).
    let min_level = CardNumber::lowest(
        ctx.all_digimons(Filter::opponent_digimon())
            .into_iter()
            .map(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }),
    );
    let lvl = min_level;
    if !lvl.exists() {
        return Ok(Outcome::Nothing);
    };
    let ops: Vec<Op> = Simultaneous::Delete {
        targets: ctx.all_digimons(Filter::opponent_digimon().min_level(lvl).max_level(lvl)),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT23-068",
    name: "グランドラクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Undead]/[CS] trait: Cost 4 — two OR lines.
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["アンデッド型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_ANIMAL, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Deletion]",
                "【自分のメインフェイズ開始時】【消滅時】",
                "【我方主要階段開始時】【消滅時】",
                "【我方的主要阶段开始时】【消灭时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Deletion] 1 of your Digimon may digivolve into a level 6 or lower [Undead] or [Dark Animal] trait Digimon card in the trash without paying the cost.",
                "【自分のメインフェイズ開始時】【消滅時】自分のデジモン1体をトラッシュの特徴に「アンデッド型」/「魔獣型」を持つLv.6以下のデジモンカードにコストを支払わずに進化できる。",
                "【我方主要階段開始時】【消滅時】我方1隻數碼寶貝不需耗費消耗值即可進化成廢卡區中擁有「不死型」/「魔獸型」特徵Lv.6以下的數碼寶貝卡。",
                "【我方的主要阶段开始时】【消灭时】可以不支付费用将我方1只数码宝贝进化成废弃区中拥有“不死型”/“魔兽型”特征且等级不高于Lv.6的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 level 4 or lower purple Digimon card from your trash without paying the cost.",
                "【進化時】自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon digivolve from the trash, delete all of your opponent's lowest level Digimon.",
                "【お互いのターン】[ターンに1回]自分のデジモンがトラッシュから進化したとき、最もLv.の低い相手のデジモン全てを消滅させる。",
                "【雙方回合】［每回合1次］我方數碼寶貝從廢卡區中進化時，消滅對方全數Lv.最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当我方的数码宝贝从废弃区中进化时，消灭对方所有Lv.数值最低的数码宝贝。",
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
                run: |ctx| free_trash_digivolve(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_trash_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_play(ctx),
            },
        ),
        Effect::new(
            When::WhenYouDigivolve,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_trash_digivolve_delete_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Undead] non-purple source (satisfies ONLY the special [Undead] line of a target).
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    // A ≤Lv.6 [Undead] trash target whose line accepts a purple Lv.5 source for cost 5.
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
    /// A ≤Lv.6 [Undead] whose only line wants a BLUE Lv.5 — no purple source meets it.
    static UNDEAD6_BLUE_LINE: CardDef = CardDef {
        number: "T-UD6B",
        name: "Undeadkingbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    // A purple Lv.5 own Digimon — the free-digivolve source.
    static OWN5: CardDef = CardDef {
        number: "T-OWN5",
        name: "Ownfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A ≤Lv.4 purple trash-play target for the [When Digivolving] box.
    static PURPLE4: CardDef = CardDef {
        number: "T-P4",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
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
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// Runs to idle, recording the gate, the card lists and the source lists offered.
    #[allow(clippy::type_complexity)]
    fn run_to_idle(
        e: &mut Engine<'_>,
        mut r: StepResult,
    ) -> (bool, Vec<Vec<CardId>>, Vec<Vec<crate::Iid>>) {
        let mut gate = false;
        let mut cards: Vec<Vec<CardId>> = Vec::new();
        let mut sources: Vec<Vec<crate::Iid>> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(e) {
                gate = true;
            }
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
                            cards.push(options);
                            vec![0]
                        }
                    };
                    let card = card_indices[wanted[0]];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    cards.push(options);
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
        (gate, cards, sources)
    }

    // [Start of Your Main Phase]: the own Lv.5 digivolves into the trash ≤Lv.6 [Undead] for FREE;
    // that from-trash digivolve then fires GranDracmon's [All Turns] → the opponent's lowest-level
    // Digimon (all of them) are deleted (Q5336-family broadcast).
    #[test]
    fn start_of_main_free_digivolve_then_mass_delete_lowest() {
        let reg = Registry::new(vec![&CARD, &OWN5, &UNDEAD6, &OPP3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT23-068"]));
        g.players[0].battle.push(inst(2, &["T-OWN5"]));
        g.players[0].trash = vec!["T-UD6".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // Breeding → Main
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                        {
                            assert_eq!(options, vec![2], "only the Lv.5 source is offered");
                            vec![2]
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
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Only the Lv.5 the trash card's printed line accepts is offered as a source.
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![2], "only the Lv.5 source is offered");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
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
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-UD6"),
            "the own Lv.5 digivolved into the trash [Undead]"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5,
            "the digivolution cost was waived"
        );
        // The from-trash digivolve fired the [All Turns] box: the lowest-level foe is deleted.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's lowest-level Digimon was deleted"
        );
    }

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements" — a blue
    // Lv.5 line refuses every purple source on this board, so the gate is never asked.
    #[test]
    fn a_source_the_printed_line_rejects_is_never_asked_about() {
        let reg = Registry::new(vec![&CARD, &OWN5, &UNDEAD6_BLUE_LINE, &OPP3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT23-068"]));
        g.players[0].battle.push(inst(2, &["T-OWN5"]));
        g.players[0].trash = vec!["T-UD6B".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        let (gate, _, _) = run_to_idle(&mut e, r);
        assert!(!gate, "no line accepts any source → no gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["BT23-068".to_string()]),
            "GranDracmon's stack is untouched"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-OWN5".to_string()]),
            "the other source's stack is untouched"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-UD6B"),
            "the card stayed in the trash"
        );
        assert_eq!(crate::memory_from(c, 0), 5);
    }

    // Beside a trash [Undead] the Lv.5 can reach, the blue-line one is not offered and only the
    // Lv.5 appears as a source.
    #[test]
    fn the_line_that_refuses_every_source_is_not_offered() {
        let reg = Registry::new(vec![
            &CARD,
            &OWN5,
            &UNDEAD6,
            &UNDEAD6_BLUE_LINE,
            &OPP3,
            &PLAIN,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT23-068"]));
        g.players[0].battle.push(inst(2, &["T-OWN5"]));
        g.players[0].trash = vec!["T-UD6B".into(), "T-UD6".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        let (gate, cards, sources) = run_to_idle(&mut e, r);
        assert!(gate, "a usable target exists → the gate is asked");
        assert_eq!(
            cards,
            vec![vec!["T-UD6".to_string()]],
            "the blue-line [Undead] is not a candidate"
        );
        assert_eq!(sources, vec![vec![2]], "only the Lv.5 source is offered");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(host.stack_top().map(String::as_str), Some("T-UD6"));
    }

    // [On Deletion]: the identical free trash-digivolve body, driven by GranDracmon itself dying to
    // an opponent's effect.
    #[test]
    fn on_deletion_free_digivolves_from_trash() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN5, &UNDEAD6, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // the deleter's controller (p1) acts
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT23-068"]));
        g.players[0].battle.push(inst(2, &["T-OWN5"]));
        g.players[0].trash = vec!["T-UD6".into()];
        g.players[1].battle.push(inst(10, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                        {
                            // First: the DELETER picks its target (GranDracmon, iid 1). Then, once the
                            // OnDeletion box fires, it offers the digivolve source (iid 2).
                            if options.contains(&1) {
                                vec![1]
                            } else {
                                options.into_iter().take(1).collect()
                            }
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
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::ChooseDigimon { options, .. } => {
                    // First: the DELETER picks its target (GranDracmon, iid 1). Then, once the
                    // OnDeletion box fires, it offers the digivolve source (iid 2).
                    if options.contains(&1) {
                        e.answer_choice(Answer::Iids(vec![1]))
                    } else {
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    }
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
            "GranDracmon was deleted"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-UD6"),
            "the [On Deletion] box free-digivolved the source into the trash [Undead]"
        );
    }

    // [When Digivolving] (a HAND digivolve): the trash purple ≤Lv.4 is played for free; a hand
    // digivolve is NOT from the trash, so the [All Turns] mass delete does NOT fire.
    #[test]
    fn when_digivolving_plays_purple_and_hand_digivolve_never_mass_deletes() {
        let reg = Registry::new(vec![&CARD, &SRC5, &PURPLE4, &OPP3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT23-068".into()];
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].trash = vec!["T-P4".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        let mut e = Engine::new(g, &reg);
        // The black [Undead] source satisfies only the special [Undead] line (cost 4).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
            .expect("on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT23-068"),
            "digivolved"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "paid the special line cost 4 (8 → 4)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P4")),
            "the purple ≤Lv.4 was played from the trash for free"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "a hand digivolve is not from the trash — no mass delete"
        );
    }

    // "lowest level" scoping: with Lv.3 and Lv.5 foes, only the Lv.3 dies on a from-trash digivolve.
    #[test]
    fn mass_delete_hits_only_the_lowest_level() {
        // A raiser that digivolves iid 2 into trash index 0 (a from-trash digivolve by effect).
        static RAISER: CardDef = CardDef {
            number: "T-RAISE",
            name: "Raisermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::EffectDigivolveFromTrash {
                                target: ctx.game.test_reference(2),
                                trash_index: 0,
                                payment: Payment::WithoutPaying,
                                controller: 0,
                                requirements: RequirementMode::test_ignore_all(),
                                lines: LineScope::PrintedRequirements,
                                line_cost_cap: None,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN5, &UNDEAD6, &OPP3, &OPP5, &PLAIN, &RAISER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT23-068"]));
        g.players[0].battle.push(inst(2, &["T-OWN5"]));
        g.players[0].battle.push(inst(3, &["T-RAISE"]));
        g.players[0].trash = vec!["T-UD6".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        g.players[1].battle.push(inst(11, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 (lowest) deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 survives"
        );
    }
}
