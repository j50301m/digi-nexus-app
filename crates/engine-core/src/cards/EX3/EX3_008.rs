//! EX3-008 Flamedramon（フレイドラモン） — Digimon / Red / Lv.4 / DP 5000 / play 5 / Armor Form / Free / [Dragonkin].
//! Digivolve: Red/Purple Lv.3: Cost 2 (§4-24 two single-colour OR lines).
//! [Effect]
//!   [When Digivolving] Activate 1 of the effects below.
//!     ・1 of your other Digimon may digivolve into a level 4 purple Digimon card with [Free] in its
//!       traits from your trash for the cost.
//!     ・This Digimon and one of your other Digimon may DNA digivolve into a Digimon card in your hand
//!       for the cost.
//! [Inherited]
//!   [End of Your Turn] This Digimon and one of your other Digimon may DNA digivolve into a Digimon
//!     card in your hand for the cost.
//! [Security] (none)
//! Q&A: Q3374 — after the [When Digivolving] DNA digivolve ends the turn, the INHERITED [End of Your
//!   Turn] DNA can still fire (they are separate effects). Q3375 — mode (a)'s "1 of your other Digimon"
//!   source does NOT have to be purple (only the trash card it digivolves INTO is purple).
//!
//! - digivolve: the printed Red/Purple Lv.3 line = §4-24 colour OR → two single-colour lines.
//!
//! References: §2-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_008::GROUP_OTHER_DIGIMON;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_008::GROUP_THIS_DIGIMON;

use crate::decision::prompt::catalog::ex3_008::MODE_PROMPT;
// Mode label A: matches the card's first bullet line (EN/JA/zh-Hant/zh-Hans).
use crate::decision::prompt::catalog::ex3_008::MODE_A_LABEL;
// Mode label B: matches the card's second bullet line (EN/JA/zh-Hant/zh-Hans).
use crate::decision::prompt::catalog::ex3_008::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::ex3_008::MODE_B_LABEL;
use crate::decision::prompt::catalog::ex3_008::SOURCE_PICK;
use crate::decision::prompt::catalog::ex3_008::TRASH_PICK;

/// A Lv.4 PURPLE Digimon card with the [Free] attribute (mode (a)'s trash target).
fn lv4_purple_free(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(4)
        && d.printed_colors().contains(&Color::Purple)
        && crate::card_query::catalog::ex3_008::TRAIT_EXACT_1.matches(&d)
}

/// The trash Lv.4-purple-[Free] cards `source` can digivolve into, by trash index.
fn accepting_trash_indices(ctx: &Ctx, source: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::ex3_008::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| lv4_purple_free(d),
    )
    .into_iter()
    .filter_map(|i| {
        ctx.game
            .trash(ctx.controller)
            .get(i)
            .map(|c| (i, c.clone()))
    })
    .collect()
}

/// The friendly OTHER Digimon that could be mode (a)'s digivolve source.
fn mode_a_sources(ctx: &Ctx, me: Iid) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().exclude(Some(me)))
        .into_iter()
        .filter(|s| !accepting_trash_indices(ctx, s.clone()).is_empty())
        .collect()
}

fn mode_a(ctx: &Ctx, me: Iid) -> RunResult {
    let sources = mode_a_sources(ctx, me);
    let Some(source) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &SOURCE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let cands = accepting_trash_indices(ctx, source.clone());
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &TRASH_PICK)?.first() else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(trash_index, _)) = cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
        controller: ctx.controller,
        target: source,
        trash_index,
        payment: Payment::PrintedCost { discount: 0 },
        requirements: crate::effect_evolution::catalog::ex3_008::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

fn mode_b(ctx: &Ctx, me: Iid) -> RunResult {
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon && !d.dna().is_empty())
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // ONE window: the hand target + this Digimon (a preselected sole-option slot) + the other.
    let partners: Vec<DnaSourceCand> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me.clone())))
        .into_iter()
        .map(DnaSourceCand::Field)
        .collect();
    let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
        DnaTargetSlot {
            zone: CardZone::Hand,
            candidates: cands,
        },
        DnaSourceSlots::SlotsMin0 {
            slots: [vec![DnaSourceCand::Field(me)], partners],
            headings: [GROUP_THIS_DIGIMON.clone(), GROUP_OTHER_DIGIMON.clone()],
        },
        None,
        &DNA_SET_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
        hand_idx,
        sources,
        then: None,
    }]))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.pick_mode_prompt(&[&MODE_A_LABEL, &MODE_B_LABEL], &MODE_PROMPT)? == 0 {
        mode_a(ctx, me)
    } else {
        mode_b(ctx, me)
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX3-008",
    name: "フレイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] This Digimon and one of your other Digimon may DNA digivolve into a Digimon card in your hand for the cost.",
                "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにコストを支払ってジョグレス進化できる。",
                "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，耗費消耗值即可合體進化成手牌中的數碼寶貝卡。",
                "【我方的回合结束时】可以支付费用，将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Activate 1 of the effects below.・1 of your other Digimon may digivolve into a level 4 purple Digimon card with [Free] in its traits from your trash for the cost.・This Digimon and one of your other Digimon may DNA digivolve into a Digimon card in your hand for the cost.",
                "【進化時】以下の効果から1つを発揮する。・他の自分のデジモン1体を、自分のトラッシュの特徴に「フリー」を持つ紫のLv.4のデジモンカード1枚にコストを支払って進化できる。・このデジモンと他の自分のデジモンで、手札のデジモンカードにコストを支払ってジョグレス進化できる。",
                "【進化時】發揮以下其中1種効果。・我方1隻其他的數碼寶貝，耗費消耗值即可進化成我方廢卡區中1張擁有「自由種」特徵紫色Lv.4的數碼寶貝卡。・使用此數碼寶貝和我方其他數碼寶貝，耗費消耗值即可合體進化成手牌中的數碼寶貝卡。",
                "【进化时】选择以下的1个效果发动。\n·可以支付费用，将我方另1只数码宝贝进化成我方废弃区中1张拥有“自由”特征的Lv.4紫色数码宝贝卡牌。\n·可以支付费用，将此数码宝贝和我方其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_granted_dna(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 red source for Flamedramon.
    static RED3: CardDef = CardDef {
        number: "T-RED3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 purple [Free] trash card that accepts a Lv.3 source for cost 3.
    static PURPLE_FREE4: CardDef = CardDef {
        number: "T-PF4",
        name: "PurpleFree4",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        attribute: Attribute::Free,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // Another Lv.3 friendly Digimon (a mode (a) source).
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A DNA-capable hand card accepting Red (EX3-008) + Blue (SRC3).
    static DNA_TARGET: CardDef = CardDef {
        number: "T-DNA8",
        name: "DnaTarget8",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: None,
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: None,
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Mode (a) only available: digivolve Flamedramon (from RED3), and its [When Digivolving] makes
    // ANOTHER friendly Lv.3 (SRC3) digivolve into the trash Lv.4 purple [Free] card for its line cost.
    #[test]
    fn mode_a_other_digimon_digivolves_from_trash() {
        let reg = Registry::new(vec![&CARD, &RED3, &PURPLE_FREE4, &SRC3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-RED3"])); // the Flamedramon digivolve target
        g.players[0].battle.push(inst(2, &["T-SRC3"])); // the mode (a) source
        g.players[0].hand = vec!["EX3-008".into()];
        g.players[0].trash = vec!["T-PF4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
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
                // Only mode (a) is available (no DNA-capable hand card) → no ChooseMode.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.stack_top().map(String::as_str) == Some("T-PF4")),
            "the OTHER Digimon (iid 2) digivolved into the trash Lv.4 purple [Free] card"
        );
        assert!(
            c.players[0].trash.iter().all(|x| x != "T-PF4"),
            "the trash card was consumed"
        );
    }

    // Box coverage: inherited [End of Your Turn] (effect[1]) — the shared
    // `end_of_turn_granted_dna` body, opened by passing with memory at 0.
    #[test]
    fn end_of_turn_dna_digivolves_into_hand_card() {
        let reg = Registry::new(vec![&CARD, &SRC3, &DNA_TARGET, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0; // Pass hands memory over, opening the end-of-turn window
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX3-008", "T-FILL"])); // buried → inherited box live
        g.players[0].battle.push(inst(2, &["T-SRC3"])); // the Blue partner
        g.players[0].hand = vec!["T-DNA8".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1, 2,
            ]))))],
        );
        let c = e.committed();
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-DNA8"))
            .expect("the DNA result is on the field");
        assert!(
            dna.stack().iter().any(|t| t == "EX3-008") && dna.stack().iter().any(|t| t == "T-SRC3"),
            "both sources are stacked underneath"
        );
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1 && i.iid != 2),
            "the two materials are gone as separate Digimon"
        );
    }

    // Both printed modes remain selectable when neither has a target.
    #[test]
    fn empty_modes_resolve_without_changes() {
        let reg = Registry::new(vec![&CARD, &RED3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-RED3"]));
        g.players[0].hand = vec!["EX3-008".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        for mode in 0..2 {
            let mut e = Engine::new(g.clone(), &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(e.decision().map(|d| d.kind.selection_kind()),
            Some(DecisionKind::ChooseMode { labels, .. }) if labels.len() == 2));
            assert_eq!(e.answer_choice(Answer::Number(mode)), StepResult::Idle);
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("EX3-008")),
                "Flamedramon digivolved; the [When Digivolving] did nothing (no targets)"
            );
        }
    }

    #[test]
    fn native_mode_a_can_be_declined() {
        let registry = crate::card_registry();
        for player in 0..2 {
            let mut game = Game::new();
            game.turn = player;
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = if player == 0 { 10 } else { -10 };
            game.next_iid = 100;
            for seat in 0..2 {
                game.players[seat].deck = vec!["ST1-03".into(); 12];
                game.players[seat].security = vec!["ST1-03".into(); 2];
            }
            game.players[player]
                .battle
                .push(Instance::new(1, vec!["ST1-03".into()]));
            game.players[player]
                .battle
                .push(Instance::new(2, vec!["BT2-068".into()]));

            game.players[player].hand = vec!["EX3-008".into()];
            game.players[player].trash = vec!["EX3-058".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::Digivolve {
                    player,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            if matches!(
                engine
                    .decision()
                    .map(|decision| decision.kind.selection_kind()),
                Some(DecisionKind::ChooseMode { .. })
            ) {
                assert_eq!(
                    engine.answer_choice(Answer::Number(0)),
                    StepResult::AwaitDecision
                );
            }
            assert!(matches!(
                engine
                    .decision()
                    .map(|decision| decision.kind.selection_kind()),
                Some(DecisionKind::ChooseDigimon { min: 0, max: 1, .. })
            ));
            assert_eq!(engine.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
            let state = engine.committed();
            assert!(
                state.players[player]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 2)
                    .is_some_and(|instance| instance
                        .stack_top()
                        .is_some_and(|card| card == "BT2-068"))
            );
            assert!(
                state.players[player]
                    .trash
                    .iter()
                    .any(|card| card == "EX3-058")
            );
        }
    }

    #[test]
    fn native_mode_b_dna_can_be_declined() {
        let registry = crate::card_registry();
        for player in 0..2 {
            let mut game = Game::new();
            game.turn = player;
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = if player == 0 { 10 } else { -10 };
            game.next_iid = 100;
            for seat in 0..2 {
                game.players[seat].deck = vec!["ST1-03".into(); 12];
                game.players[seat].security = vec!["ST1-03".into(); 2];
            }
            game.players[player]
                .battle
                .push(Instance::new(1, vec!["ST1-03".into()]));
            game.players[player]
                .battle
                .push(Instance::new(2, vec!["EX3-058".into()]));

            game.players[player].hand = vec!["EX3-008".into(), "EX3-061".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::Digivolve {
                    player,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            if matches!(
                engine
                    .decision()
                    .map(|decision| decision.kind.selection_kind()),
                Some(DecisionKind::ChooseMode { .. })
            ) {
                assert_eq!(
                    engine.answer_choice(Answer::Number(1)),
                    StepResult::AwaitDecision
                );
            }
            assert!(matches!(
                engine
                    .decision()
                    .map(|decision| decision.kind.selection_kind()),
                Some(DecisionKind::ChooseGrouped { .. })
            ));
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![])),
                StepResult::Idle
            );
            let state = engine.committed();
            assert_eq!(state.players[player].battle.len(), 2);
            assert!(
                state.players[player]
                    .hand
                    .iter()
                    .any(|card| card == "EX3-061")
            );
        }
    }

    #[test]
    fn empty_normal_evolution_mode_remains_selectable() {
        let registry = crate::card_registry();
        for player in 0..2 {
            let mut game = Game::new();
            game.turn = player;
            game.phase = Phase::Main;
            game.turn_count = 4;
            game.memory = if player == 0 { 10 } else { -10 };
            game.next_iid = 100;
            for seat in &mut game.players {
                seat.deck = vec!["ST1-03".into(); 12];
                seat.security = vec![SecCard::down("ST1-03".into()); 2];
            }
            game.players[player].battle = vec![
                Instance::new(1, vec!["ST1-03".into()]),
                Instance::new(2, vec!["EX3-058".into()]),
            ];
            game.players[player].hand = vec!["EX3-008".into(), "EX3-061".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::Digivolve {
                    player,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            assert!(
                matches!(engine.decision().map(|decision| decision.kind.selection_kind()),
            Some(DecisionKind::ChooseMode { labels, .. }) if labels.len() == 2)
            );
            assert_eq!(engine.answer_choice(Answer::Number(0)), StepResult::Idle);
            assert_eq!(engine.committed().players[player].battle.len(), 2);
            assert!(
                engine.committed().players[player]
                    .hand
                    .iter()
                    .any(|card| card == "EX3-061")
            );
        }
    }
}
