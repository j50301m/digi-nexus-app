//! EX6-074 Mirei Mikagura（御神楽ミレイ） — Tamer / Purple·Yellow / play cost 4.
//! [Effect]
//!   [Your Turn] When one of your [Holy Beast], [Archangel] or [Fallen Angel] trait Digimon is played,
//!     by suspending this Tamer, gain 1 memory. Then, 1 of your Digimon may digivolve into [Angewomon]
//!     or [LadyDevimon] in the trash with the digivolution cost reduced by 1.
//!   [End of Your Turn] [Once Per Turn] 2 of your Digimon may DNA digivolve into a Digimon card in the
//!     hand.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q3811 — the [Your Turn] trash-digivolve does NOT ignore digivolution requirements (only the
//!   cost is reduced). Q3813/Q3814 — the [End of Your Turn] DNA digivolve does NOT ignore the
//!   [DNA Digivolution] requirements (must be a DNA-capable hand card, using the specified Digimon).

use crate::card_query::catalog::ex6_074 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_074::SUSPEND_GATE;

use crate::decision::prompt::catalog::ex6_074::DNA_GATE;
use crate::decision::prompt::catalog::ex6_074::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::ex6_074::SOURCE_PICK;
use crate::decision::prompt::catalog::ex6_074::TARGET_PICK;

/// The [Your Turn] play trigger trait: a Digimon with [Holy Beast]/[Archangel]/[Fallen Angel].
fn holybeast_archangel_fallenangel(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex6_074::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex6_074::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::ex6_074::TRAIT_EXACT_3.matches(&d)
}

/// A trash digivolve-INTO target: a Digimon card named [Angewomon] or [LadyDevimon].
fn angewomon_or_ladydevimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_ANGEWOMON.matches(&d) || query::NAME_EXACT_LADYDEVIMON.matches(&d))
}

/// `[Your Turn]` `When::WhenPlayed`: when one of your [Holy Beast]/[Archangel]/[Fallen Angel] Digimon
/// is played, by suspending this Tamer, gain 1 memory; then optionally digivolve 1 of your Digimon
/// into a trash [Angewomon]/[LadyDevimon], cost -1.
fn on_play_suspend_then_digivolve_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "one of YOUR Digimon"
        }
        if !top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| holybeast_archangel_fallenangel(&d))
        {
            return false;
        }
        true
    })
}

const ON_PLAY_SUSPEND_THEN_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // "by suspending this Tamer" — payable only while unsuspended.
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::then_sequence(
                vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }],
                move |ctx, _applied| then_digivolve_from_trash(ctx),
            ))
        }),
    }),
};

/// The trash slots holding an [Angewomon]/[LadyDevimon] card `source` can digivolve into.
fn trash_candidates(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::ex6_074::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &angewomon_or_ladydevimon,
    )
}

fn then_digivolve_from_trash(ctx: &Ctx) -> RunResult {
    let sources: Vec<Iid> = ctx.all_digimons(Filter::your_digimon());
    let src_cands: Vec<Iid> = sources
        .into_iter()
        .filter(|src| !trash_candidates(ctx, src.clone()).is_empty())
        .collect();
    if src_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(source) = ctx
        .pick_from_iids_prompt(src_cands, 0, 1, &SOURCE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let cands = trash_candidates(ctx, source.clone());
    let opts: Vec<CardId> = cands
        .iter()
        .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
        .collect();
    let Some(&trash_index) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
        .first()
        .and_then(|&j| cands.get(j))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
        controller: ctx.controller,
        target: source,
        trash_index,
        payment: Payment::PrintedCost { discount: 1 },
        requirements: crate::effect_evolution::catalog::ex6_074::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

/// `[End of Your Turn][Once Per Turn]`: 2 of your Digimon MAY DNA digivolve into a hand Digimon card.
/// Both DNA materials are your Digimon (the Tamer is not a material — do NOT reuse the host-as-source
/// `end_of_turn_granted_dna`).
fn end_of_turn_two_digimon_dna(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let yours = ctx.all_digimons(Filter::your_digimon());
    if yours.len() < 2 {
        return Ok(Outcome::Nothing); // need 2 materials
    }
    // DNA-capable hand Digimon cards.
    let dna_cands: Vec<(usize, CardId)> = ctx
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
    if dna_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // The engine re-validates the pair against the card's DnaReq (Q3813/Q3814 reqs enforced).
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: dna_cands,
            },
            DnaSourceSlots::pool(yours),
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
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-074",
    name: "御神楽ミレイ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Yellow],
    play_cost: CardNumber::new(4),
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
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 2 of your Digimon may DNA digivolve into a Digimon card in the hand.",
                "【自分のターン終了時】[ターンに1回]自分のデジモン2体で手札のデジモンカードにジョグレス進化できる。",
                "【我方回合結束時】［每回合1次］可將我方2隻數碼寶貝合體進化成手牌中的數碼寶貝卡。",
                "【我方的回合结束时】[每回合1次]可以将我方的2只数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your [Holy Beast], [Archangel] or [Fallen Angel] trait Digimon is played, by suspending this Tamer, gain 1 memory. Then, 1 of your Digimon may digivolve into [Angewomon] or [LadyDevimon] in the trash with the digivolution cost reduced by 1.",
                "【自分のターン】特徴に「聖獣型」/「大天使型」/「堕天使型」を持つ自分のデジモンが登場したとき、このテイマーをレストさせることで、メモリー+1。その後、自分のデジモン1体をトラッシュの「エンジェウーモン」/「レディーデビモン」に支払う進化コスト-1で進化できる。",
                "【我方回合】我方擁有「聖獸型」/「大天使型」/「墮天使型」特徵的數碼寶貝登場時，使此馴獸師休息，記憶體+1。之後，我方1隻數碼寶貝可以耗費進化消耗值-1進化成廢卡區中的「天女獸」/「女惡魔獸」。",
                "【我方的回合】当我方拥有“圣兽型”/“大天使型”/“堕天使型”特征的数码宝贝登场时，可将此驯兽师转换为休息状态，并使内存值+1。此后，可以将我方1只数码宝贝以需支付的进化费用-1进化成废弃区中的“天女兽”/“女恶魔兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    on_play_suspend_then_digivolve_trigger,
                )),
                stages: &ON_PLAY_SUSPEND_THEN_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_two_digimon_dna(ctx),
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

    // An [Archangel] Digimon played from hand — triggers box0.
    static ARCHANGEL: CardDef = CardDef {
        number: "T-ARCH",
        name: "Archangelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ARCHANGEL],
        ..CardDef::EMPTY
    };
    // A trash [Angewomon] Lv.5 target (accepts a yellow Lv.4 source, cost 3).
    static ANGEWOMON: CardDef = CardDef {
        number: "T-ANGE",
        name: "エンジェウーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ARCHANGEL],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // DNA fixtures: two Lv.4 sources (yellow + purple) → a Lv.5 DNA hand card.
    static YEL4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PUR4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DNA5: CardDef = CardDef {
        number: "T-DNA5",
        name: "Dna5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // box0: playing an [Archangel] Digimon → suspend the Tamer, gain 1 memory, then digivolve a
    // Digimon (iid 2, yellow Lv.4) into the trash [Angewomon] at line cost 3 − 1 = 2.
    #[test]
    fn box0_play_suspends_gains_and_trash_digivolves() {
        let reg = Registry::new(vec![&CARD, &ARCHANGEL, &ANGEWOMON, &YEL4, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-074"], false)); // Mirei (Tamer)
        g.players[0].battle.push(inst(2, &["T-Y4"], false)); // the digivolve source (yellow Lv.4)
        g.players[0].hand = vec!["T-ARCH".into()]; // the [Archangel] to play (triggers box0)
        g.players[0].trash = vec!["T-ANGE".into()]; // trash [Angewomon] target
        g.players[0].deck = vec!["T-PLN".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&2) {
                        2
                    } else {
                        options.first().copied().unwrap_or(0)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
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
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Mirei was suspended (the +memory cost)"
        );
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-ANGE"),
            "digivolved into trash [Angewomon]"
        );
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-ANGE"),
            "the target left the trash"
        );
    }

    #[test]
    fn declining_then_keeps_the_memory_gain_and_suspend() {
        let reg = Registry::new(vec![&CARD, &ARCHANGEL, &ANGEWOMON, &YEL4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-074"], false));
        g.players[0].battle.push(inst(2, &["T-Y4"], false));
        g.players[0].hand = vec!["T-ARCH".into()];
        g.players[0].trash = vec!["T-ANGE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. }
                    if d.prompt.label.as_ref() == Some(&SOURCE_PICK) =>
                {
                    saw_gate = true;
                    assert_eq!(
                        crate::memory_from(e.game(), 0),
                        6,
                        "the gate sees the paid play and gain"
                    );
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate && guard < 20, "the post-gain choice was reached");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended)
        );
        assert_eq!(
            c.memory, 6,
            "the paid suspend still gains memory after the play cost"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1)
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-ANGE".to_string())
        );
    }

    // box0 negative: playing a non-matching Digimon offers nothing.
    #[test]
    fn box0_non_matching_play_no_trigger() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-074"], false));
        g.players[0].hand = vec!["T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("a non-matching play must not offer the suspend gate")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Mirei stays unsuspended — no trigger"
        );
    }

    // box1 [End of Your Turn][OPT]: 2 of your Digimon DNA digivolve into a hand DNA card. Revert-proof:
    // the Tamer is NOT a source — the two merged sources are iid 2 and iid 3 (Digimon), not the Tamer.
    #[test]
    fn box1_end_of_turn_two_digimon_dna() {
        let reg = Registry::new(vec![&CARD, &YEL4, &PUR4, &DNA5, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0; // your turn; EndOfTurn fires when AdvancePhase leaves Phase::Main
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0; // §6-6-4: turn end postponed (stays p0) so the DNA result is observable
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-074"], false)); // Mirei (Tamer)
        g.players[0].battle.push(inst(2, &["T-Y4"], false)); // DNA material 1 (yellow Lv.4)
        g.players[0].battle.push(inst(3, &["T-P4"], false)); // DNA material 2 (purple Lv.4)
        g.players[0].hand = vec!["T-DNA5".into()]; // the DNA target
        g.players[0].deck = vec!["T-PLN".into(); 3]; // §8-2-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The one DNA window: the hand DNA card + the two Digimon (never the Tamer —
                // it is not in the source pool at all).
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-DNA5",
                    &["T-Y4", "T-P4"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The DNA hand card is on a merged 2-source stack fusing iid 2 + iid 3 (NOT the Tamer).
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNA5"));
        assert!(
            dna.is_some_and(|i| i.stack().len() == 3
                && i.stack().iter().any(|s| s == "T-Y4")
                && i.stack().iter().any(|s| s == "T-P4")),
            "T-DNA5 sits on a merged stack of the two Digimon materials (Tamer not a source)"
        );
        // Mirei stays an intact Tamer (never consumed as a DNA material).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack() == vec!["EX6-074".to_string()]),
            "Mirei the Tamer is untouched — not a DNA material"
        );
    }

    // [Security]: a checked Mirei enters the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-ATK"], false));
        g.players[0].security = vec![SecCard::down("EX6-074".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["EX6-074".to_string()]),
            "Mirei entered the field as a Tamer from security"
        );
    }
}
