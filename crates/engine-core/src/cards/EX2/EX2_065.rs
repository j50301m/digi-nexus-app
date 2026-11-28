//! EX2-065 Ai & Mako（アイ＆マコト） — Tamer / Purple / play cost 4.
//! [Effect]
//!   [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!   [Your Turn] When you attack with a Digimon, you may suspend this Tamer to trash the top card of
//!     your deck. Then, if the attacking Digimon is [Beelzemon], you may digivolve it into a
//!     [Beelzemon: Blast Mode] in your trash for a digivolution cost of 3.
//! [Security]
//!   [Security] Play this card without paying its memory cost.
//! Q&A:
//!   Q3351 — this effect activates ONLY when you attack with a card explicitly named [Beelzemon] —
//!           NOT [Beelzemon: Blast Mode] (an exact-name gate, not "in its name").
//!   Q3352 — if the attacker digivolved into [Beelzemon] mid-attack (e.g. ST14-02 Impmon's [When
//!           Attacking]), this effect can then digivolve that [Beelzemon] into [Beelzemon: Blast Mode]
//!           — the attacker's name is read at this effect's resolution.
//!
//! References: Q749, §15-7-2.

use crate::card_query::catalog::ex2_065 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_065::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex2_065::SUSPEND_GATE;

fn is_blast_mode(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// `[Start of Your Turn]`: if you have ≤ 2 memory, set it to 3.
fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// `[Your Turn]` `When::WhenYouAttack`: suspend to mill 1, then optionally digivolve a [Beelzemon]
/// attacker into a trash [Beelzemon: Blast Mode] for cost 3.
const ON_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Attacking { iid: _attacker, .. } = &ctx.event else {
            return false;
        };

        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an already-suspended Tamer (or one that can't suspend) can't pay.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        // §15-7-2: the suspend is the cost — nothing after it runs unless it took effect.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Attacking { iid: attacker, .. } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let attacker = attacker.clone();

            let p = ctx.controller;
            if ctx.game.deck_len(p) == 0 {
                return blast_mode_digivolve(ctx, attacker); // nothing left to mill
            }
            Ok(Outcome::then_sequence(
                vec![Op::TrashTopDeck { player: p, n: 1 }],
                move |ctx, _| blast_mode_digivolve(ctx, attacker),
            ))
        }),
    }),
};

/// "Then, if the attacking Digimon is [Beelzemon], you may digivolve it into a
/// [Beelzemon: Blast Mode] in your trash for a digivolution cost of 3" — read off the trash the
/// mill produced (Q749).
fn blast_mode_digivolve(ctx: &Ctx, attacker: Iid) -> RunResult {
    // An EXACT-name gate (Q3351).
    if !ctx.matches_name(&attacker, &query::NAME_EXACT_BEELZEMON) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let trash: Vec<CardId> = ctx.game.trash(p).to_vec();
    // "for a digivolution cost of 3" names the price, not a waiver — the Blast Mode's printed line
    // still has to accept this Beelzemon.
    let cands = ctx.effect_digivolve_candidates(
        &attacker,
        CardZone::Trash,
        &crate::effect_evolution::catalog::ex2_065::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| is_blast_mode(d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands
        .iter()
        .filter_map(|&i| trash.get(i).cloned())
        .collect();
    let pick = ctx.pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?;
    let Some(&trash_index) = pick.first().and_then(|&pos| cands.get(pos)) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
        controller: ctx.controller,
        target: attacker,
        trash_index,
        payment: Payment::Specified(3), // "for a digivolution cost of 3"
        requirements: crate::effect_evolution::catalog::ex2_065::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-065",
    name: "アイ＆マコト",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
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
                "[Security] Play this card without paying its memory cost.",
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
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
                "[Your Turn] When you attack with a Digimon, you may suspend this Tamer to trash the top card of your deck. Then, if the attacking Digimon is [Beelzemon], you may digivolve it into a [Beelzemon Blast Mode] in your trash for a digivolution cost of 3.",
                "【自分のターン】自分のデジモンがアタックしたとき、このテイマーをレストさせることで、自分のデッキの上から1枚破棄する。その後、アタックしているのが「ベルゼブモン」なら、そのデジモンを自分のトラッシュの「ベルゼブモン：ブラストモード」1枚に進化コスト3で進化できる。",
                "【我方回合】我方數碼寶貝攻擊時，使此馴獸師休息，並從我方卡組最上面廢除1張卡片。之後，若攻擊的是「墮天地獄獸」，該數碼寶貝可以進化消耗值3進化成1張我方廢卡區的「墮天地獄獸：爆裂形態」。",
                "【我方的回合】当我方的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并丢弃我方卡组最上方的1张卡牌。此后，若进行攻击的是“别西卜兽”，可以支付3费用将该数码宝贝进化成我方的废弃区中的1张“别西卜兽：疾风形态”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_YOU_ATTACK_STAGES,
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

    static BEEL: CardDef = CardDef {
        number: "T-BEEL",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A trash Blast Mode the digivolve can land on (name-exact match); its printed line is the
    // real EX2-074 one — purple Lv.6 — which the attacking Beelzemon meets.
    static BLAST: CardDef = CardDef {
        number: "T-BLAST",
        name: "ベルゼブモン：ブラストモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The same name on a card whose only line wants a GREEN Lv.6 — purple Beelzemon never meets it.
    static BLAST_GREEN_LINE: CardDef = CardDef {
        number: "T-BLASTG",
        name: "ベルゼブモン：ブラストモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Start of Your Turn]: ≤ 2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.players[0].battle.push(inst(1, &["EX2-065"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Your Turn] attack with [Beelzemon]: suspend + mill 1, then digivolve into a trash Blast Mode.
    #[test]
    fn attack_with_beelzemon_digivolves_into_blast_mode() {
        let reg = Registry::new(vec![&CARD, &BEEL, &BLAST, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BEEL"], false)); // the attacking Beelzemon
        g.players[0].battle.push(inst(2, &["EX2-065"], false)); // Ai & Mako, unsuspended
        g.players[0].trash = vec!["T-BLAST".into()]; // a Blast Mode to digivolve into
        g.players[0].deck = vec!["T-FILL".into()]; // milled by the cost
        g.players[1].security = vec!["S0".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Ai & Mako suspended, top milled, Beelzemon digivolved into Blast Mode.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "Ai & Mako suspended"
        );
        let beel = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker alive");
        assert_eq!(
            beel.stack_top().map(String::as_str),
            Some("T-BLAST"),
            "digivolved into Blast Mode"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-BLAST"),
            "Blast Mode left the trash"
        );
        assert_eq!(c.memory, 5 - 3, "paid the cost-3 digivolution");
    }

    // "for a digivolution cost of 3" names the price, not a requirement waiver: a Blast Mode whose
    // only line wants a GREEN Lv.6 refuses the purple Beelzemon, so the digivolve is never offered.
    #[test]
    fn a_source_the_printed_line_rejects_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &BEEL, &BLAST_GREEN_LINE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BEEL"], false));
        g.players[0].battle.push(inst(2, &["EX2-065"], false));
        g.players[0].trash = vec!["T-BLASTG".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].security = vec!["S0".into()];
        let mut e = Engine::new(g, &reg);
        let mut yesno = 0;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                yesno += 1;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yesno += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            yesno, 1,
            "only the suspend gate — the digivolve has nothing to offer"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-BEEL".to_string()]),
            "the stack is unchanged"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BLASTG"),
            "the Blast Mode stayed in the trash"
        );
        // The suspend/mill cost still resolved; only the digivolution's 3 was never paid.
        assert_eq!(c.memory, 5, "the cost-3 digivolution was not paid");
    }

    // box2 [Security] (effect index 2): the checked Ai & Mako is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; memory 0 keeps it from ending (§6-1-4)
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-FILL"], false)); // the attacker
        g.players[0].security = vec!["EX2-065".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX2-065")),
            "the checked Tamer was played to the field"
        );
        assert_eq!(c.memory, 0, "…without paying its memory cost");
        assert!(c.players[0].security.is_empty(), "the security card left");
    }

    // Attacking with a non-Beelzemon: the suspend/mill can still fire, but the digivolve gate never
    // appears (exact-name gate, Q3351).
    #[test]
    fn attack_with_non_beelzemon_no_digivolve() {
        let reg = Registry::new(vec![&CARD, &BLAST, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL"], false)); // a non-Beelzemon attacker
        g.players[0].battle.push(inst(2, &["EX2-065"], false));
        g.players[0].trash = vec!["T-BLAST".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].security = vec!["S0".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_choose_cards = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => {
                    saw_choose_cards = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_choose_cards,
            "no Blast-Mode digivolve pick for a non-Beelzemon attacker"
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|x| x == "T-BLAST"),
            "Blast Mode stays in trash"
        );
    }

    // Q749 (A): the Blast Mode pool is the trash the mill produced. Empty trash, a Blast Mode still
    // on top of the deck → the continuation has no candidate and asks nothing.
    #[test]
    fn the_blast_mode_pool_is_the_trash_not_the_deck_about_to_be_milled() {
        let reg = Registry::new(vec![&CARD, &BEEL, &BLAST]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX2-065"], false));
        g.players[0].battle.push(inst(2, &["T-BEEL"], false));
        g.players[0].trash = vec![];
        g.players[0].deck = vec!["T-BLAST".into()];
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX2-065".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 2,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenYouAttack,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData {
            cost: ops, then, ..
        }) = CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("expected the two-step suspend/mill-then-digivolve shape");
        };
        // §15-7-2: the suspend is the whole cost; the mill is what it buys.
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Suspend { iid: 1 }]
        ));
        let crate::OutcomeData::ThenSequence { ops, then } = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause") else {
            panic!("expected the mill step after the paid cost");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::TrashTopDeck { player: 0, n: 1 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a [Beelzemon: Blast Mode] still in the deck is not a digivolve target"
        );
    }

    // §15-7-2 (verbatim): "If the content of the optional processing conditions isn't executed, the
    // processing after the conditions can't be executed." A blocked suspend buys nothing — not even
    // the mill.
    #[test]
    fn a_blocked_suspend_buys_neither_the_mill_nor_the_digivolve() {
        let reg = Registry::new(vec![&CARD, &BEEL, &BLAST]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX2-065"], false));
        g.players[0].battle.push(inst(2, &["T-BEEL"], false));
        g.players[0].trash = vec!["T-BLAST".into()];
        g.players[0].deck = vec!["T-BLAST".into()];
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX2-065".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 2,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenYouAttack,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(_) = CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("expected the paid shape");
        };
        // A blocked suspend reports `Failed`; the engine ends a `Paid` effect before its
        // continuation — no mill, no digivolve.
        assert!(
            !crate::Applied::test_from_reports(vec![crate::OpReportData::Failed]).cost_paid(),
            "an unpaid cost yields no mill and no digivolve"
        );
    }
}
