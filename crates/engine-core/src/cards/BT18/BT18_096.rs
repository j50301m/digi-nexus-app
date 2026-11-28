//! BT18-096 Lord of Devastation and Rebirth（破壊と再生を司るもの） — Option / Red·Yellow / play cost 6 / [Ten Warriors].
//! Effect: While you have a [Hybrid] or [Ten Warriors] trait Digimon, you may ignore this card's color
//!           requirements.
//!         [Main] 1 of your Digimon or Tamers may digivolve into [Susanoomon] in the hand or trash
//!           without paying the cost. Then, by placing up to 4 of your Tamers with different colors as
//!           1 of your [Susanoomon]'s bottom digivolution cards, gain 1 memory for each placed card.
//! Inherited: (none)
//! Security: [Security] You may play 1 Tamer card with inherited effects from your hand or trash
//!           without paying the cost. Then, add this card to the hand.
//! Q&A: Q1686/Q1687 — a Tamer is a legal source when a [Susanoomon] copy's own Tamer line accepts it
//!   (BT7-112: its "by placing 10 cards" is still paid, only the memory is waived); the source is chosen
//!   first and cannot be changed afterwards. Q3047 — the placed Tamers come from the BATTLE area. Q3048 — a red/blue Tamer and a red/yellow
//!   Tamer can both be placed. The general criterion is §4-25 (Q6099/Q6113, Q5003–Q5005): each placed
//!   Tamer references a distinct colour of its own, so two IDENTICAL red/blue duals are also legal
//!   (red + blue references) — "different colour-sets" is neither necessary nor sufficient.

use crate::card_query::catalog::bt18_096 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_096::DIGIV_SRC_PICK;
use crate::decision::prompt::catalog::bt18_096::PLACE_PICK;
use crate::decision::prompt::catalog::bt18_096::SUSA_ZONE_PICK;

/// `color_waiver`: while the controller has a [Hybrid] or [Ten Warriors] Digimon on the field.
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        d.is_digimon()
            && (crate::card_query::catalog::bt18_096::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::bt18_096::TRAIT_EXACT_2.matches(&d))
    })
}

fn is_susanoomon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && matches_is_susanoomon(d)
}

fn field_is_susanoomon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && matches_is_susanoomon(d)
}

fn matches_is_susanoomon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_SUSANOOMON)
}

/// Can `host` digivolve into the [Susanoomon] at `(zone, index)` with the memory cost waived?
/// 「コストを支払わずに」 waives the memory only (§16-26): the printed requirements still apply, and
/// a Tamer digivolves only through a copy's own Tamer line (BT7-112, Q1686 — its "by placing 10
/// cards" is that copy's effect and is still paid).
fn susanoomon_accepts(ctx: &Ctx, host: Iid, zone: CardZone, index: usize) -> bool {
    match zone {
        CardZone::Trash => {
            ctx.trash_digivolution_payment_allows(&host, index, &Payment::WithoutPaying)
        }
        _ => ctx.hand_digivolution_payment_allows(&host, index, &Payment::WithoutPaying),
    }
}

/// The optional digivolution completes before the placement host is chosen.
fn digivolve_into_susanoomon(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    let p = ctx.controller;
    // §15-10 「1枚」 is the controller's choice, so EVERY [Susanoomon] in either zone is a
    // candidate — several printings share the name and their boxes differ, so taking the first
    // index in each zone decides for the player.
    let hand = ctx.game.own_hand();
    let trash = ctx.game.trash(p);
    let mut cands: Vec<(CardZone, usize, CardId)> = Vec::new();
    for (i, c) in hand.iter().enumerate() {
        if ctx
            .registry
            .get(c)
            .is_some_and(|card| (is_susanoomon)(&card))
        {
            cands.push((CardZone::Hand, i, c.clone()));
        }
    }
    for (i, c) in trash.iter().enumerate() {
        if ctx
            .registry
            .get(c)
            .is_some_and(|card| (is_susanoomon)(&card))
        {
            cands.push((CardZone::Trash, i, c.clone()));
        }
    }
    // The source: a battle Digimon or Tamer some copy can actually digivolve from. The source is
    // fixed by the complete choice (Q1687), so only compatible source/copy pairs are offered.
    let sources: Vec<Iid> = ctx
        .game
        .battle(p)
        .map(|i| i.iid())
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
                && cands
                    .iter()
                    .any(|&(zone, index, _)| susanoomon_accepts(ctx, iid.clone(), zone, index))
        })
        .collect();
    if sources.is_empty() || cands.is_empty() {
        return Ok(None);
    }
    let pairs: Vec<_> = cands
        .iter()
        .enumerate()
        .flat_map(|(position, &(zone, index, _))| {
            sources
                .iter()
                .filter(move |&host| susanoomon_accepts(ctx, host.clone(), zone, index))
                .cloned()
                .map(move |host| (position, host))
        })
        .collect();
    let chosen = ctx
        .optional_selection(&DIGIV_SRC_PICK, |selection| {
            selection.pick_card_host_pair_from_zones_prompt(
                cands
                    .iter()
                    .map(|(zone, _, card)| (card.clone(), *zone))
                    .collect(),
                &pairs,
                &SUSA_ZONE_PICK,
                &DIGIV_SRC_PICK,
            )
        })?
        .flatten();
    let Some((chosen, host)) = chosen else {
        return Ok(None);
    };
    let Some((zone, index, _)) = cands.get(chosen) else {
        return Ok(None);
    };
    Ok(Some(match zone {
        CardZone::Trash => Op::EffectDigivolveFromTrash {
            controller: p,
            target: host,
            trash_index: *index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt18_096::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        _ => Op::EffectDigivolveFromHand {
            controller: p,
            target: host,
            hand_index: *index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt18_096::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        },
    }))
}

use crate::decision::prompt::catalog::bt18_096::HOST_PICK;

static MAIN: EffectStage = EffectStage::Then {
    run: |ctx, _| Ok(digivolve_into_susanoomon(ctx)?.into_iter().collect()),
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Required,
        payment: CostPlan::One(CostPart::PlaceDistinctColorFieldUnder {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.game
                        .battle(ctx.controller)
                        .filter(|i| {
                            top_card_def(ctx.game, ctx.registry, i.iid())
                                .is_some_and(|d| field_is_susanoomon(&d))
                        })
                        .map(|i| i.iid())
                        .collect()
                },
                prompt: &HOST_PICK,
                auto_single: true,
            },
            candidates: |ctx| {
                ctx.game
                    .battle(ctx.controller)
                    .filter(|i| {
                        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                    })
                    .map(|i| i.iid())
                    .collect()
            },
            max: 4,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: input.paid().unwrap().applied().count(0) as i32,
            }]))
        }),
    }),
};

fn security_effect(ctx: &Ctx) -> RunResult {
    let play = pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], |card| {
        tamer_with_inherited(&card)
    })?;
    let Some(play) = play else {
        return Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]));
    };
    Ok(Outcome::then_sequence(vec![play], |_, _| {
        Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-096",
    name: "破壊と再生を司るもの",
    card_type: CardType::Option,
    colors: &[Color::Red, Color::Yellow],
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::TEN_WARRIORS],
    color_waiver: Some(waiver),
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
                "[Security] You may play 1 Tamer card with inherited effects from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、進化元効果を持つテイマーカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。此后，此卡牌加入手牌。",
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
                "[Main] 1 of your Digimon or Tamers may digivolve into [Susanoomon] in the hand or trash without paying the cost. Then, by placing up to 4 of your Tamers with different colors as 1 of your [Susanoomon]'s bottom digivolution cards, gain 1 memory for each placed card.",
                "【メイン】自分のデジモン/テイマー1体を手札/トラッシュの「スサノオモン」にコストを支払わずに進化できる。その後、色の異なる自分のテイマー4体までを自分の「スサノオモン」1体の進化元の下に置くことで、置いた1枚ごとに、メモリー+1。",
                "【主要】我方1隻數碼寶貝/馴獸師不需耗費消耗值即可進化成手牌/廢卡區中的「須佐之男獸」。之後，將我方至多4隻顏色不同的馴獸師放置在我方1隻「須佐之男獸」的進化元下面，每放置1張，記憶體+1。",
                "【主要】可以不支付费用将我方1只数码宝贝/驯兽师进化成手牌/废弃区中的“须佐之男兽”。此后，可将我方最多4张颜色不同的驯兽师置于我方1只“须佐之男兽”的进化源最下方，每放置1张，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn is_hybrid(d: &impl CardTraits) -> bool {
        TraitRef::test_exact("ハイブリッド体").matches(d)
    }
    static SUSA: CardDef = CardDef {
        number: "T-SUSA",
        name: "スサノオモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        form: Form::Mega,
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        traits: &[crate::TypeTrait::SHAMAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 7,
            ..DigivolveReq::EMPTY
        }],
        // The BT7-112 shape: onto any Tamer as a Lv.6, by placing 1 [Hybrid] card (10 on the real card).
        digivolve_onto_tamer: &[SpiritEvolution {
            method: TamerEvolutionMethod::Requirement {
                printed_cost_level: 6,
            },
            color: None,

            cost: SpiritCost::PlaceCards {
                count: 1,
                pred: |card| is_hybrid(&card),
            },
            names: &[],
            ..SpiritEvolution::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DIGI: CardDef = CardDef {
        number: "T-DG",
        name: "Digimon6",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[],
        ..CardDef::EMPTY
    };
    static TAMER_RB: CardDef = CardDef {
        number: "T-RB",
        name: "RedBlueTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER_RY: CardDef = CardDef {
        number: "T-RY",
        name: "RedYellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    static TAMER_R: CardDef = CardDef {
        number: "T-RM",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TAMER_B: CardDef = CardDef {
        number: "T-BM",
        name: "BlueTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q6533 / Q1160: a Tamer that digivolves keeps the cards under it as digivolution cards, in
    // their order and with their faces — the stored face-down cards stay face down at the bottom.
    #[test]
    fn a_tamer_digivolving_keeps_its_stored_cards_in_order_and_face_down() {
        let reg = Registry::new(vec![&CARD, &SUSA, &DIGI, &TAMER_R, &TAMER_RY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 6;
        g.next_iid = 30;
        // Listed top to bottom: T-S1 sits just under the Tamer, T-S2 at the very bottom.
        g.players[0].battle.push(
            inst(2, &["T-RM"]).with_facedown_digivolution(vec!["T-S1".into(), "T-S2".into()]),
        );
        g.players[0].battle.push(inst(3, &["T-RY"])); // the Option's yellow colour source (§4-22)
        g.players[0].hand = vec!["BT18-096".into(), "T-SUSA".into()];
        g.players[0].trash = vec!["T-DG".into()];
        g.players[0].deck = vec!["T-BM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        let mut source_chosen = false;
        while r == StepResult::AwaitDecision && guard < 50 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                // The source pick takes the stored-card Tamer; the later "place Tamers under"
                // step is declined so the pile stays readable.
                DecisionKind::ChooseDigimon { .. } if !source_chosen => {
                    source_chosen = true;
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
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
                DecisionKind::ChooseGrouped { locations, .. }
                    if e.decision().unwrap().prompt.processing_label.as_ref()
                        == Some(&DIGIV_SRC_PICK) =>
                {
                    source_chosen = true;
                    let host = locations
                        .iter()
                        .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 2))
                        .unwrap();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, host]),
                    )
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![]),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec![
                "T-S2".to_string(),
                "T-S1".to_string(),
                "T-RM".to_string(),
                "T-SUSA".to_string()
            ],
            "the Tamer digivolved on top of its stored cards, order kept"
        );
        assert_eq!(
            host.face_down_ids(),
            vec!["T-S2".to_string(), "T-S1".to_string()],
            "the stored cards stay face down"
        );
    }

    // Q1686: a Tamer is a legal source when a [Susanoomon] copy's own Tamer line accepts it — the
    // memory is waived, that copy's "by placing" condition is still paid. Q1687: the source is chosen
    // first and stays chosen.
    #[test]
    fn a_tamer_digivolves_through_susanoomons_own_tamer_line() {
        let reg = Registry::new(vec![&CARD, &SUSA, &DIGI, &TAMER_R, &TAMER_RY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-RM"])); // a red Tamer: the spirit line accepts it
        g.players[0].battle.push(inst(3, &["T-RY"])); // red/yellow (§4-22 colour source), also legal
        g.players[0].hand = vec!["BT18-096".into(), "T-SUSA".into()];
        g.players[0].trash = vec!["T-DG".into()]; // the [Hybrid] material the spirit line places
        g.players[0].deck = vec!["T-BM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        let mut source_offered = false;
        while r == StepResult::AwaitDecision && guard < 50 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon {
                    options, min: 0, ..
                } if !source_offered => {
                    assert_eq!(options, vec![2, 3], "both Tamers are offered as sources");
                    source_offered = true;
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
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
                DecisionKind::ChooseGrouped { locations, .. }
                    if e.decision().unwrap().prompt.processing_label.as_ref()
                        == Some(&DIGIV_SRC_PICK) =>
                {
                    assert_eq!(
                        locations
                            .iter()
                            .flatten()
                            .map(|loc| loc.iid)
                            .collect::<Vec<_>>(),
                        vec![2, 3]
                    );
                    source_offered = true;
                    let host = locations
                        .iter()
                        .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 2))
                        .unwrap();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, host]),
                    )
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![]),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert!(source_offered);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-SUSA"),
            "the Tamer digivolved into Susanoomon"
        );
        assert!(
            c.players[0].deck.first().is_some_and(|x| x == "T-DG"),
            "the spirit line's material went to the deck bottom"
        );
        assert_eq!(c.memory, 6 - 6, "no memory paid for the digivolution");
    }

    // Without a legal path (no copy's line accepts it) a battle card is not offered as the source.
    #[test]
    fn a_source_no_copy_can_digivolve_from_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &SUSA, &DIGI, &TAMER_R, &TAMER_B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-DG"])); // red Lv.6: the printed line accepts it
        g.players[0].battle.push(inst(2, &["T-RM"])); // a Tamer with no [Hybrid] material to place
        g.players[0].battle.push(inst(3, &["T-BM"]));
        g.players[0].hand = vec!["BT18-096".into(), "T-SUSA".into()];
        g.players[0].deck = vec!["T-BM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        let mut checked = false;
        while r == StepResult::AwaitDecision && guard < 50 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon {
                    options, min: 0, ..
                } if !checked => {
                    assert_eq!(options, vec![1], "only the Digimon with an accepting line");
                    checked = true;
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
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
                DecisionKind::ChooseGrouped { locations, .. }
                    if e.decision().unwrap().prompt.processing_label.as_ref()
                        == Some(&DIGIV_SRC_PICK) =>
                {
                    assert_eq!(
                        locations
                            .iter()
                            .flatten()
                            .map(|loc| loc.iid)
                            .collect::<Vec<_>>(),
                        vec![1]
                    );
                    checked = true;
                    let host = locations
                        .iter()
                        .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 1))
                        .unwrap();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, host]),
                    )
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![]),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert!(checked);
    }

    // [Main]: digivolve a battle Digimon into Susanoomon (free), then place 2 different-colour Tamers
    // under it (Q3048 red/blue + red/yellow), gaining 2 memory.
    #[test]
    fn digivolves_into_susanoomon_then_places_two_tamers() {
        let reg = Registry::new(vec![&CARD, &SUSA, &DIGI, &TAMER_RB, &TAMER_RY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-DG"])); // the Lv.6 digivolve source
        g.players[0].battle.push(inst(2, &["T-RB"])); // red/blue Tamer
        g.players[0].battle.push(inst(3, &["T-RY"])); // red/yellow Tamer (different colour-set)
        g.players[0].hand = vec!["BT18-096".into(), "T-SUSA".into()];
        g.players[0].deck = vec!["T-DG".into()];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        let mut place_picks = 0;
        while r == StepResult::AwaitDecision && guard < 50 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                } // accept the digivolve gate
                // Optional placement picks follow the mandatory digivolution-source pick.
                DecisionKind::ChooseDigimon { .. }
                    if e.decision().unwrap().prompt.label.as_ref() == Some(&DIGIV_SRC_PICK) =>
                {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon {
                    min: 0, options, ..
                } => {
                    assert_eq!(
                        e.game().players[0].battle[0]
                            .stack()
                            .last()
                            .map(String::as_str),
                        Some(SUSA.number)
                    );
                    assert!(e.game().players[0].deck.is_empty());
                    assert_eq!(e.game().players[0].hand, vec![DIGI.number.to_string()]);
                    place_picks += 1;
                    if place_picks <= 2 {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(options.into_iter().take(1).collect()),
                        )
                    } else {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![]),
                        )
                    }
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                } // source = iid 1
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseGrouped { locations, .. }
                    if e.decision().unwrap().prompt.processing_label.as_ref()
                        == Some(&DIGIV_SRC_PICK) =>
                {
                    let host = locations
                        .iter()
                        .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 1))
                        .unwrap();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, host]),
                    )
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let selected = (min..=constraints.eligible.len())
                        .rev()
                        .find_map(|count| constraints.complete_selection(&[], count))
                        .unwrap();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(selected),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-SUSA"),
            "the source digivolved into Susanoomon for free"
        );
        // Both Tamers placed under → they left the field as instances.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "red/blue Tamer placed under"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "red/yellow Tamer placed under"
        );
        // mem_before(6) − Option play cost(6) + 1 memory per placed Tamer(2) = 2.
        assert_eq!(
            c.memory,
            mem_before - 6 + 2,
            "+1 memory per placed Tamer (2 placed)"
        );
    }

    // §15-10 「「スサノオモン」1枚」 — WHICH [Susanoomon] is the controller's choice. Several
    // printings share the name and their boxes differ, so every copy in either zone is offered;
    // taking the first index in each zone silently decides for the player.
    #[test]
    fn every_susanoomon_copy_is_offered_not_just_the_first() {
        static SUSA2: CardDef = CardDef {
            number: "T-SUSA2",
            name: "スサノオモン",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            form: Form::Mega,
            level: CardNumber::new(7),
            dp: CardNumber::new(16000),
            play_cost: CardNumber::new(15),
            traits: &[crate::TypeTrait::SHAMAN],
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(6),
                cost: 7,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SUSA, &SUSA2, &DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-DG"]));
        // Both copies sit in hand, the second one behind the first.
        g.players[0].hand = vec!["BT18-096".into(), "T-SUSA".into(), "T-SUSA2".into()];
        g.players[0].deck = vec!["T-DG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut offered: Vec<CardId> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 50 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. }
                    if e.decision().unwrap().prompt.label.as_ref() == Some(&DIGIV_SRC_PICK) =>
                {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon {
                    min: 0, options, ..
                } => crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Iids(options.into_iter().take(0).collect()),
                ),
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    offered = options.clone();
                    // Take the SECOND copy — unreachable while the card scans by position.
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![1]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseGrouped {
                    options, locations, ..
                } if e.decision().unwrap().prompt.processing_label.as_ref()
                    == Some(&DIGIV_SRC_PICK) =>
                {
                    offered = options
                        .iter()
                        .zip(&locations)
                        .filter_map(|(card, loc)| loc.is_none().then_some(card.clone()))
                        .collect();
                    let host = locations
                        .iter()
                        .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 1))
                        .unwrap();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![1, host]),
                    )
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![]),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(
            offered,
            vec!["T-SUSA".to_string(), "T-SUSA2".to_string()],
            "both same-named copies are candidates"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-SUSA2"),
            "the copy the player chose is the one it digivolved into"
        );
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    /// Drive `[Main]`: accept the digivolve gate, source = iid 1, then answer every "place" window
    /// by picking option 0 — the loop ends when the criterion offers no candidate, so the number
    /// of placed Tamers IS the criterion under test.
    fn drive_main_place_all(reg: &Registry, g: Game) -> Game {
        let mut e = Engine::new(g, reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 50 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                // The placement windows are optional instance picks; the digivolve-source
                // pick is the `min: 1` one.
                DecisionKind::ChooseDigimon {
                    min: 0, options, ..
                } => crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Iids(options.into_iter().take(1).collect()),
                ),
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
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
                DecisionKind::ChooseGrouped { locations, .. }
                    if e.decision().unwrap().prompt.processing_label.as_ref()
                        == Some(&DIGIV_SRC_PICK) =>
                {
                    let host = locations
                        .iter()
                        .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 1))
                        .unwrap();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, host]),
                    )
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let selected = (min..=constraints.eligible.len())
                        .rev()
                        .find_map(|count| constraints.complete_selection(&[], count))
                        .unwrap();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(selected),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        e.committed().clone()
    }

    // Q6099/Q6113: two Tamers with IDENTICAL red/blue colour-sets ARE "different colors" — one
    // references red, the other blue. The old set-equality exclusion had no ruling behind it
    // (Q3048 only ruled the differing-sets side legal).
    #[test]
    fn places_two_identical_color_set_tamers() {
        let reg = Registry::new(vec![&CARD, &SUSA, &DIGI, &TAMER_RB]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DG"]));
        g.players[0].battle.push(inst(2, &["T-RB"]));
        g.players[0].battle.push(inst(3, &["T-RB"]));
        g.players[0].hand = vec!["BT18-096".into(), "T-SUSA".into()];
        g.players[0].deck = vec!["T-DG".into()];
        let mem_before = g.memory;
        let c = drive_main_place_all(&reg, g);
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2 || i.iid == 3),
            "both identical red/blue Tamers placed under"
        );
        assert_eq!(
            c.memory,
            mem_before - 6 + 2,
            "+1 memory per placed Tamer (2 placed)"
        );
    }

    // The shape, not just the numbers: the placements are step 1 and the memory is decided in the
    // continuation, on what really went. "up to 4 … 1 memory for each placed card" scales with the
    // result, so this is a `Then` reading `Applied` and never a batch that pays memory for a
    // placement the board refused.
    #[test]
    fn the_memory_is_decided_after_the_placements_not_beside_them() {
        let reg = Registry::new(vec![&CARD, &SUSA, &DIGI, &TAMER_RB]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-SUSA"])); // an existing [Susanoomon] host
        g.players[0].battle.push(inst(2, &["T-RB"]));
        g.players[0].hand = vec!["BT18-096".into()];
        // No [Susanoomon] in hand or trash, so step 1 offers no digivolve: the placements are the
        // whole first step.
        let answers = [Answer::Indices(vec![0, 1])]; // red/blue Tamer and existing host
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("BT18-096".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost: ops, .. }) = CARD
            .effects[0]
            .test_run(&ctx.test_activation())
            .expect("no pause")
        else {
            panic!("the placements gate the memory");
        };
        assert!(
            ops.iter().all(|o| matches!(
                o,
                crate::OpData::Simultaneous(crate::SimultaneousData::PlaceUnder { .. })
            )),
            "step 1 is placements only — no memory rides with them: {ops:?}"
        );
    }

    // The group bound: three identical red/blue duals can never all reference distinct colours
    // (the palette is only red+blue), so the third window offers no candidate — exactly 2 place.
    #[test]
    fn three_identical_duals_place_only_two() {
        let reg = Registry::new(vec![&CARD, &SUSA, &DIGI, &TAMER_RB]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DG"]));
        g.players[0].battle.push(inst(2, &["T-RB"]));
        g.players[0].battle.push(inst(3, &["T-RB"]));
        g.players[0].battle.push(inst(4, &["T-RB"]));
        g.players[0].hand = vec!["BT18-096".into(), "T-SUSA".into()];
        g.players[0].deck = vec!["T-DG".into()];
        let mem_before = g.memory;
        let c = drive_main_place_all(&reg, g);
        let remaining: Vec<crate::Iid> = c.players[0]
            .battle
            .iter()
            .filter(|i| (2..=4).contains(&i.iid))
            .map(|i| i.iid)
            .collect();
        assert_eq!(
            remaining.len(),
            1,
            "exactly one red/blue Tamer stays: {remaining:?}"
        );
        assert_eq!(
            c.memory,
            mem_before - 6 + 2,
            "+1 memory per placed Tamer (2 placed)"
        );
    }

    // Q5003–Q5005 model: after mono-red and mono-blue are chosen, a red/blue dual has no colour
    // left to reference — the trio {red},{blue},{red/blue} is NOT "different colors".
    #[test]
    fn mono_pair_exhausts_shared_dual() {
        let reg = Registry::new(vec![&CARD, &SUSA, &DIGI, &TAMER_R, &TAMER_B, &TAMER_RB]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DG"]));
        g.players[0].battle.push(inst(2, &["T-RM"])); // mono red — picked 1st
        g.players[0].battle.push(inst(3, &["T-BM"])); // mono blue — picked 2nd
        g.players[0].battle.push(inst(4, &["T-RB"])); // red/blue — then has no colour left
        g.players[0].hand = vec!["BT18-096".into(), "T-SUSA".into()];
        g.players[0].deck = vec!["T-DG".into()];
        let mem_before = g.memory;
        let c = drive_main_place_all(&reg, g);
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 4),
            "the red/blue dual stayed on the field"
        );
        assert_eq!(
            c.memory,
            mem_before - 6 + 2,
            "+1 memory per placed Tamer (2 placed)"
        );
    }

    // §4-25 "different colors" reads each Tamer's CURRENT colours. Two
    // printed mono-red Tamers, one of which an effect also made blue (§2-2 gained colour, Q1728),
    // can both be placed — red and blue references. (The printed read saw two mono-reds and
    // placed only one.)
    #[test]
    fn a_tamer_recoloured_by_effect_references_its_gained_colour() {
        let reg = Registry::new(vec![&CARD, &SUSA, &DIGI, &TAMER_R]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DG"]));
        g.players[0].battle.push(inst(2, &["T-RM"])); // mono red — picked 1st (references red)
        let mut dual = inst(3, &["T-RM"]); // printed mono red …
        dual.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        )); // … red/blue NOW
        g.players[0].battle.push(dual);
        g.players[0].hand = vec!["BT18-096".into(), "T-SUSA".into()];
        g.players[0].deck = vec!["T-DG".into()];
        let mem_before = g.memory;
        let c = drive_main_place_all(&reg, g);
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2 || i.iid == 3),
            "both Tamers placed: the second references its gained blue"
        );
        assert_eq!(
            c.memory,
            mem_before - 6 + 2,
            "+1 memory per placed Tamer (2 placed)"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // effect[1] [Security]: no Tamer-with-inherited to play → declines the optional part, then
    // unconditionally adds this card to the hand.
    #[test]
    fn security_adds_to_hand_with_no_tamer_to_play() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT18-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT18-096"),
            "the card was added to hand"
        );
    }

    #[test]
    fn security_returns_itself_after_accepting_or_declining_a_real_tamer() {
        static TAMER: CardDef = CardDef {
            number: "T-INHERITED",
            name: "Inherited Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        for accept in [false, true] {
            let reg = Registry::new(vec![&CARD, &ATTACKER, &TAMER]);
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = -3;
            g.next_iid = 50;
            g.players[1].battle.push(inst(1, &[ATTACKER.number]));
            g.players[0].security = vec![CARD.number.into()];
            g.players[0].hand = vec![TAMER.number.into()];
            let mut e = Engine::new(g, &reg);
            let mut r = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            let mut saw_gate = false;
            for _ in 0..10 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e
                    .decision()
                    .expect("question")
                    .kind
                    .selection_kind()
                    .clone()
                {
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        saw_gate = true;
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Indices(if accept { vec![0] } else { vec![] }),
                        )
                    }
                    DecisionKind::ChooseCards { .. } => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Indices(vec![0]),
                        )
                    }
                    other => panic!("unexpected question: {other:?}"),
                };
            }
            assert!(saw_gate);
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert!(c.players[0].hand.iter().any(|x| x == CARD.number));
            assert_eq!(c.players[0].battle.len(), usize::from(accept));
            assert_eq!(
                c.players[0]
                    .hand
                    .iter()
                    .filter(|x| *x == TAMER.number)
                    .count(),
                usize::from(!accept)
            );
            assert!(c.players[0].trash.is_empty());
        }
    }

    #[test]
    fn colour_waiver_when_hybrid_digimon() {
        let reg = Registry::new(vec![&CARD, &SUSA, &DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-DG"])); // a [Hybrid] Digimon
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, 0, 0);
        assert!(
            waiver(&pctx),
            "colour requirements waived with a [Hybrid] Digimon"
        );
    }
    #[test]
    fn declined_or_failed_digivolution_can_choose_an_existing_host() {
        for attempt in [false, true] {
            let reg = Registry::new(vec![&CARD, &SUSA, &DIGI, &TAMER_RB]);
            let mut g = base_game();
            g.players[0].battle = vec![
                inst(1, &[SUSA.number]),
                inst(2, &[SUSA.number]),
                inst(3, &[TAMER_RB.number]),
                inst(4, &[DIGI.number]),
            ];
            g.players[0].battle[3].buffs_mut().push(Buff::rule(
                BuffKind::Restrict(Restriction::Digivolve),
                crate::DurationData::Permanent,
            ));
            g.players[0].hand = vec![CARD.number.into(), SUSA.number.into()];
            g.players[0].deck = vec![DIGI.number.into()];
            let mut e = Engine::new(g, &reg);
            let mut r = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
            );
            let mut saw_host = false;
            for _ in 0..20 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Bool(attempt),
                        )
                    }
                    DecisionKind::ChooseDigimon { .. }
                        if d.prompt.label.as_ref() == Some(&DIGIV_SRC_PICK) =>
                    {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![4]),
                        )
                    }
                    DecisionKind::ChooseDigimon { options, .. }
                        if d.prompt.label.as_ref() == Some(&HOST_PICK) =>
                    {
                        assert_eq!(options, vec![1, 2]);
                        saw_host = true;
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![2]),
                        )
                    }
                    DecisionKind::ChooseDigimon { .. }
                        if d.prompt.label.as_ref() == Some(&PLACE_PICK) =>
                    {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![3]),
                        )
                    }
                    // The §15-10 choice of WHICH [Susanoomon] — one copy here, still confirmed.
                    DecisionKind::ChooseCards { ref options, .. }
                        if d.prompt.label.as_ref() == Some(&SUSA_ZONE_PICK) =>
                    {
                        assert_eq!(options, &vec![SUSA.number.to_string()]);
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Indices(vec![0]),
                        )
                    }
                    DecisionKind::ChooseGrouped { locations, .. } => {
                        let answer = if attempt {
                            let host = locations
                                .iter()
                                .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 4))
                                .unwrap();
                            Answer::Indices(vec![0, host])
                        } else {
                            Answer::Bool(false)
                        };
                        crate::cards::common::resume_with_placement_order(&mut e, answer)
                    }
                    DecisionKind::ChooseMaterials { locations, .. } => {
                        assert_eq!(
                            locations
                                .iter()
                                .skip(1)
                                .map(|loc| loc.as_ref().unwrap().iid)
                                .collect::<Vec<_>>(),
                            vec![1, 2]
                        );
                        saw_host = true;
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Indices(vec![0, 2]),
                        )
                    }
                    other => panic!("unexpected question: {other:?}"),
                };
            }
            assert!(saw_host);
            assert_eq!(r, StepResult::Idle);
            assert_eq!(e.game().memory, 1);
            assert_eq!(e.game().players[0].hand, vec![SUSA.number.to_string()]);
            assert_eq!(e.game().players[0].deck.len(), 1);
            assert_eq!(
                e.game().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .stack(),
                &[SUSA.number.to_string()]
            );
            assert_eq!(
                e.game().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap()
                    .stack(),
                &[TAMER_RB.number.to_string(), SUSA.number.to_string()]
            );
        }
    }
}
