//! BT23-063 Sangloupmon（サングルゥモン） — Digimon / Purple / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Dark Animal]·[CS].
//! Digivolve: Purple Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[CS] trait: Cost 2.
//! [Effect]
//!   [When Attacking] This Digimon may digivolve into a Digimon card with the [Undead] or [CS]
//!     trait in the trash.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] 1 of your Digimon may digivolve into a Digimon card with the
//!     [Undead] or [Dark Animal] trait in the trash.
//! [Security] (none)
//!
//! References: Q5332, Q5333.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_063::INH_DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt23_063::INH_DIGIVOLVE_SOURCE;
use crate::decision::prompt::catalog::bt23_063::INH_DIGIVOLVE_TARGET;
use crate::decision::prompt::catalog::bt23_063::SELF_DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt23_063::SELF_DIGIVOLVE_TARGET;

/// An [Undead] or [CS] trait Digimon card (the printed box's trash target).
fn undead_or_cs_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt23_063::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt23_063::TRAIT_EXACT_2.matches(&d))
}

/// An [Undead] or [Dark Animal] trait Digimon card (the inherited box's trash target).
fn undead_or_dark_animal_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt23_063::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt23_063::TRAIT_EXACT_3.matches(&d))
}

/// Printed `[When Attacking]`: THIS Digimon may digivolve into an [Undead]/[CS] Digimon card in the
/// trash, paying the target's digivolution line cost.
fn when_attacking_self_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "a Digimon card with the [Undead] or [CS] trait in the trash" — the slots this Digimon can
    // actually digivolve into.
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt23_063::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &undead_or_cs_digimon,
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SELF_DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &SELF_DIGIVOLVE_TARGET)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&trash_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: me,
            trash_index,
            payment: Payment::FULL,
            requirements: crate::effect_evolution::catalog::bt23_063::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// The trash slots `source` may digivolve into for the inherited box — the engine's own
/// enumeration on the axes that op declares, narrowed by [Undead]/[Dark Animal].
fn inherited_trash_slots_for(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt23_063::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &undead_or_dark_animal_digimon,
    )
}

/// Inherited `[When Attacking][OPT]`: 1 of your Digimon may digivolve into an [Undead]/[Dark Animal]
/// Digimon card in the trash, paying the target's digivolution line cost (BT23-062 twin).
fn inherited_when_attacking(ctx: &ActivationCtx) -> RunResult {
    let sources = ctx.all_digimons(Filter::your_digimon());
    // The trash slots at least one of those sources can actually digivolve into.
    let mut trash_cands: Vec<usize> = sources
        .iter()
        .flat_map(|s| inherited_trash_slots_for(ctx, s.clone()))
        .collect();
    trash_cands.sort_unstable();
    trash_cands.dedup();
    if trash_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&INH_DIGIVOLVE_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                inherited_trash_slots_for(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((trash_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Trash,
            &pairs,
            &INH_DIGIVOLVE_TARGET,
            &INH_DIGIVOLVE_SOURCE,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: source,
            trash_index,
            payment: Payment::FULL,
            requirements: crate::effect_evolution::catalog::bt23_063::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-063",
    name: "サングルゥモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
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
        // [Special Digivolution Condition] Lv.3 w/[CS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_ANIMAL, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] This Digimon may digivolve into a Digimon card with the [Undead] or [CS] trait in the trash.",
                "【アタック時】このデジモンをトラッシュの特徴に「アンデッド型」/「CS」を持つデジモンカードに進化できる。",
                "【攻擊時】此數碼寶貝可以進化成廢卡區中擁有「不死型」/「CS」特徵的數碼寶貝卡。",
                "【攻击时】可以将此数码宝贝进化成废弃区中拥有“不死型”/“CS”特征的数码宝贝卡牌。",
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_self_digivolve(ctx),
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
    // The carrier Sangloupmon is buried under for the inherited test (Lv.5 purple).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.6 [Dark Animal] trash target whose line accepts a purple Lv.5 source for cost 4.
    static DARK6: CardDef = CardDef {
        number: "T-DA6",
        name: "Darkbeastmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };
    /// An [Undead] Lv.5 whose only line wants a BLUE Lv.4 — the purple Sangloupmon never meets it.
    static UNDEAD5_BLUE_LINE: CardDef = CardDef {
        number: "T-UD5B",
        name: "Undeadbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    /// A [Dark Animal] Lv.6 whose only line wants a BLUE Lv.5 — the purple carrier never meets it.
    static DARK6_BLUE_LINE: CardDef = CardDef {
        number: "T-DA6B",
        name: "Darkbeastbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DARK_ANIMAL],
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
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        (gate, cards, sources)
    }

    // Printed [When Attacking]: Sangloupmon digivolves itself into the trash [Undead] for its line
    // cost. Only ONE yes/no gate fires — the new top's inherited box does NOT retro-trigger (Q5332).
    #[test]
    fn when_attacking_digivolves_self_into_trash() {
        let reg = Registry::new(vec![&CARD, &UNDEAD5, &PLAIN, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT23-063"], false));
        g.players[0].trash = vec!["T-UD5".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()]; // §8-1-3 draw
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

                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yes_gates += 1;
                    e.answer_choice(Answer::Bool(true))
                }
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
        assert_eq!(crate::memory_from(c, 0), 2, "paid the line cost 3 (5 → 2)");
        // Q5332: the just-buried Sangloupmon's inherited [When Attacking] does not retro-fire —
        // only the printed box's single gate was offered this attack.
        assert_eq!(
            yes_gates, 1,
            "exactly one digivolve gate for the whole attack"
        );
    }

    // Inherited [When Attacking][OPT]: the carrier attacks → digivolves into the trash [Dark Animal].
    #[test]
    fn inherited_digivolves_own_digimon_into_trash_dark_animal() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &DARK6, &PLAIN, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-063", "T-CAR"], false));
        g.players[0].trash = vec!["T-DA6".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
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
            Some("T-DA6"),
            "the carrier digivolved into the [Dark Animal] trash card"
        );
        assert_eq!(crate::memory_from(c, 0), 2, "paid the line cost 4 (6 → 2)");
    }
    // Printed box: a blue Lv.4 line refuses this purple Lv.4 Sangloupmon — nothing to ask about,
    // so the gate is never offered.
    #[test]
    fn a_source_the_printed_line_rejects_is_never_asked_about() {
        let reg = Registry::new(vec![&CARD, &UNDEAD5_BLUE_LINE, &PLAIN, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT23-063"], false));
        g.players[0].trash = vec!["T-UD5B".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let (gate, _, _) = run_to_idle(&mut e, r);
        assert!(!gate, "no line accepts this Digimon → no gate");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker on field");
        assert_eq!(host.stack(), ["BT23-063"], "the stack is untouched");
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-UD5B"),
            "the card stayed in the trash"
        );
        assert_eq!(crate::memory_from(c, 0), 5, "no cost paid");
    }

    // Printed box: beside an [Undead] whose line does accept it, only that card is offered.
    #[test]
    fn the_printed_line_that_refuses_this_digimon_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &UNDEAD5, &UNDEAD5_BLUE_LINE, &PLAIN, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT23-063"], false));
        g.players[0].trash = vec!["T-UD5B".into(), "T-UD5".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let (gate, cards, _) = run_to_idle(&mut e, r);
        assert!(gate, "a usable target exists → the gate is asked");
        assert_eq!(
            cards,
            vec![vec!["T-UD5".to_string()]],
            "the blue-line [Undead] is not a candidate"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker on field");
        assert_eq!(host.stack_top().map(String::as_str), Some("T-UD5"));
    }

    // Inherited box: a blue Lv.5 line refuses the purple Lv.5 carrier — no gate.
    #[test]
    fn an_inherited_source_the_printed_line_rejects_is_never_asked_about() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &DARK6_BLUE_LINE, &PLAIN, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-063", "T-CAR"], false));
        g.players[0].trash = vec!["T-DA6B".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let (gate, _, _) = run_to_idle(&mut e, r);
        assert!(!gate, "no line accepts any source → no gate");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker on field");
        assert_eq!(
            host.stack(),
            ["BT23-063", "T-CAR"],
            "the stack is untouched"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-DA6B"),
            "the card stayed in the trash"
        );
        assert_eq!(crate::memory_from(c, 0), 6, "no cost paid");
    }

    // Inherited box: beside a [Dark Animal] the carrier can reach, the blue-line one is not
    // offered and the source pick lists only the carrier.
    #[test]
    fn the_inherited_line_that_refuses_every_source_is_not_offered() {
        let reg = Registry::new(vec![
            &CARD,
            &CARRIER,
            &DARK6,
            &DARK6_BLUE_LINE,
            &PLAIN,
            &OPP,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-063", "T-CAR"], false));
        g.players[0].trash = vec!["T-DA6B".into(), "T-DA6".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let (gate, cards, sources) = run_to_idle(&mut e, r);
        assert!(gate, "a usable target exists → the gate is asked");
        assert_eq!(
            cards,
            vec![vec!["T-DA6".to_string()]],
            "the blue-line [Dark Animal] is not a candidate"
        );
        assert_eq!(sources, vec![vec![1]], "only the purple Lv.5 carrier");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker on field");
        assert_eq!(host.stack_top().map(String::as_str), Some("T-DA6"));
    }
}
