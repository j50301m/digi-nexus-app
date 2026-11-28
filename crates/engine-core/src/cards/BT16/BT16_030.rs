//! BT16-030 Salamon（プロットモン） — Digimon / Yellow·Purple / Lv.3 / DP 1000 / play 3 /
//!   digivolve Purple 1 from Lv.2, Red 1 from Lv.2 / Rookie / Vaccine / [Mammal].
//! [Special Digivolution Condition] [Digivolve] [Nyaromon]: Cost 0
//! [Effect] [Start of Your Main Phase] [On Play] If it's your turn, 1 of your Digimon may digivolve
//!   into a level 4 Digimon card with the [Holy Beast] or [Free] trait in the trash with the
//!   digivolution cost reduced by 1.
//! [Inherited] [Your Turn] All of your opponent's Security Digimon get -3000 DP.
//! [Security] (none)
//! Q&A: Q2626 — the effect does NOT ignore digivolution requirements: the chosen line must accept
//!   the source, and the cost is that line's cost − 1.
//!
//! - inherited W4: a `SecuritySide::Opponents` `SecurityMod` — on YOUR turn the opponent's Security
//!   Digimon get -3000 DP (ST19-03 idiom).
//!
//! References: §2-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_030::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt16_030::SOURCE_PICK;
use crate::decision::prompt::catalog::bt16_030::TARGET_PICK;

/// "a level 4 Digimon card with the [Holy Beast] or [Free] trait" — `[Free]` is an ATTRIBUTE.
fn level4_holy_beast_or_free(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(4)
        && ((crate::card_query::catalog::bt16_030::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt16_030::TRAIT_EXACT_2.matches(&d))
            || crate::card_query::catalog::bt16_030::TRAIT_EXACT_2.matches(&d))
}

/// The trash slots `source` may digivolve into — the engine's own enumeration, narrowed to the
/// level 4 [Holy Beast]/[Free] cards this effect names.
fn eligible_trash_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt16_030::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| level4_holy_beast_or_free(d),
    )
}

fn start_main_or_on_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your turn"
    }
    // "a level 4 Digimon card with the [Holy Beast] or [Free] trait in the trash" — the effect's own
    // restriction.
    // Q2626/Q2634: the requirements are read, so a source only counts while some trash card this
    // effect names actually accepts it.
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|src| !eligible_trash_slots(ctx, src.clone()).is_empty())
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                eligible_trash_slots(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((trash_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Trash,
            &pairs,
            &TARGET_PICK,
            &SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: source,
            trash_index,
            // "with the digivolution cost reduced by 1" (§7-1-3: floored at 0).
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt16_030::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-030",
    name: "プロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Nyaromon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ニャロモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase] [On Play]",
            "【自分のメインフェイズ開始時】【登場時】",
            "【我方主要階段開始時】【登場時】",
            "【我方的主要阶段开始时】【登场时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] [On Play] If it's your turn, 1 of your Digimon may digivolve into a level 4 Digimon card with the [Holy Beast] or [Free] trait in the trash with the digivolution cost reduced by 1.",
            "【自分のメインフェイズ開始時】【登場時】自分のターンなら、自分のデジモン1体をトラッシュの特徴に「聖獣型」/「フリー」を持つLv.4のデジモンカードに支払う進化コスト-1で進化できる。",
            "【我方主要階段開始時】【登場時】若是我方回合，我方1隻數碼寶貝可耗費進化消耗值-1進化成廢卡區中擁有「聖獸型」/「自由種」特徵Lv.4的數碼寶貝卡。",
            "【我方的主要阶段开始时】【登场时】若在我方的回合中，则可以将我方1只数码宝贝以需支付的进化费用-1进化成废弃区中拥有“圣兽型”/“自由”特征的Lv.4数码宝贝卡牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main_or_on_play(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main_or_on_play(ctx),
            },
        ),
    ],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -3000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 yellow base on the field (the digivolve SOURCE).
    static YELLOW3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Holy Beast] in trash that digivolves from a Yellow Lv.3 for cost 4.
    static HOLY4: CardDef = CardDef {
        number: "T-HB4",
        name: "HolyBeast4",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::HOLY_BEAST],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.4 [Free]-ATTRIBUTE (no Holy Beast trait) trash card, same line.
    static FREE4: CardDef = CardDef {
        number: "T-F4",
        name: "Free4",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        attribute: Attribute::Free,
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A 4000-DP host that sits ON TOP of Salamon (so the INHERITED W4 debuff is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SEC6000: CardDef = CardDef {
        number: "T-S6",
        name: "Sec6000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: a Yellow Lv.3 source digivolves into the trash [Holy Beast] Lv.4 for cost 4 − 1 = 3.
    #[test]
    fn on_play_digivolves_source_from_trash_holy_beast() {
        let reg = Registry::new(vec![&CARD, &YELLOW3, &HOLY4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y3"])); // the source on the field
        g.players[0].hand = vec!["BT16-030".into()];
        g.players[0].deck = vec!["T-Y3".into(); 2]; // §8-1-3 draw (play + digivolve)
        g.players[0].trash = vec!["T-HB4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // source
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash target
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-HB4"),
            "digivolved into the trash Holy Beast"
        );
        // memory: Salamon play cost 3 (6 → 3), then digivolve cost 4 − 1 = 3 (3 → 0).
        assert_eq!(c.memory, 0, "paid play 3 then digivolve 3 (cost 4 − 1)");
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-HB4"),
            "the trash card was consumed"
        );
    }

    // A Lv.4 [Free]-ATTRIBUTE trash card is also a valid target (§2-3-2: the attribute cell IS a trait).
    #[test]
    fn free_attribute_trash_card_is_eligible() {
        let reg = Registry::new(vec![&CARD, &YELLOW3, &FREE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y3"]));
        g.players[0].hand = vec!["BT16-030".into()];
        g.players[0].deck = vec!["T-Y3".into(); 2];
        g.players[0].trash = vec!["T-F4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-F4"),
            "digivolved into the [Free]-attribute card"
        );
    }

    /// A BLUE Lv.3: no trash card this effect names has a line that accepts it.
    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    /// A level 4 [Holy Beast] whose only line wants a GREEN Lv.3 — neither the blue Lv.3 nor the
    /// Salamon that plays itself onto the board meets it.
    static HOLY4_GREEN_LINE: CardDef = CardDef {
        number: "T-HB4G",
        name: "HolyBeast4Green",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::HOLY_BEAST],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // Q2626: "with the digivolution cost reduced by 1" does not waive the requirements. With no
    // source the trash card's green line accepts there is nothing to ask about — no gate.
    #[test]
    fn no_source_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &HOLY4_GREEN_LINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].hand = vec!["BT16-030".into()];
        g.players[0].deck = vec!["T-B3".into(); 2];
        g.players[0].trash = vec!["T-HB4G".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DIGIVOLVE_GATE) {
                saw_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(!saw_gate, "no source the line accepts → no gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "the green line refuses the blue source"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-HB4G"));
        assert_eq!(c.memory, 3, "only Salamon's own play cost 3 was paid");
    }

    // With BOTH a source the line accepts and one it refuses on the board, only the accepted one is
    // offered as the source.
    #[test]
    fn the_source_pick_offers_only_the_digimon_the_line_accepts() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &YELLOW3, &HOLY4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].battle.push(inst(2, &["T-Y3"]));
        g.players[0].hand = vec!["BT16-030".into()];
        g.players[0].deck = vec!["T-B3".into(); 2];
        g.players[0].trash = vec!["T-HB4".into()];
        let mut e = Engine::new(g, &reg);
        let mut source_options: Option<Vec<crate::Iid>> = None;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_source_pick = d.prompt.label.as_ref() == Some(&SOURCE_PICK);
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        {
                            {
                                source_options = Some(options.clone());
                            }
                            options.into_iter().take(1).collect()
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    if is_source_pick {
                        source_options = Some(options.clone());
                    }
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            source_options,
            Some(vec![2, 30]),
            "the blue Lv.3 is not offered; the yellow Lv.3 and the Salamon just played are"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-HB4"),
        );
    }

    // W4 inherited: on YOUR turn, the opponent's Security Digimon get -3000 DP.
    #[test]
    fn inherited_debuffs_opponent_security_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT16-030", "T-HOST"])];
        g.players[1].security = vec!["T-S6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 4000 attacker survives (sec debuffed to 3000)"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the security card was checked/trashed"
        );
    }

    // box0 [Start of Your Main Phase]: a Yellow Lv.3 source digivolves into the trash [Holy Beast]
    // Lv.4 for cost 4 − 1 = 3.
    #[test]
    fn start_of_main_digivolves_source_from_trash_holy_beast() {
        let reg = Registry::new(vec![&CARD, &YELLOW3, &HOLY4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase Breeding → Main fires Main's start hooks
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y3"])); // the source on the field
        g.players[0].battle.push(inst(2, &["BT16-030"])); // Salamon, carrying the box
        g.players[0].trash = vec!["T-HB4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // source
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash target
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-HB4"),
            "digivolved into the trash Holy Beast"
        );
        assert_eq!(c.memory, 0, "paid the digivolve cost 4 − 1 = 3");
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("ニャロモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 0);
    }
}
