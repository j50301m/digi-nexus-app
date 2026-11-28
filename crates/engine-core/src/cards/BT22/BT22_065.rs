//! BT22-065 PlatinumNumemon（プラチナヌメモン） — Digimon / Black·Yellow / Lv.6 / DP 8000 / play 9 / Mega / Virus /
//!   [Mutant][CS].
//! Digivolve: Black·Yellow Lv.5: Cost 4 (two single-colour OR lines, §4-24). [Special Digivolution
//!   Condition] [Digivolve] Lv.5 w/[CS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -8000 DP for the turn.
//!   [Your Turn] [Once Per Turn] When any of your opponent's Digimon are deleted, 1 of your other
//!     Digimon with the [CS] trait may digivolve into a Digimon card with the [CS] trait in the hand
//!     without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4923 — the `[Your Turn]` box does NOT activate when an opponent's Digimon and THIS Digimon are
//!   deleted at the same time.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_065::DIGI_GATE;
use crate::decision::prompt::catalog::bt22_065::DIGI_SOURCE;
use crate::decision::prompt::catalog::bt22_065::DIGI_TARGET;
use crate::decision::prompt::catalog::bt22_065::DP_PICK;

/// "a Digimon card with the [CS] trait" — the in-hand digivolve target predicate.
fn cs_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt22_065::TRAIT_EXACT_1.matches(&d)
}

/// effect[0]/[1] `[On Play]`/`[When Digivolving]`: 1 opponent Digimon -8000 DP for the turn.
fn debuff_8000(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -8000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// The hand slots `source` may digivolve into — the engine's own enumeration on the axes the op
/// below declares, narrowed by the face's own [CS].
fn cs_hand_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt22_065::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &cs_digimon,
    )
}

/// effect[2] `[Your Turn][OPT]` `When::OnAnyDeletion`: when an opponent Digimon is deleted, 1 of your
/// other [CS] Digimon may digivolve into a [CS] Digimon card in the hand for free.
fn on_opp_deletion_free_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[Your Turn]".
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if !ctx
        .event
        .deletions()
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon))
    {
        return Ok(Outcome::Nothing);
    }

    // "1 of your OTHER Digimon with the [CS] trait" (the source).
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me)))
        .into_iter()
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i)
                .is_some_and(|d| crate::card_query::catalog::bt22_065::TRAIT_EXACT_1.matches(&d))
        })
        .collect();
    // "a Digimon card with the [CS] trait in the hand" (the target) — the slots at least one of
    // those sources can actually digivolve into (Q1740: the price is waived, the lines are not).
    let mut hand_cands: Vec<usize> = sources
        .iter()
        .flat_map(|s| cs_hand_slots(ctx, s.clone()))
        .collect();
    hand_cands.sort_unstable();
    hand_cands.dedup();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGI_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                cs_hand_slots(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &DIGI_TARGET,
            &DIGI_SOURCE,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: source,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt22_065::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-065",
    name: "プラチナヌメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -8000 DP for the turn.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-8000。",
                "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-8000。",
                "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-8000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your opponent's Digimon are deleted, 1 of your other Digimon with the [CS] trait may digivolve into a Digimon card with the [CS] trait in the hand without paying the cost.",
                "【自分のターン】[ターンに1回]相手のデジモンが消滅したとき、特徴に「CS」を持つ他の自分のデジモン1体を手札の特徴に「CS」を持つデジモンカードにコストを支払わずに進化できる。",
                "【我方回合】［每回合1次］對方的數碼寶貝消滅時，我方1隻其他擁有「CS」特徵的數碼寶貝不需耗費消耗值即可進化成手牌中擁有「CS」特徵的數碼寶貝卡。",
                "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，可以不支付费用将我方另1只拥有“CS”特征的数码宝贝进化成手牌中拥有“CS”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_8000(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_8000(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opp_deletion_free_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A [CS] Lv.4 source on the field + a [CS] Lv.5 hand target that digivolves from it.
    static CS4: CardDef = CardDef {
        number: "T-CS4",
        name: "Cs4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static CS5: CardDef = CardDef {
        number: "T-CS5",
        name: "Cs5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    /// A [CS] Lv.5 whose only line wants a YELLOW Lv.4 — the black [CS] Lv.4 never meets it.
    static CS5_YELLOW_LINE: CardDef = CardDef {
        number: "T-CS5Y",
        name: "Cs5ymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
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
        while r == StepResult::AwaitDecision && guard < 25 {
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

    // [On Play]: 1 opponent Digimon gets -8000 DP for the turn.
    #[test]
    fn on_play_debuffs_8000() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 9;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT22-065".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            10000 - 8000,
            "the foe got -8000 DP"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into PlatinumNumemon debuffs an opponent -8000.
    #[test]
    fn when_digivolving_debuffs_8000() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 9;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT22-065".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            10000 - 8000,
            "the foe got -8000 DP"
        );
    }

    // [Your Turn] OnAnyDeletion: when an opponent Digimon is deleted, another [CS] Digimon digivolves
    // into a [CS] hand card for free.
    #[test]
    fn opp_deletion_free_digivolves_cs() {
        // A Main-phase deleter that deletes the opponent Digimon at iid 20.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(20),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &CS4, &CS5, &FILL, &DEL, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-065"])); // the observer
        g.players[0].battle.push(inst(2, &["T-CS4"])); // the OTHER [CS] Digimon (digivolve source)
        g.players[0].battle.push(inst(3, &["T-DEL"])); // the deleter
        g.players[0].hand = vec!["T-CS5".into()]; // the [CS] hand target (Lv.5 from Lv.4)
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(20, &["T-FOE"])); // opponent Digimon to be deleted
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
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
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-CS5"),
            "the [CS] source digivolved into the [CS] hand card for free"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent Digimon was deleted"
        );
    }
    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements" — a yellow
    // Lv.4 line refuses this black [CS] Lv.4 source, so the gate is never asked.
    #[test]
    fn a_source_the_printed_line_rejects_is_never_asked_about() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(20),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CS4, &CS5_YELLOW_LINE, &FILL, &DEL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-065"]));
        g.players[0].battle.push(inst(2, &["T-CS4"]));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        g.players[0].hand = vec!["T-CS5Y".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 3 });
        let (gate, _, _) = run_to_idle(&mut e, r);
        assert!(!gate, "no line accepts any source → no gate");
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(src.stack(), ["T-CS4"], "the stack is untouched");
        assert_eq!(c.players[0].hand, ["T-CS5Y"], "the card stayed in hand");
        assert_eq!(c.memory, 10);
    }

    // Beside a [CS] Lv.5 whose line the black Lv.4 does meet, only that card is offered — and the
    // source pick lists only the Digimon that line accepts.
    #[test]
    fn the_line_that_refuses_the_source_is_not_offered() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(20),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CS4, &CS5, &CS5_YELLOW_LINE, &FILL, &DEL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-065"]));
        g.players[0].battle.push(inst(2, &["T-CS4"]));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        g.players[0].hand = vec!["T-CS5Y".into(), "T-CS5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 3 });
        let (gate, cards, sources) = run_to_idle(&mut e, r);
        assert!(gate, "a usable target exists → the gate is asked");
        assert_eq!(
            cards,
            vec![vec!["T-CS5".to_string()]],
            "the yellow-line [CS] Lv.5 is not a candidate"
        );
        assert_eq!(
            sources,
            vec![vec![2]],
            "only the black [CS] Lv.4 is a source"
        );
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(src.stack_top().map(String::as_str), Some("T-CS5"));
    }
}
