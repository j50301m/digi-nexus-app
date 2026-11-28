//! BT12-092 Marcus Damon（大門大） — Tamer / Yellow,Red / play 4
//! Traits: (none)
//! [Effect]
//!   [Start of Your Main Phase] If you have a Digimon with [Agumon] or [Greymon] in its name in
//!     play, by paying 1 memory, for the turn, this Tamer is also treated as a 3000 DP Digimon that
//!     can't digivolve.
//!   [Your Turn] When this Tamer becomes suspended, 1 of your Digimon may digivolve into a yellow
//!     card with [Greymon] in its name in your hand without paying the cost.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//!
//! References: Q2227, Q2228, Q2229, Q2230.

use crate::card_query::catalog::bt12_092 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_092::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt12_092::DIGIVOLVE_SOURCE;
use crate::decision::prompt::catalog::bt12_092::DIGIVOLVE_TARGET;
use crate::decision::prompt::catalog::bt12_092::TREAT_GATE;

/// "a Digimon with [Agumon] or [Greymon] in its name in play" — the controller's field Digimon.
fn controls_agumon_or_greymon(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            ctx.matches_name(&iid, &query::NAME_CONTAINS_AGUMON)
                || ctx.matches_name(&iid, &query::PRINTED_1)
        })
}

const START_MAIN_TREAT_AS_DIGIMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_) = ctx.self_iid.clone() else {
            return false;
        };
        if !controls_agumon_or_greymon(ctx) {
            return false; // "If you have a Digimon with [Agumon]/[Greymon] in name"
        }
        // "by paying 1 memory" — the cost is the player's choice (labeled yes/no gate).

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TREAT_GATE),
        payment: CostPlan::One(CostPart::PayMemory { amount: 1 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::TreatTamerAsDigimon {
                iid: me,
                dp: 3000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

/// The hand slots `source` may digivolve into — the engine's own enumeration, narrowed to the
/// "yellow card with [Greymon] in its name" this effect prints.
fn eligible_hand_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt12_092::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_colors().contains(&Color::Yellow)
                && query::PRINTED_1.matches(&d)
        },
    )
}

fn when_suspended_digivolve_greymon(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "when THIS Tamer becomes suspended" — self-scoped.
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    let sources = ctx.all_digimons(Filter::your_digimon());
    // Every hand slot some source could reach — the union of the engine's own enumerations.
    let mut hand_cands: Vec<usize> = Vec::new();
    for s in &sources {
        for i in eligible_hand_slots(ctx, s.clone()) {
            if !hand_cands.contains(&i) {
                hand_cands.push(i);
            }
        }
    }
    hand_cands.sort_unstable();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let pairs: Vec<_> = hand_cands
            .iter()
            .flat_map(|&hand_index| {
                sources
                    .iter()
                    .filter(move |&source| {
                        eligible_hand_slots(ctx, source.clone()).contains(&hand_index)
                    })
                    .cloned()
                    .map(move |source| (hand_index, source))
            })
            .collect();
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &DIGIVOLVE_TARGET,
            &DIGIVOLVE_SOURCE,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: source,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt12_092::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-092",
    name: "大門大",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow, Color::Red],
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
                "[Start of Your Main Phase] If you have a Digimon with [Agumon] or [Greymon] in its name in play, by paying 1 memory, for the turn, this Tamer is also treated as a 3000 DP Digimon that can't digivolve.",
                "【自分のメインフェイズ開始時】名称に「アグモン」か「グレイモン」を含む自分のデジモンがいるとき、1コスト支払うことで、このターンの間、このテイマーはデジモン・DP3000としても扱い、進化できない。",
                "【我方主要階段開始時】場上存在我方名稱包含「亞古獸」或「暴龍獸」的數碼寶貝時，耗費1消耗值，在這個回合，此馴獸師即可視為數碼寶貝・DP3000，無法進化。",
                "【我方的主要阶段开始时】当我方场上存在名称中包含“亚古兽”或“暴龙兽”的数码宝贝时，可支付1费用，本回合中，此驯兽师也视为数码宝贝·DP3000，无法进化。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Tamer becomes suspended, 1 of your Digimon may digivolve into a yellow card with [Greymon] in its name in your hand without paying the cost.",
                "【自分のターン】このテイマーがレストしたとき、自分のデジモン1体を手札の名称に「グレイモン」を含む黄のカードにコストを支払わずに進化できる。",
                "【我方回合】此馴獸師休息時，我方1隻數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「暴龍獸」的黃色卡片。",
                "【我方的回合】当此驯兽师转换为休息状态时，可以不支付费用将我方1只数码宝贝进化成手牌中的名称中包含“暴龙兽”的黄色卡牌。",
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
                stages: &START_MAIN_TREAT_AS_DIGIMON_STAGES,
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_suspended_digivolve_greymon(ctx),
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

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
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
    // Drives Q2230 through the real op: −3000 onto the treated Tamer (iid 1), hardcoded so the
    // script stays about the DP question.
    static DP_MINUS_3000: CardDef = CardDef {
        number: "T-DPMOD",
        name: "Dpmodmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: _ctx.game.test_reference(1),
                            delta: -3000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main]: with an Agumon in play, pay 1 memory → the Tamer is a 3000-DP Digimon.
    #[test]
    fn start_main_treats_tamer_as_digimon() {
        let reg = Registry::new(vec![&CARD, &AGUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-092"]));
        g.players[0].battle.push(on_field(2, &["T-AGU"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay 1 memory
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            3000,
            "the Tamer is a 3000-DP Digimon"
        );
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Digivolve)),
            "treated Tamer can't digivolve"
        );
        assert_eq!(crate::memory_from(c, 0), 4, "paid 1 memory");
        // The player view must SURFACE that live DP on the Tamer so the player can
        // see it can attack (the view used to gate DP to a printed-DP top, so a treated Tamer
        // showed no DP badge). Reverting the view gate makes this `None`.
        let view = crate::player_view(c, 0, &reg).expect("board query settles");
        let tamer = view.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the treated Tamer is in the viewer's battle row");
        assert_eq!(
            tamer.effective_dp,
            Some(3000),
            "the treated Tamer's live DP is in the view"
        );
    }

    // Q2230: "If a Tamer is also treated as a Digimon and another effect makes its DP 0, is it
    // deleted at the rule check? Yes." Both halves of that sentence go through the same predicate:
    // `Op::ModifyDp` has to accept a card whose DP comes only from the treat-as grant, and §17-1-3-1
    // has to see it as a Digimon that HAS DP. Reading the printed `dp` field on either side makes
    // this ruling unreachable — the Tamer prints none, so the reduction is dropped and it never
    // reaches 0. BT22-007 covers the Digi-Egg half of the same predicate; this is the Tamer half.
    // REVERT-PROOF: gate `Op::ModifyDp` on the printed `dp` field and the Tamer survives at 3000.
    #[test]
    fn a_treated_tamer_reduced_to_zero_is_deleted() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &DP_MINUS_3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-092"]));
        g.players[0].battle.push(on_field(2, &["T-AGU"]));
        g.players[0].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        g.players[0].hand = vec!["T-DPMOD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the treated Tamer was reduced to 0 DP and deleted"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT12-092".to_string()),
            "and it went to the trash"
        );
    }

    // Condition unmet (no Agumon/Greymon in play) → not offered.
    #[test]
    fn start_main_skipped_without_agumon_or_greymon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-092"]));
        g.players[0].battle.push(on_field(2, &["T-PLN"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        assert_eq!(r, StepResult::Idle, "no Agumon/Greymon → no offer");
        assert_eq!(e.committed().memory, 5, "no memory paid");
    }

    // A helper whose [Main] suspends the Tamer at iid 1 (an Op::Suspend → fires WhenSuspended). Uses
    // a fixed iid so it can target the Tamer (not a Digimon-filtered pick).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [Your Turn] when this Tamer becomes suspended → a friendly Digimon digivolves into a yellow
    // [Greymon] in hand for free.
    #[test]
    fn suspended_tamer_digivolves_greymon_free() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &GREYMON, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-092"])); // the Tamer (target of the suspend)
        g.players[0].battle.push(on_field(2, &["T-AGU"])); // a Lv.3 Agumon source
        g.players[0].battle.push(on_field(3, &["T-SUS"])); // the Susmon helper
        g.players[0].hand = vec!["T-GREY".into()];
        g.players[0].deck = vec!["T-AGU".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 }); // Susmon suspends the Tamer (iid 1)
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // digivolve source
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the digivolve
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Greymon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Agumon source");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-GREY"),
            "digivolved into the yellow Greymon"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5,
            "the digivolve was free (no memory paid)"
        );
    }

    /// A [Greymon]-name printing whose only line wants a yellow Lv.5 — no Lv.3 on these boards
    /// meets it.
    static GREYMON_LV5_LINE: CardDef = CardDef {
        number: "T-GREY5",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements". With no
    // Lv.3 the hand card's Lv.5 line accepts there is nothing to ask about — no gate.
    #[test]
    fn no_source_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &GREYMON_LV5_LINE, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-092"]));
        g.players[0].battle.push(on_field(2, &["T-PLN"])); // blue Lv.3 — the yellow line refuses it
        g.players[0].battle.push(on_field(3, &["T-SUS"]));
        g.players[0].hand = vec!["T-GREY5".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            if d.prompt.label.as_ref() == Some(&DIGIVOLVE_GATE) {
                saw_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(!saw_gate, "no source the line accepts → no gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1),
            "the blue source did not digivolve"
        );
        assert_eq!(c.players[0].hand, ["T-GREY5"]);
        assert_eq!(crate::memory_from(c, 0), 5);
    }

    // With BOTH a yellow Lv.3 the line accepts and a blue Lv.3 it refuses on the board, only the
    // yellow one is offered as the source (Q1740 — the requirements are read, not ignored).
    #[test]
    fn the_source_pick_offers_only_the_digimon_the_line_accepts() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &AGUMON, &GREYMON, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-092"]));
        g.players[0].battle.push(on_field(2, &["T-PLN"])); // blue Lv.3 — refused
        g.players[0].battle.push(on_field(4, &["T-AGU"])); // yellow Lv.3 — accepted
        g.players[0].battle.push(on_field(3, &["T-SUS"]));
        g.players[0].hand = vec!["T-GREY".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut source_options: Option<Vec<crate::Iid>> = None;
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { locations, .. } => {
                    source_options = Some(
                        locations
                            .iter()
                            .flatten()
                            .map(|location| location.iid)
                            .collect(),
                    );
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 4)
                        })
                        .unwrap();
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            source_options,
            Some(vec![4, 3]),
            "the blue Lv.3 is not offered; both yellow Lv.3s are"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 4)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-GREY"),
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-PLN"]));
        g.players[0].security = vec!["BT12-092".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-092")),
            "the Tamer played from security for free"
        );
    }
}
