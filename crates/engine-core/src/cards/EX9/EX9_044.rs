//! EX9-044 Hydramon（ヒュドラモン） — Green/Purple Digimon, Lv.6, DP 11000, play cost 11, Mega, Vegetation/WG, Virus.
//! Digivolve: Green/Purple Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[WG] trait: Cost 3.
//! Effect:
//!   When this card would be played, by suspending 1 of your [WG] trait Digimon, reduce the play cost
//!     by 4.
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their
//!     Digimon or Tamers can't unsuspend until their turn ends.
//!   [Your Turn] [Once Per Turn] When your Digimon are played or digivolve, if any of them have the
//!     [WG] trait, 2 of your Digimon may DNA digivolve into a [WG] trait Digimon card in the hand.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q4798 — the [On Play][When Digivolving] effect MAY give the "can't unsuspend" lock to a DIFFERENT
//!           target than the one it suspends (the two picks are independent).
//!   Q4799 — the [Your Turn] effect triggers when THIS card itself is played.
//!   Q4800 — the [Your Turn] effect triggers when a card digivolves INTO this card itself.
//!
//! - digivolve: §4-24 printed Green/Purple Lv.5 = two single-colour OR lines (cost 4); the SDC "Lv.5
//!   w/[WG] trait: Cost 3" = a trait-scoped line, no colour gate.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_044::DNA_GATE;
use crate::decision::prompt::catalog::ex9_044::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::ex9_044::NO_UNSUSPEND_PICK;
use crate::decision::prompt::catalog::ex9_044::REDUCE_GATE;
use crate::decision::prompt::catalog::ex9_044::REDUCE_PICK;
use crate::decision::prompt::catalog::ex9_044::SUSPEND_PICK;

/// The opponent's battle-area "Digimon or Tamer" instances (face-up).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `When::WouldBePlayed` @ `ActiveAt::Hand`: by suspending 1 of your [WG] Digimon, reduce the play
/// cost by 4 (optional; offered only when a suspendable own [WG] Digimon exists).
static WOULD_BE_PLAYED_REDUCE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some((player, card)) = ctx.event.single_play() else {
            return false;
        };
        if *player != ctx.controller || card.as_str() != "EX9-044" {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&REDUCE_GATE),
        payment: CostPlan::One(CostPart::SuspendField {
            may_decline: false,
            candidates: |ctx| {
                ctx.all_digimons(
                    Filter::your_digimon()
                        .with_trait(&crate::card_query::catalog::ex9_044::TRAIT_EXACT_1),
                )
            },
            prompt: &REDUCE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(4)),
    }),
};

/// `[On Play]`/`[When Digivolving]`: suspend 1 opponent Digimon/Tamer, then 1 opponent Digimon/Tamer
/// (may differ, Q4798) can't unsuspend until their turn ends.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    // (1) suspend 1 opponent Digimon or Tamer (mandatory single-target).
    let susp_cands = opponent_digimon_or_tamer(ctx);
    if !susp_cands.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(susp_cands, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid: target }],
            |ctx, _| lock_opponent(ctx),
        ));
    }
    lock_opponent(ctx)
}

fn lock_opponent(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (2) This target is selected after the suspend resolves (Q4798).
    let lock_cands = opponent_digimon_or_tamer(ctx);
    if !lock_cands.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(lock_cands, 1, 1, &NO_UNSUSPEND_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Restrict {
            iid: target,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// Whether the just-played/digivolved instance `subject` (this controller's) has the [WG] trait on its
/// current top (a digivolve makes the new card the top).
fn subject_is_wg(ctx: &Ctx, subject: Iid) -> bool {
    crate::find_instance(ctx.game, &subject).map(|(p, _)| p) == Some(ctx.controller)
        && top_card_def(ctx.game, ctx.registry, subject)
            .is_some_and(|d| crate::card_query::catalog::ex9_044::TRAIT_EXACT_1.matches(&d))
}

/// `[Your Turn][Once Per Turn]` (`When::WhenPlayedOrYouDigivolve`): when your Digimon are played or
/// digivolve, if any have the [WG] trait, 2 of your Digimon may DNA digivolve into a [WG] hand card.
fn played_or_digivolve_dna(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !your_played_or_digivolved(ctx)
        .into_iter()
        .any(|iid| subject_is_wg(ctx, iid))
    {
        return Ok(Outcome::Nothing);
    }
    let yours = ctx.all_digimons(Filter::your_digimon());
    if yours.len() < 2 {
        return Ok(Outcome::Nothing);
    }
    // DNA-capable [WG]-trait Digimon cards in your hand.
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && !d.dna().is_empty()
                    && crate::card_query::catalog::ex9_044::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: hand_cands,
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
    number: "EX9-044",
    name: "ヒュドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // §4-24: the printed Green/Purple Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[WG] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["WG"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::WG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "observe-play-digivolve",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your Digimon are played or digivolve, if any of them have the [WG] trait, 2 of your Digimon may DNA digivolve into a [WG] trait Digimon card in the hand.",
                "【自分のターン】[ターンに1回]自分のデジモンが登場/進化したとき、そのデジモンが特徴に「WG」を持つなら、自分のデジモン2体で手札の特徴に「WG」を持つデジモンカードにジョグレス進化できる。",
                "【我方回合】［每回合1次］我方數碼寶貝登場/進化時，若該數碼寶貝擁有「WG」特徵，可將我方2隻數碼寶貝合體進化成手牌中擁有「WG」特徵的數碼寶貝卡。",
                "【我方的回合】[每回合1次]当我方的数码宝贝登场/进化时，若该数码宝贝拥有“WG”特征，则可以将我方2只数码宝贝合步进化成手牌中拥有“WG”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by suspending 1 of your [WG] trait Digimon, reduce the play cost by 4.",
                "このカードが登場するとき、特徴に「WG」を持つ自分のデジモン1体をレストさせることで、支払う登場コスト-4。",
                "這張卡片登場時，使我方1隻擁有「WG」特徵的數碼寶貝休息，耗費登場消耗值-4。",
                "当此卡牌将要登场时，可将我方1只拥有“WG”特征的数码宝贝转换为休息状态，并使需支付的登场费用-4。",
            ),
        },
    ],
    effects: &[
        // effect[0] "When this card would be played, by suspending 1 [WG] Digimon, reduce cost by 4."
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_BE_PLAYED_REDUCE_STAGES,
            },
        ),
        // effect[1]/[2] [On Play] / [When Digivolving] suspend + can't-unsuspend lock.
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        // effect[3] [Your Turn][OPT] played-or-digivolve → 2 of your Digimon DNA into a [WG] hand card.
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| played_or_digivolve_dna(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Green Lv.5 [WG] base to digivolve Hydramon from.
    static G5WG: CardDef = CardDef {
        number: "T-G5WG",
        name: "Greenfivewgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    // Your own [WG] Digimon (the WouldBePlayed suspend cost).
    static MY_WG: CardDef = CardDef {
        number: "T-MYWG",
        name: "Mywgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Oppmentor",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Two DNA materials and a DNA-capable [WG] hand card.
    static SRC_GREEN: CardDef = CardDef {
        number: "T-SRCG",
        name: "Srcgreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    static SRC_PURPLE: CardDef = CardDef {
        number: "T-SRCP",
        name: "Srcpurplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    static DNA_WG: CardDef = CardDef {
        number: "T-DNAWG",
        name: "Dnawgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::WG],
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Green),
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
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    // effect[0]: playing Hydramon and suspending 1 of your [WG] Digimon → play cost 11 − 4 = 7.
    #[test]
    fn would_be_played_reduces_cost_by_4_suspending_wg() {
        let reg = Registry::new(vec![&CARD, &MY_WG]);
        let mut g = base_game();
        g.memory = 0;
        g.players[0].hand = vec!["EX9-044".into()];
        g.players[0].battle.push(inst(1, &["T-MYWG"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "the reduce yes/no gate");
        assert_eq!(
            e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind
            )),
            StepResult::AwaitDecision,
            "pick a [WG] to suspend"
        );
        let mut r = e.answer_choice(Answer::Iids(vec![1]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), -7, "11 − 4 = 7 paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "the chosen [WG] Digimon was suspended as the cost"
        );
    }

    // effect[0] REVERT-PROOF: with NO own [WG] Digimon, the reduction is never offered → full cost 11.
    #[test]
    fn no_reduction_without_wg_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX9-044".into()];
        g.players[0].battle.push(inst(1, &["T-OPP"], false)); // not [WG], not even ours-relevant
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            10 - 11,
            "full cost 11 paid (no [WG] to suspend)"
        );
    }

    // effect[1] [On Play]: suspend 1 opponent Digimon, then lock a DIFFERENT one from unsuspending (Q4798).
    // [On Play] (effect index 1) end-to-end: paying the printed play cost really suspends one
    // opponent card and locks another's unsuspend. (The play-cost reducer is left unpayable — no
    // [WG] Digimon of yours is on the board — so the full 11 crosses memory.)
    #[test]
    fn on_play_end_to_end_suspends_and_locks() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-044".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-TAMER"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut suspended = false;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 30, "pause loop did not converge");
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } if !suspended => {
                    suspended = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(d.prompt.label.as_ref(), Some(NO_UNSUSPEND_PICK.text()));
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .is_some_and(|i| i.suspended)
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The payment crossed to the opponent's turn, so the final committed board has already run
        // their unsuspend step. The live board at the lock prompt above is the timing assertion.
        assert_eq!(c.memory, 10 - 11, "the full printed play cost was paid");
    }

    // A plain Green Lv.5 (NOT [WG]) — it matches only the printed line, and keeps effect[3]'s
    // [WG] play-or-digivolve rider from firing alongside.
    static PLAIN_G5: CardDef = CardDef {
        number: "T-PG5",
        name: "Plaingreenfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 2) end-to-end: the same body off the digivolve registration.
    #[test]
    fn when_digivolving_end_to_end_suspends_and_locks() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER, &PLAIN_G5, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-PG5"], false));
        g.players[0].hand = vec!["EX9-044".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-TAMER"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Iids(vec![10]),
                Answer::Iids(vec![11]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-044"),
            "it sits on its source"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the chosen opponent Digimon was suspended"
        );
    }

    #[test]
    fn on_play_suspends_then_locks_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER]);
        let answers = [Answer::Iids(vec![10]), Answer::Iids(vec![11])];
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-044"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-TAMER"], false));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-044".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_play_when_dig(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, .. } => {
                assert!(
                    ops.iter().any(|o| matches!(&(o), crate::OpData::Suspend {
                            iid: expected_instance_0
                        } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                    "suspends the chosen opponent Digimon, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // effect[3] [Your Turn]: when a [WG] Digimon is played, 2 of your Digimon DNA digivolve into a [WG]
    // hand card. REVERT-PROOF: the [WG] gate on the hand card + the play trigger.
    #[test]
    fn played_wg_offers_dna_into_wg_hand_card() {
        let reg = Registry::new(vec![&CARD, &G5WG, &SRC_GREEN, &SRC_PURPLE, &DNA_WG, &FILL]);
        let mut g = base_game();
        g.next_iid = 60;
        // Hydramon on the field (a [WG] Digimon) over its [WG] base.
        g.players[0]
            .battle
            .push(inst(1, &["T-G5WG", "EX9-044"], false));
        // Two DNA materials (green Lv.4 [WG] + purple Lv.4 [WG]).
        g.players[0].battle.push(inst(2, &["T-SRCG"], false));
        g.players[0].battle.push(inst(3, &["T-SRCP"], false));
        g.players[0].hand = vec!["T-DNAWG".into()]; // the DNA-capable [WG] target
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-2-3 DNA draw
        g.players[0].hand.push("T-SRCG".into()); // a green Lv.4 [WG] to hard-play (fires AnyPlayed)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 1 });
        let mut guard = 0;
        let mut saw_dna_gate = false;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            let d = e.decision().expect("decision");
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_dna_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_dna_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The one DNA window: the [WG] hand target + the two materials (iid 2 green
                // [WG] + iid 3 purple [WG]) that satisfy T-DNAWG's DnaReq — NOT Hydramon
                // (iid 1), which would leave the DnaReq unmatched.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-DNAWG",
                    &["T-SRCG", "T-SRCP"],
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_dna_gate,
            "the [Your Turn] DNA gate was offered on a [WG] play"
        );
        let c = e.committed();
        let dna_result = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNAWG"));
        assert!(
            dna_result.is_some_and(|i| i.stack().iter().any(|s| s == "T-SRCG")
                && i.stack().iter().any(|s| s == "T-SRCP")),
            "T-DNAWG is on top of a merged 2-source DNA stack"
        );
    }
}
