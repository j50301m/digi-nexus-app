//! BT22-102 Sayo（サヨ） — Tamer / Purple·Blue / play cost 4 / [Night Claw]·[CS] / SEC.
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When one of your Digimon with 2 or more same-level cards in its stack attacks, by
//!     suspending this Tamer, digivolve it into a Digimon card with the [Night Claw], [Light Fang],
//!     [Galaxy] or [CS] trait in the trash with the digivolution cost reduced by 2.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q4977 — "2 or more same-level cards in its stack" = 2+ cards with the SAME level among ALL of the
//!   stacked cards (e.g. a Lv.5 Digimon with a Lv.5 digivolution card, or a Lv.6 with two Lv.5 under-cards).
//!
//! References: §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_102::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt22_102::DIGIVOLVE_PICK;

/// "a Digimon card with the [Night Claw], [Light Fang], [Galaxy] or [CS] trait" — the trash target.
fn night_claw_line(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt22_102::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt22_102::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt22_102::TRAIT_EXACT_3.matches(&d)
            || crate::card_query::catalog::bt22_102::TRAIT_EXACT_4.matches(&d))
}

/// Q4977: whether `iid`'s stack holds 2+ cards sharing the SAME level (among ALL stacked cards).
fn has_two_same_level(ctx: &Ctx, iid: Iid) -> bool {
    stack_has_same_level_pair(ctx.game, ctx.registry, iid)
}

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `(trash index, card)` for each [Night Claw]/[Light Fang]/[Galaxy]/[CS] Digimon in the trash
/// `attacker` may digivolve into — the engine's own enumeration on the axes the op below declares.
fn trash_targets(ctx: &Ctx, attacker: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &attacker,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt22_102::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &night_claw_line,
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

/// `[Your Turn]` board observer: when your Digimon with 2+ same-level stacked cards attacks, by
/// suspending this Tamer, digivolve it into a trash [Night Claw]/[Light Fang]/[Galaxy]/[CS] Digimon,
/// cost -2.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    if crate::find_instance(ctx.game, &attacker).is_none_or(|(owner, _)| owner != ctx.controller) {
        return false;
    }
    has_two_same_level(ctx, attacker)
}

const ON_YOUR_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Attacking { iid: _attacker, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: the "by suspending this Tamer" cost needs an unsuspended, un-locked Tamer.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: whether the trash holds a card whose line accepts the attacker is the benefit's
        // business — it is read in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            // §15-7-2 / §15-8-3-7: the trash slots and their line costs are read, and chosen, on the
            // post-cost board.
            let cands = trash_targets(ctx, attacker.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((trash_index, _)) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target: attacker,
                trash_index,
                payment: Payment::PrintedCost { discount: 2 },
                requirements: crate::effect_evolution::catalog::bt22_102::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-102",
    name: "サヨ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Blue],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::NIGHT_CLAW, crate::TypeTrait::CS],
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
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
                "[Your Turn] When one of your Digimon with 2 or more same-level cards in its stack attacks, by suspending this Tamer, digivolve it into a Digimon card with the [Night Claw], [Light Fang], [Galaxy] or [CS] trait in the trash with the digivolution cost reduced by 2.",
                "【自分のターン】Lv.の同じカードが2枚以上重ねられている自分のデジモンがアタックしたとき、このテイマーをレストさせることで、そのデジモンをトラッシュの特徴に「ナイトクロウ」/「ライトファング」/「銀河型」/「CS」を持つデジモンカードに支払う進化コスト-2で進化させる。",
                "【我方回合】我方疊放相同Lv.卡片2張以上的數碼寶貝攻擊時，使此馴獸師休息，該數碼寶貝耗費進化消耗值-2進化成廢卡區中擁有「夜之鴉」/「光之牙」/「銀河型」/「CS」特徵的數碼寶貝卡。",
                "【我方的回合】当我方重叠有2张或更多Lv.数值相同的卡牌的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并将该数码宝贝以需支付的进化费用-2进化成废弃区中拥有“夜之爪”/“光之牙”/“银河型”/“CS”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &ON_YOUR_ATTACK_STAGES,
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
    // The attacker: a Lv.5 [CS] Digimon whose stack carries a Lv.5 under-card (2 same-level cards, Q4977).
    static ATK_TOP: CardDef = CardDef {
        number: "T-ATOP",
        name: "AtkTop",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static LV5_UNDER: CardDef = CardDef {
        number: "T-U5",
        name: "Under5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The trash [Night Claw] Lv.6 target (digivolves from a Lv.5 purple, cost 4).
    static NIGHT6: CardDef = CardDef {
        number: "T-N6",
        name: "Night6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    /// A [Night Claw] Lv.6 whose only line wants a GREEN Lv.5 — the purple attacker never meets it.
    static NIGHT6_GREEN_LINE: CardDef = CardDef {
        number: "T-N6G",
        name: "Night6gmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    /// Runs to idle, recording every card list the run offered.
    fn run_to_idle(e: &mut Engine<'_>, mut r: StepResult) -> Vec<Vec<CardId>> {
        let mut offered: Vec<Vec<CardId>> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered.push(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        offered
    }

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT22-102"], false));
        g.players[1].battle.push(inst(5, &["T-OPP"], false));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT22-102".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &[],
            0,
        );
        match start_of_main(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                matches!(
                    ops.as_slice(),
                    [crate::OpData::GainMemory {
                        player: 0,
                        delta: 1
                    }]
                ),
                "gains 1 memory, got {ops:?}"
            ),
            _ => panic!("expected a gain-memory op"),
        }
    }

    // [Your Turn] on-attack: a Lv.5 attacker with a Lv.5 under-card attacks → suspend Sayo, digivolve it
    // into the trash [Night Claw] Lv.6 with cost 4 - 2 = 2.
    #[test]
    fn attack_digivolves_from_trash_cost_minus_2() {
        let reg = Registry::new(vec![&CARD, &ATK_TOP, &LV5_UNDER, &NIGHT6, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-102"], false)); // Sayo unsuspended
        g.players[0]
            .battle
            .push(inst(2, &["T-U5", "T-ATOP"], false)); // attacker: Lv.5 over a Lv.5
        g.players[0].trash = vec!["T-N6".into()];
        g.players[0].deck = vec!["T-U5".into(); 3]; // §8-1-3 draw
        g.players[1].security = vec!["T-U5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DIGIVOLVE_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DIGIVOLVE_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_gate,
            "the digivolve gate was offered (2+ same-level cards)"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Sayo suspended as the cost"
        );
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("attacker survives");
        assert_eq!(
            atk.stack_top().map(String::as_str),
            Some("T-N6"),
            "digivolved into the trash [Night Claw]"
        );
        assert_eq!(
            c.memory,
            10 - (4 - 2),
            "digivolve cost 4 reduced by 2 → 2 paid"
        );
    }

    // A cost reduction is not a requirement waiver — a green Lv.5 line refuses the purple Lv.5
    // attacker, so with only that card in the trash nothing is offered (the suspend is still paid).
    #[test]
    fn a_card_the_attacker_cannot_reach_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &ATK_TOP, &LV5_UNDER, &NIGHT6_GREEN_LINE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-102"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-U5", "T-ATOP"], false));
        g.players[0].trash = vec!["T-N6G".into()];
        g.players[0].deck = vec!["T-U5".into(); 3];
        g.players[1].security = vec!["T-U5".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let offered = run_to_idle(&mut e, r);
        assert!(
            offered.is_empty(),
            "no printed line accepts the attacker → nothing offered"
        );
        let c = e.committed();
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("attacker survives");
        assert_eq!(atk.stack(), ["T-U5", "T-ATOP"], "the stack is untouched");
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-N6G"),
            "the card stayed in the trash"
        );
        assert_eq!(c.memory, 10, "nothing was paid");
    }

    // Beside a [Night Claw] whose line does accept the attacker, only that card is offered.
    #[test]
    fn the_line_that_refuses_the_attacker_is_not_offered() {
        let reg = Registry::new(vec![
            &CARD,
            &ATK_TOP,
            &LV5_UNDER,
            &NIGHT6,
            &NIGHT6_GREEN_LINE,
            &OPP,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-102"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-U5", "T-ATOP"], false));
        g.players[0].trash = vec!["T-N6G".into(), "T-N6".into()];
        g.players[0].deck = vec!["T-U5".into(); 3];
        g.players[1].security = vec!["T-U5".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let offered = run_to_idle(&mut e, r);
        assert_eq!(
            offered,
            vec![vec!["T-N6".to_string()]],
            "the green-line [Night Claw] is not a candidate"
        );
        let c = e.committed();
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("attacker survives");
        assert_eq!(atk.stack_top().map(String::as_str), Some("T-N6"));
    }

    // §15-7-5: an empty trash leaves nothing to digivolve into, but the suspend is still offered —
    // suspending this Tamer is itself worth doing.
    #[test]
    fn the_digivolve_gate_is_offered_with_an_empty_trash() {
        let reg = Registry::new(vec![&CARD, &ATK_TOP, &LV5_UNDER, &NIGHT6, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-102"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-U5", "T-ATOP"], false));
        g.players[0].deck = vec!["T-U5".into(); 3];
        g.players[1].security = vec!["T-U5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DIGIVOLVE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DIGIVOLVE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with an empty trash");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — Sayo suspended"
        );
        assert_eq!(c.memory, 10, "and no digivolve happened");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // No 2+ same-level cards in the attacker's stack → no digivolve offer.
    #[test]
    fn no_same_level_no_offer() {
        let reg = Registry::new(vec![&CARD, &ATK_TOP, &OPP, &NIGHT6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-102"], false));
        // Attacker: a single Lv.5 (no second same-level card).
        g.players[0].battle.push(inst(2, &["T-ATOP"], false));
        g.players[0].trash = vec!["T-N6".into()];
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        assert_ne!(
            r,
            StepResult::AwaitDecision,
            "no 2+ same-level cards → no digivolve gate"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Sayo did not suspend"
        );
    }

    // [Start of Your Main Phase] (effect index 0), driven through the Engine: opponent has a Digimon
    // → gain 1 memory. (The direct pure-handler test above only exercises the predicate, not the
    // dispatch through `AdvancePhase`.)
    #[test]
    fn start_of_main_gains_memory_via_engine() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main triggers [Start of Your Main Phase]
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-102"], false));
        g.players[1].battle.push(inst(5, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        let c = e.committed();
        assert_eq!(c.memory, 1, "gained 1 memory (opponent has a Digimon)");
    }

    // [Security] (effect index 2): a checked Sayo is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-OPP"], false)); // attacker
        g.players[0].security = vec!["BT22-102".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-102".to_string()]),
            "Sayo entered the field as a Tamer from security"
        );
    }
}
