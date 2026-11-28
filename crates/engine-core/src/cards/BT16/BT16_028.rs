//! BT16-028 Imperialdramon: Dragon Mode（インペリアルドラモン：ドラゴンモード） — Digimon / Blue,Green / Lv.6 / DP 12000 / play 12 / Mega /
//!   Free / [Ancient Dragon].
//! Digivolve: Blue,Green Lv.5: Cost 4 (a 2-color card = two single-color OR lines).
//! Special Digivolution Condition: [Digivolve] [Paildramon]/[Dinobeemon]: Cost 3.
//! Effect: [When Digivolving] 1 of your opponent's Digimon or Tamers can't unsuspend until the end of
//!           their turn. Then, by suspending 1 of their Digimon or Tamers, unsuspend 1 of your Digimon.
//!         [All Turns] When an effect plays or digivolves an opponent's Digimon, if you have a Tamer,
//!           this Digimon may digivolve into [Imperialdramon: Fighter Mode] in the hand without paying
//!           the cost.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2623 — an opponent's [On Play]/[When Digivolving] effect (on the just-played/digivolved
//!   Digimon) and this card's [All Turns] effect trigger SIMULTANEOUSLY, so the turn player resolves
//!   theirs first. Q2624 — the [All Turns] triggers when an opponent's Digimon is played OR digivolves
//!   BY AN EFFECT (JA: 「効果で相手のデジモンが登場/進化したとき」).

use crate::card_query::catalog::bt16_028 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_028::CANT_UNSUSPEND_PICK;
use crate::decision::prompt::catalog::bt16_028::FM_DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt16_028::FM_DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt16_028::SUSPEND_COST_PICK;
use crate::decision::prompt::catalog::bt16_028::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt16_028::UNSUSPEND_PICK;

/// The opponent's battle-area Digimon AND Tamers (the BT15-026 idiom). `unsuspended_only` filters to
/// unsuspended ones (the suspend-cost candidate set).
fn opponent_digimon_or_tamers(ctx: &Ctx, unsuspended_only: bool) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    let mut targets: Vec<Iid> = Vec::new();
    {
        for inst in ctx.game.battle(opp) {
            let is_dt = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer());
            if !is_dt {
                continue;
            }
            if unsuspended_only && inst.suspended() {
                continue;
            }
            targets.push(inst.iid());
        }
    }
    targets
}

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // "1 of your opponent's Digimon or Tamers can't unsuspend until the end of their turn."
        let cands = opponent_digimon_or_tamers(ctx, false);
        if let Some(victim) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &CANT_UNSUSPEND_PICK)?
            .first()
            .cloned()
        {
            ops.push(Op::Restrict {
                iid: victim,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            });
        }

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendField {
            may_decline: false,
            candidates: |ctx| opponent_digimon_or_tamers(ctx, true),
            prompt: &SUSPEND_COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §1-3-3: the benefit may choose an already-active Digimon.
            let mine = ctx.all_digimons(Filter::your_digimon());
            if mine.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(iid) = ctx
                .pick_from_iids_prompt(mine, 1, 1, &UNSUSPEND_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
        }),
    }),
};

/// `[All Turns]` (`When::DigimonPlayedOrDigivolvedByEffect`,): when an effect plays OR
/// digivolves an OPPONENT's Digimon and you control a Tamer, optionally digivolve THIS Digimon
/// into [Imperialdramon: Fighter Mode] in the hand for free.
fn on_opponent_played_or_digivolved_by_effect_trigger(ctx: &Ctx) -> bool {
    // The instance the effect just played / digivolved (effect-provenance is a dispatch gate:
    // the play half is enqueued only at the effect-play chokes, the digivolve half only when
    // `Event::Digivolved.by_effect` is true).
    let subjects: Vec<Iid> = match &ctx.event {
        Event::CardsPlayed { .. } => ctx
            .event
            .effect_plays()
            .map(|play| play.iid.clone())
            .collect(),
        Event::Digivolved { iid, .. } => vec![iid.clone()],
        _ => Vec::new(),
    };
    subjects.into_iter().any(|subject| {
        // "an OPPONENT's Digimon" — the subject sits on the opponent's board and is a Digimon.
        if !crate::find_instance(ctx.game, &subject).is_some_and(|(p, _)| {
            p != ctx.controller
                && top_card_def(ctx.game, ctx.registry, subject).is_some_and(|d| d.is_digimon())
        }) {
            return false;
        }
        true
    })
}

fn on_opponent_played_or_digivolved_by_effect(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if you have a Tamer" — a battle-area Tamer the controller owns.
    let has_tamer = controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer());
    if !has_tamer {
        return Ok(Outcome::Nothing);
    }
    // "may digivolve into [Imperialdramon: Fighter Mode] in the hand without paying the cost" —
    // Q1740: free, but the printed requirements still hold. Pick from hand cards whose name IS
    // [Imperialdramon: Fighter Mode] (alias-aware, so the ACE printing qualifies).
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt16_028::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&FM_DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &FM_DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt16_028::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-028",
    name: "インペリアルドラモン：ドラゴンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Paildramon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("パイルドラモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Dinobeemon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("ディノビーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] 1 of your opponent's Digimon or Tamers can't unsuspend until the end of their turn. Then, by suspending 1 of their Digimon or Tamers, unsuspend 1 of your Digimon.",
                "【進化時】相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。その後、相手のデジモン/テイマー1体をレストさせることで、自分のデジモン1体をアクティブにする。",
                "【進化時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。之後，使對方1隻數碼寶貝/馴獸師休息，並將我方1隻數碼寶貝置為活動狀態。",
                "【进化时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。此后，可将对方的1只数码宝贝/驯兽师转换为休息状态，并将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When an effect plays or digivolves an opponent's Digimon, if you have a Tamer, this Digimon may digivolve into [Imperialdramon: Fighter Mode] in the hand without paying the cost.",
                "【お互いのターン】効果で相手のデジモンが登場/進化したとき、自分のテイマーがいるなら、このデジモンを手札の「インペリアルドラモン：ファイターモード」にコストを支払わずに進化できる。",
                "【雙方回合】對方數碼寶貝因效果登場/進化時，若場上存在我方馴獸師，此數碼寶貝不需耗費消耗值即可進化成手牌中的「帝皇龍甲獸：戰鬥型態」。",
                "【双方的回合】当对方的数码宝贝通过效果登场/进化时，若我方的场上存在驯兽师，则可以不支付费用将此数码宝贝进化成手牌中的“帝皇龙甲兽：战士形态”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        // The A4 combined by-effect box — hears effect-plays AND effect-digivolves.
        Effect::new(
            When::DigimonPlayedOrDigivolvedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    on_opponent_played_or_digivolved_by_effect_trigger,
                )),
                run: |ctx| on_opponent_played_or_digivolved_by_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PAILDRAMON: CardDef = CardDef {
        number: "T-PAIL",
        name: "パイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static IDM_FM: CardDef = CardDef {
        number: "T-FM",
        name: "インペリアルドラモン：ファイターモード",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static MY_TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Davis",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A card whose [On Play] plays the opponent's Digimon from their trash by effect.
    static OPP_PLAYER: CardDef = CardDef {
        number: "T-OPPLAY",
        name: "OppPlayermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let p = ctx.controller;
                    // Play the first trash card (the opponent's own Digimon) by effect.
                    if ctx.game.trash(p).is_empty() {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: p,
                            zone: Zone::Trash,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: lock an opponent Tamer's unsuspend, then by suspending an opponent Digimon,
    // unsuspend your own suspended Digimon.
    #[test]
    fn digivolving_locks_unsuspend_then_swaps_suspend() {
        let reg = Registry::new(vec![&CARD, &PAILDRAMON, &OPP_D, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-PAIL"], false)); // the Paildramon base (special line)
        g.players[0].battle.push(inst(2, &["T-PAIL"], true)); // your suspended Digimon (unsuspend target)
        g.players[0].hand = vec!["BT16-028".into()];
        g.players[0].deck = vec!["T-PAIL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OD"], false)); // opp Digimon (suspend cost)
        g.players[1].battle.push(inst(20, &["T-OT"], false)); // opp Tamer (can't-unsuspend lock)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                // T-PAIL satisfies BT16-028's Blue/Green Lv.5 (cost 4) AND its [Paildramon] special
                // line (cost 3) — two distinct costs → the digivolve raises a line-choice ChooseMode.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&CANT_UNSUSPEND_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![20])) // lock the opp Tamer
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the suspend cost
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&SUSPEND_COST_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![10])) // suspend the opp Digimon
                }
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&UNSUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![2])) // unsuspend my Digimon
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the opp Tamer can't unsuspend"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opp Digimon suspended (cost)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "your Digimon unsuspended"
        );
    }

    // Regression: the OTHER half of the printed box — an effect DIGIVOLVES an opponent's
    // Digimon → Dragon Mode may digivolve into [Imperialdramon: Fighter Mode] free; a NORMAL
    // opponent digivolve does NOT fire it. Revert the box to `When::WhenPlayedByEffect` → the
    // effect-digivolve half never fires → this fails.
    #[test]
    fn opponent_digivolved_by_effect_digivolves_into_fm() {
        // p1 Tamer: [Main] effect-digivolve p1's own iid 10 into p1's hand card 0 for 0.
        static OPP_FX_DIGI: CardDef = CardDef {
            number: "T-OFXD",
            name: "OppFxDigi",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::EffectDigivolveFromHand {
                                target: ctx.game.test_reference(10),
                                hand_index: 0,
                                payment: Payment::WithoutPaying,
                                controller: 1,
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
        static OPP_UP: CardDef = CardDef {
            number: "T-OUP",
            name: "OppUpmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &IDM_FM,
            &MY_TAMER,
            &OPP_FX_DIGI,
            &OPP_D,
            &OPP_UP,
        ]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn (their effect digivolves their own Digimon)
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT16-028"], false));
        g.players[0].battle.push(inst(2, &["T-TMR"], false)); // "if you have a Tamer"
        g.players[0].hand = vec!["T-FM".into()];
        g.players[1].battle.push(inst(10, &["T-OD"], false)); // the effect-digivolve subject
        g.players[1].battle.push(inst(11, &["T-OFXD"], false)); // the effect driver
        g.players[1].hand = vec!["T-OUP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 11 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.stack_top().map(String::as_str) == Some("T-OUP")),
            "the opponent's effect digivolve resolved"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FM")),
            "Dragon Mode digivolved into [Imperialdramon: Fighter Mode] on the effect-digivolve half"
        );
    }

    /// An [Imperialdramon: Fighter Mode] printing whose only line wants a RED Lv.6 — this
    /// blue/green Dragon Mode never meets it.
    static IDM_FM_RED: CardDef = CardDef {
        number: "T-FMR",
        name: "インペリアルドラモン：ファイターモード",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements". With only
    // the red printing in hand there is nothing to ask about — no gate.
    #[test]
    fn no_fighter_mode_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &IDM_FM_RED, &MY_TAMER, &OPP_PLAYER, &OPP_D]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT16-028"], false));
        g.players[0].battle.push(inst(2, &["T-TMR"], false));
        g.players[0].hand = vec!["T-FMR".into()];
        g.players[0].deck = vec!["T-OD".into(); 3];
        g.players[1].hand = vec!["T-OPPLAY".into()];
        g.players[1].trash = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&FM_DIGIVOLVE_GATE) {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!saw_gate, "no Fighter Mode it can reach → no gate");
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FMR".to_string()),
            "the red line refuses the blue/green Dragon Mode"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "Dragon Mode stayed Dragon Mode"
        );
    }

    // With BOTH printings in hand only the one whose line accepts this Dragon Mode is offered.
    #[test]
    fn the_target_pick_offers_only_the_fighter_mode_the_line_accepts() {
        let reg = Registry::new(vec![
            &CARD,
            &IDM_FM,
            &IDM_FM_RED,
            &MY_TAMER,
            &OPP_PLAYER,
            &OPP_D,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT16-028"], false));
        g.players[0].battle.push(inst(2, &["T-TMR"], false));
        g.players[0].hand = vec!["T-FMR".into(), "T-FM".into()];
        g.players[0].deck = vec!["T-OD".into(); 3];
        g.players[1].hand = vec!["T-OPPLAY".into()];
        g.players[1].trash = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut offered: Option<Vec<CardId>> = None;
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_target_pick = d.prompt.label.as_ref() == Some(&FM_DIGIVOLVE_PICK);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    if is_target_pick {
                        offered = Some(options);
                    }
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            offered,
            Some(vec!["T-FM".to_string()]),
            "the red printing is not a legal destination"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-FM"),
        );
    }

    // The dispatch gate: a NORMAL opponent digivolve (player action) must NOT fire the box.
    #[test]
    fn normal_opponent_digivolve_does_not_fire() {
        static OPP_UP: CardDef = CardDef {
            number: "T-OUP",
            name: "OppUpmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(4),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IDM_FM, &MY_TAMER, &OPP_D, &OPP_UP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT16-028"], false));
        g.players[0].battle.push(inst(2, &["T-TMR"], false));
        g.players[0].hand = vec!["T-FM".into()];
        g.players[1].battle.push(inst(10, &["T-OD"], false)); // red Lv.4 base
        g.players[1].hand = vec!["T-OUP".into()];
        g.players[1].deck = vec!["T-OUP".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 10,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // a (buggy) gate would be accepted
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FM".to_string()),
            "a normal opponent digivolve must NOT fire the by-effect box"
        );
    }

    // [All Turns]: an effect plays an OPPONENT's Digimon, you control a Tamer → digivolve Dragon Mode
    // into [Imperialdramon: Fighter Mode] in hand free.
    #[test]
    fn opponent_played_by_effect_digivolves_into_fm() {
        let reg = Registry::new(vec![&CARD, &IDM_FM, &MY_TAMER, &OPP_PLAYER, &OPP_D]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (they play a Digimon by effect)
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 2;
        g.next_iid = 40;
        // p0: Imperialdramon: Dragon Mode + a Tamer + IDM:FM in hand.
        g.players[0].battle.push(inst(1, &["BT16-028"], false));
        g.players[0].battle.push(inst(2, &["T-TMR"], false)); // a Tamer (the "if you have a Tamer" gate)
        g.players[0].hand = vec!["T-FM".into()];
        // p1: plays OPP_D from its own trash via OPP_PLAYER's [On Play] (an effect-driven play).
        g.players[1].hand = vec!["T-OPPLAY".into()];
        g.players[1].trash = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FM")),
            "Dragon Mode digivolved into [Imperialdramon: Fighter Mode] free on the opponent's effect-play"
        );
    }
    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_paid_suspend_keeps_active_benefit_and_decline_controls()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, pay, cost_active) in [
            (false, true, true),
            (true, true, true),
            (true, false, true),
            (true, true, false),
        ] {
            // Trusted snapshot: Lillymon supplies the green Lv.5 line; Mimi is an opponent Tamer.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].battle = vec![
                inst(1, &["ST4-10"], false),
                inst(2, &["ST1-03"], rested),
                inst(3, &["ST1-03"], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].battle = vec![
                inst(10, &["ST1-03"], !cost_active),
                inst(11, &["ST1-03"], true),
                inst(20, &["BT1-089"], true),
            ];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                crate::legal_actions(&game, &registry)
                    .map_err(|fault| format!("{fault:?}"))?
                    .contains(&action)
            );
            let mut engine = Engine::new(game, &registry);
            let mut step =
                crate::state_selection_test_support::input(&mut engine, &registry, Ok(action));
            let mut saw_cost = false;
            let mut saw_benefit = false;
            for _ in 0..20 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().ok_or("evolution choice")?;
                let answer = if d.prompt.label.as_ref() == Some(&*CANT_UNSUSPEND_PICK) {
                    Answer::Iids(vec![20])
                } else if d.prompt.label.as_ref() == Some(&*SUSPEND_COST_PICK)
                    || d.prompt.label.as_ref() == Some(&*SUSPEND_GATE)
                {
                    saw_cost = true;
                    let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind()
                    else {
                        return Err("suspend payment selection".into());
                    };
                    assert_eq!(options, &vec![10]);
                    if pay {
                        Answer::Iids(vec![10])
                    } else {
                        Answer::Optional(None)
                    }
                } else if d.prompt.label.as_ref() == Some(&*UNSUSPEND_PICK) {
                    saw_benefit = true;
                    let DecisionKind::ChooseDigimon {
                        options, min, max, ..
                    } = d.kind.selection_kind()
                    else {
                        return Err("unsuspend benefit selection".into());
                    };
                    assert_eq!(options, &vec![1, 2, 3]);
                    assert_eq!((*min, *max), (1, 1));
                    Answer::Iids(vec![2])
                } else {
                    return Err("unexpected evolution question".into());
                };
                step = state_selection_answer(&mut engine, &registry, answer)?;
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(saw_cost, cost_active);
            assert_eq!(saw_benefit, pay && cost_active);
            assert_eq!(engine.committed().memory, 6);
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .map(|i| i.suspended),
                Some(rested && !(pay && cost_active))
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .map(|i| i.suspended),
                Some(true)
            );
            assert_eq!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .map(|i| i.suspended),
                Some(!cost_active || pay)
            );
            assert!(
                crate::collect_modifiers(engine.committed(), &registry, 20)
                    .contains(&Modifier::Restrict(Restriction::Unsuspend))
            );
        }
        Ok(())
    }
}
