//! BT20-057 Gankoomon（ガンクゥモン） — Digimon / Black / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Holy Warrior]·[Royal Knight].
//! Digivolve: Black·Red Lv.5: Cost 4 (an OR — a black OR a red Lv.5 source, §4-24; the card is mono
//!   black but its digivolve requirement is black/red).
//! [Effect]
//!   When this card would be played, if you have a Digimon with [Huckmon], [Jesmon] or [Sistermon] in
//!     its name, reduce the play cost by 4.
//!   ＜Reboot＞ ＜Blocker＞
//!   [On Play] [When Digivolving] 1 of your Digimon may digivolve into a level 6 or lower Digimon card
//!     with [Huckmon] in its name or the [Royal Knight] trait in the hand or trash without paying the
//!     cost.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)

use crate::card_query::catalog::bt20_057 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_057::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt20_057::INTO_PICK;
use crate::decision::prompt::catalog::bt20_057::SOURCE_PICK;

/// A ≤Lv.6 Digimon card with [Huckmon] in its name OR the [Royal Knight] trait (the free-digivolve
/// targets, read off a printed def in any zone).
fn target_card(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_level().matches(|l| l <= 6)
        && (query::NAME_CONTAINS_HUCKMON.matches(&d)
            || crate::card_query::catalog::bt20_057::TRAIT_EXACT_1.matches(&d))
}

/// The play-cost reduction: −4 if the controller has a field Digimon with [Huckmon]/[Jesmon]/[Sistermon]
/// in its name.
fn huckmon_jesmon_sistermon_discount(pctx: &PersistentCtx) -> i32 {
    let p = pctx.controller;
    let has = pctx.game.battle(p).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| {
            d.matches_name(&query::NAME_CONTAINS_HUCKMON)
                || d.matches_name(&query::PRINTED_1)
                || d.matches_name(&query::PRINTED_2)
        })
    });
    if has { 4 } else { 0 }
}

/// Where a candidate digivolve target sits — the hand (by index) or the trash (by index).
#[derive(PartialEq, Eq)]
enum TargetSrc {
    Hand(usize),
    Trash(usize),
}

/// The hand-then-trash slots `source` may digivolve into — the engine's own enumeration, restricted
/// to what this card prints (Q1740: free is not a waiver of the requirements — either origin).
fn eligible_targets(ctx: &Ctx, source: Iid) -> Vec<TargetSrc> {
    let ask = |zone| {
        ctx.effect_digivolve_candidates(
            &source,
            zone,
            &crate::effect_evolution::catalog::bt20_057::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &target_card,
        )
    };
    let mut out: Vec<TargetSrc> = ask(CardZone::Hand)
        .into_iter()
        .map(TargetSrc::Hand)
        .collect();
    out.extend(ask(CardZone::Trash).into_iter().map(TargetSrc::Trash));
    out
}

fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|src| !eligible_targets(ctx, src.clone()).is_empty())
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "1 of your Digimon MAY digivolve …" — a single optional labeled gate.
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let mut cands = Vec::new();
        let mut pairs = Vec::new();
        for source in sources {
            for candidate in eligible_targets(ctx, source.clone()) {
                let position = cands
                    .iter()
                    .position(|other| other == &candidate)
                    .unwrap_or_else(|| {
                        cands.push(candidate);
                        cands.len() - 1
                    });
                pairs.push((position, source.clone()));
            }
        }
        let names = cands
            .iter()
            .filter_map(|candidate| match candidate {
                TargetSrc::Hand(index) => ctx
                    .game
                    .own_hand()
                    .get(*index)
                    .cloned()
                    .map(|card| (card, CardZone::Hand)),
                TargetSrc::Trash(index) => ctx
                    .game
                    .trash(p)
                    .get(*index)
                    .cloned()
                    .map(|card| (card, CardZone::Trash)),
            })
            .collect();
        let Some((j, src)) =
            ctx.pick_card_host_pair_from_zones_prompt(names, &pairs, &INTO_PICK, &SOURCE_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        let op = match cands.into_iter().nth(j) {
            Some(TargetSrc::Hand(hand_index)) => Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: src,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt20_057::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            Some(TargetSrc::Trash(trash_index)) => Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target: src,
                trash_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt20_057::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            None => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-057",
    name: "ガンクゥモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Black/Red Lv.5 cost 4 = TWO single-colour OR lines (§4-24) — the digivolve req colour
        // (red) differs from the card colour (black), encoded exactly per the data.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Reboot, Property::Blocker],
    play_cost_mods: &[PlayCostMod {
        reduction: huckmon_jesmon_sistermon_discount,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] 1 of your Digimon may digivolve into a level 6 or lower Digimon card with [Huckmon] in its name or the [Royal Knight] trait in the hand or trash without paying the cost.",
            "【登場時】【進化時】自分のデジモン1体を手札/トラッシュの名称に「ハックモン」を含むか特徴に「ロイヤルナイツ」を持つLv.6以下のデジモンカードにコストを支払わずに進化できる。",
            "【登場時】【進化時】我方1隻數碼寶貝不需耗費消耗值即可進化成手牌/廢卡區中名稱包含「哈克獸」或擁有「皇家騎士」特徵Lv.6以下的數碼寶貝卡。",
            "【登场时】【进化时】可以不支付费用将我方1只数码宝贝进化成手牌/废弃区中的名称中包含“哈克兽”或拥有“皇家骑士”特征且等级不高于Lv.6的数码宝贝卡牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUCKMON: CardDef = CardDef {
        number: "T-HUCK",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A source Digimon to digivolve.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A ≤Lv.6 [Royal Knight] digivolve target whose printed Black Lv.4 line accepts the Lv.4 source.
    static RK_TARGET: CardDef = CardDef {
        number: "T-RK",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The same target, but its only line wants a YELLOW Lv.5 — the black Lv.4 source never meets it.
    static RK_YELLOW: CardDef = CardDef {
        number: "T-RKY",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A ≤Lv.6 [Huckmon]-name trash target whose printed Black Lv.4 line accepts the Lv.4 source.
    static HUCK6: CardDef = CardDef {
        number: "T-HUCK6",
        name: "セイバーハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A black Lv.5 source for digivolving INTO Gankoomon (covers the §4-22 + black digivolve line).
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    #[test]
    fn icons_and_dual_lines() {
        assert!(CARD.properties.contains(&Property::Reboot));
        assert!(CARD.properties.contains(&Property::Blocker));
        // Black/Red digivolve req on a mono-black card → two single-colour OR lines.
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "two single-colour OR lines"
        );
        assert!(
            CARD.digivolve.iter().any(|r| r.colors == [Color::Red]),
            "a red line exists (cross-colour req)"
        );
    }

    // play-cost reduction: with a [Huckmon] on the field, the play cost is 12 − 4 = 8 (memory delta).
    #[test]
    fn play_cost_reduced_with_huckmon() {
        let reg = Registry::new(vec![&CARD, &HUCKMON, &SRC]);
        let mut g = base();
        g.memory = 8; // 12 − 4 = 8 exactly affordable → memory lands at 0
        g.players[0].battle.push(inst(1, &["T-HUCK"]));
        g.players[0].hand = vec!["BT20-057".into()];
        g.players[0].deck = vec!["T-SRC".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the [On Play] digivolve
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-057")),
            "Gankoomon was played"
        );
        assert_eq!(
            c.memory, 0,
            "play cost 8 paid (12 − 4 with a [Huckmon] on the field)"
        );
    }

    // No [Huckmon]/[Jesmon]/[Sistermon] on the field → full play cost 12 (the discount returns 0).
    #[test]
    fn play_cost_full_without_named_digimon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.memory = 12; // exactly the full cost → memory lands at 0
        g.players[0].hand = vec!["BT20-057".into()];
        g.players[0].deck = vec!["T-SRC".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-057")),
            "Gankoomon was played"
        );
        assert_eq!(c.memory, 0, "full play cost 12 paid (no discount)");
    }

    // [On Play]: a source Digimon digivolves into a ≤Lv.6 [Royal Knight] from hand for free.
    #[test]
    fn on_play_digivolves_into_royal_knight_from_hand() {
        let reg = Registry::new(vec![&CARD, &SRC, &RK_TARGET]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC"])); // a Lv.4 source
        g.players[0].hand = vec!["BT20-057".into(), "T-RK".into()];
        g.players[0].deck = vec!["T-SRC".into(); 4]; // §8-1-3 draw fuel
        // Play Gankoomon (its [On Play]) — pre-place an iid so it doesn't collide.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the [Royal Knight]
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-RK"),
            "digivolved into the [Royal Knight]"
        );
    }

    // [On Play]: the free digivolve may also pull the target from the TRASH.
    #[test]
    fn on_play_digivolves_into_huckmon_from_trash() {
        let reg = Registry::new(vec![&CARD, &SRC, &HUCK6, &SRC5]);
        let mut g = base();
        // Digivolve a Lv.5 source INTO Gankoomon (so the [When Digivolving] fires).
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].battle.push(inst(2, &["T-SRC"])); // the source that will digivolve into [Huckmon]
        g.players[0].hand = vec!["BT20-057".into()];
        g.players[0].trash = vec!["T-HUCK6".into()]; // a [Huckmon]-name card in trash (the target)
        g.players[0].deck = vec!["T-SRC".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-HUCK6"),
            "digivolved into the trash [Huckmon]"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-HUCK6"),
            "the [Huckmon] left the trash"
        );
    }
    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements" — the HAND
    // origin. The only candidate wants a YELLOW Lv.5, so the black Lv.4 source stays put.
    #[test]
    fn a_hand_target_the_printed_line_rejects_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &SRC, &RK_YELLOW, &RK_TARGET]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        // T-RKY wants a YELLOW Lv.5; T-RK wants a BLACK Lv.4, which the source IS.
        g.players[0].hand = vec!["BT20-057".into(), "T-RKY".into(), "T-RK".into()];
        g.players[0].deck = vec!["T-SRC".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                    let wanted: Vec<usize> = {
                        let options: Vec<CardId> = card_indices
                            .iter()
                            .map(|&index| options[index].clone())
                            .collect();
                        {
                            assert_eq!(
                                options.iter().map(String::as_str).collect::<Vec<_>>(),
                                ["T-RK"],
                                "the yellow-line [Royal Knight] is not a candidate"
                            );
                            vec![0]
                        }
                    };
                    let card = card_indices[wanted[0]];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options.iter().map(String::as_str).collect::<Vec<_>>(),
                        ["T-RK"],
                        "the yellow-line [Royal Knight] is not a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(src.stack(), ["T-SRC", "T-RK"], "it reached the usable one");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RKY"),
            "the refused target stayed in the hand"
        );
    }

    // The same, from the TRASH origin.
    #[test]
    fn a_trash_target_the_printed_line_rejects_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &SRC, &RK_YELLOW, &HUCK6, &SRC5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].battle.push(inst(2, &["T-SRC"]));
        g.players[0].hand = vec!["BT20-057".into()];
        // T-RKY wants a YELLOW Lv.5; T-HUCK6 wants a BLACK Lv.4, which iid 2 IS.
        g.players[0].trash = vec!["T-RKY".into(), "T-HUCK6".into()];
        g.players[0].deck = vec!["T-SRC".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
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
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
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
                            assert_eq!(
                                options.iter().map(String::as_str).collect::<Vec<_>>(),
                                ["T-HUCK6"],
                                "the yellow-line [Royal Knight] is not a candidate"
                            );
                            vec![0]
                        }
                    };
                    let card = card_indices[wanted[0]];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options.iter().map(String::as_str).collect::<Vec<_>>(),
                        ["T-HUCK6"],
                        "the yellow-line [Royal Knight] is not a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(
            src.stack(),
            ["T-SRC", "T-HUCK6"],
            "it reached the usable one"
        );
        assert_eq!(c.players[0].trash, ["T-RKY"], "the refused target stays");
    }
}
