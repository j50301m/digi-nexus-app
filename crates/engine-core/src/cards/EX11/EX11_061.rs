//! EX11-061 Mirai Kinosaki（城之崎観来） — Tamer / Yellow·Purple / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When any of your Digimon digivolve into a [Puppet] trait Digimon, by suspending
//!     this Tamer, you may play 1 level 3 [Puppet] trait Digimon card from your hand without paying
//!     the cost. At turn end, delete the Digimon this effect played.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q5915 — the Digimon PLAYED by the `[Your Turn]` effect IS deleted at the end of the turn (the
//!     end-of-turn deletion timing).
//!   Q5916 — the end-of-turn deletion co-orders with any OTHER end-of-turn-triggered effect as
//!     SIMULTANEOUS processing, so the turn player chooses the order.
//!
//! References: §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_061::PLAY_PICK;
use crate::decision::prompt::catalog::ex11_061::SUSPEND_GATE;

/// "[Puppet] trait" — exact trait match.
fn has_puppet(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex11_061::TRAIT_EXACT_1.matches(&d)
}

/// "1 level 3 [Puppet] trait Digimon card" — the free-play candidate (a Lv.3 [Puppet] Digimon).
fn lv3_puppet_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(3) && has_puppet(&d)
}

/// effect[0] `[Start of Your Main Phase]`: gain 1 memory if the opponent has a Digimon.
fn start_of_main_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Free-play candidates: the Lv.3 [Puppet] Digimon cards in hand, by hand index.
fn play_candidates(ctx: &Ctx) -> Vec<usize> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(lv3_puppet_digimon))
        .map(|(i, _)| i)
        .collect()
}

/// effect[1] `[Your Turn]`: when your Digimon digivolve into a [Puppet], suspend this Tamer, then
/// optionally free-play a Lv.3 [Puppet] from hand (deleted at turn end).
const ON_DIGIVOLVE_INTO_PUPPET_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = &ctx.event else {
            return false;
        };
        let host = iid.clone();
        // "ANY OF YOUR Digimon" digivolving INTO a [Puppet] Digimon (the NEW top carries [Puppet]).
        if crate::find_instance(ctx.game, &host).is_none_or(|(o, _)| o != ctx.controller)
            || !top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| has_puppet(&d))
        {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-2 the suspend cost must be payable; "you may play …" is optional (labeled gate first).
        // §15-7-5: whether the hand holds a Lv.3 [Puppet] is the benefit's business, read after the cost.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        // The end-of-turn deletion (Q5915) binds to the instance the play REALLY created — read from
        // `applied.played` on the post-op board. A §15-1-3 play lock leaves the forecast
        // number for the next card that really enters, which is then deleted in its place.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Digivolved { .. } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, on the post-cost board.
            let cands = play_candidates(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(&hand_index) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlayCardFromZone {
                    player: p,
                    zone: Zone::Hand,
                    index: hand_index,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }],
                |_ctx, applied| {
                    let Some(played_iid) = applied.played().first().cloned() else {
                        return Ok(Outcome::Nothing); // blocked play — nothing to delete
                    };
                    // "At turn end, delete the Digimon this effect played" (Q5915).
                    Ok(Outcome::Sequence(vec![Op::DeleteAtEndOfTurn {
                        duration: EndOfTurnDuration::EveryTurn,
                        iid: played_iid,
                    }]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-061",
    name: "城之崎観来",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow, Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[Your Turn] When any of your Digimon digivolve into a [Puppet] trait Digimon, by suspending this Tamer, you may play 1 level 3 [Puppet] trait Digimon card from your hand without paying the cost. At turn end, delete the Digimon this effect played.",
                "【自分のターン】自分のデジモンが特徴に「パペット型」を持つデジモンに進化したとき、このテイマーをレストさせることで、自分の手札から、特徴に「パペット型」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。ターン終了時、この効果で登場したデジモンを消滅させる。",
                "【我方回合】我方數碼寶貝進化成擁有「玩偶型」特徵的數碼寶貝時，使此馴獸師休息，從我方手牌中，1張擁有「玩偶型」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。回合結束時，消滅以此效果登場的數碼寶貝。",
                "【我方的回合】当我方数码宝贝进化成拥有“玩偶型”特征的数码宝贝时，可将此驯兽师转换为休息状态，并可以从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征的Lv.3数码宝贝卡牌。当回合结束时，消灭通过此效果登场的数码宝贝。",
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
                run: |ctx| start_of_main_gain_memory(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_DIGIVOLVE_INTO_PUPPET_STAGES,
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

    // A [Puppet] Lv.4 (the digivolved-INTO top) with a printed Lv.3 line.
    static PUPPET4: CardDef = CardDef {
        number: "T-PUP4",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::PUPPET],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.3 [Puppet] base (also the free-play target).
    static PUPPET3: CardDef = CardDef {
        number: "T-PUP3",
        name: "キウイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[0] [Start of Your Main Phase]: opponent has a Digimon → +1 memory.
    #[test]
    fn start_of_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase → Main fires [Start of Your Main Phase] (EX11_005 idiom)
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-061"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // opponent has a Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().memory > 2,
            "gained 1 memory (opponent has a Digimon)"
        );
    }

    // effect[1] [Your Turn]: digivolve a your Digimon INTO a [Puppet] → suspend Mirai → free-play a
    // Lv.3 [Puppet] + schedule its end-of-turn deletion.
    #[test]
    fn digivolve_into_puppet_plays_lv3_puppet_free() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &PUPPET3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-061"], false)); // Mirai (unsuspended)
        g.players[0].battle.push(inst(2, &["T-PUP3"], false)); // a Lv.3 [Puppet] to digivolve
        g.players[0].hand = vec!["T-PUP4".into(), "T-PUP3".into()]; // dv card + a Lv.3 [Puppet] to free-play
        g.players[0].deck = vec!["T-OPP".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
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
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Mirai suspended as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PUP3") && i.iid != 2),
            "a Lv.3 [Puppet] was played for free from hand"
        );
        assert!(
            !c.pending_eot_deletes.is_empty(),
            "the played Digimon is scheduled for end-of-turn deletion (Q5915)"
        );
    }

    // §15-7-5 (裁決 99): the Lv.3 [Puppet] to play is the BENEFIT, so an empty hand does not close
    // the gate — the suspend is still offered and still paid.
    #[test]
    fn the_gate_is_offered_with_no_lv3_puppet_in_hand() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &PUPPET3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-061"], false)); // Mirai (unsuspended)
        g.players[0].battle.push(inst(2, &["T-PUP3"], false));
        g.players[0].hand = vec!["T-PUP4".into()]; // only the digivolve card — nothing left to play
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .is_some_and(|i| !i.suspended)
                );
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .find(|i| i.iid == 1)
                                .is_some_and(|i| !i.suspended)
                        );
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the suspend cost was offered as a labeled gate");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Mirai suspended — the cost really was paid"
        );
        assert!(
            c.pending_eot_deletes.is_empty(),
            "nothing was played, so nothing is scheduled: {:?}",
            c.pending_eot_deletes
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid in full — only the benefit had no candidate"
        );
    }

    // REVERT-PROOF: digivolving into a NON-[Puppet] top → the trait gate rejects (no suspend / play).
    #[test]
    fn digivolve_into_non_puppet_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &PUPPET3]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-061"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-PUP3", "T-OPP"], false)); // digivolved into a NON-[Puppet] top
        g.players[0].hand = vec!["T-PUP3".into()];
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-061".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "digivolving into a non-[Puppet] top never suspends or plays"
        );
    }

    // [Security]: a checked Mirai is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-OPP"], false));
        g.players[0].security = vec!["EX11-061".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-061")),
            "the Tamer played from security for free"
        );
    }

    // The free play is BLOCKED (§15-1-3 effect-play lock). Mirai still suspends (that op is
    // not the forecast's subject), but Q5915's "the Digimon this effect played" does not exist, so
    // nothing is scheduled for end-of-turn deletion — least of all the Digimon that just digivolved.
    #[test]
    fn a_blocked_play_schedules_no_end_of_turn_delete() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &PUPPET3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["EX11-061"], false));
        g.players[0].battle.push(inst(2, &["T-PUP3"], false));
        g.players[0].hand = vec!["T-PUP4".into(), "T-PUP3".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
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
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PUP3"),
            "the lock blocked the free play — the [Puppet] stayed in hand"
        );
        assert!(
            c.pending_eot_deletes.is_empty(),
            "nothing was played, so nothing is scheduled for end-of-turn deletion: {:?}",
            c.pending_eot_deletes
        );
    }
}
