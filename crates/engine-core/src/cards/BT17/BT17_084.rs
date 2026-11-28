//! BT17-084 Davis Motomiya & Ken Ichijoji（本宮大輔＆一乗寺賢） — Tamer / Blue·Green / play cost 5.
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When one of your level 5 or higher [Free] trait Digimon would be deleted in battle,
//!     by suspending this Tamer, you may play 1 level 4 or lower Digimon card from that Digimon's
//!     digivolution cards without paying the cost.
//!   [End of Your Turn] 1 of your [Free] trait Digimon may attack an opponent's Digimon.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q2863 — you may pay "by suspending this Tamer" EVEN IF there are no level-4-or-lower Digimon cards
//!     in that Digimon's digivolution cards (a §15-7 "by X" cost can be paid even when the rest can't
//!     resolve).
//!   Q2864 — a card played from those digivolution cards is REMOVED from them before its inherited ＜Retaliation＞
//!     effect on the deleted Digimon could activate; the original stack is still present.
//!   Q2865 — the [End of Your Turn] attack can't be used with a suspended Digimon (no attack permission
//!     to a can't-attack Digimon). Q2866 — only ONE attack resolves even with 2 copies.

use crate::card_query::catalog::bt17_084 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_084::ATTACK_PICK;
use crate::decision::prompt::catalog::bt17_084::PLAY_PICK;
use crate::decision::prompt::catalog::bt17_084::SUSPEND_GATE;

/// "[Free] trait Digimon" — [Free] is an ATTRIBUTE (SCOPE §4); match the attribute OR a "Free"
/// effective trait (the superset, per the BT16-016 convention).
fn is_free(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt17_084::PRINTED_1.matches(&d)
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const ON_FREE_WOULD_BE_DELETED_IN_BATTLE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return false;
        };
        let hosts: Vec<Iid> = members
            .iter()
            .filter(|m| {
                m.kind == LeaveKind::Deleted
                    && m.battle
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && d.is_digimon
                            && d.level().matches(|level| level >= 5)
                            && d.matches_trait(&query::PRINTED_1)
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        if hosts.is_empty() {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer (Q2863: payable even when no level≤4 dv-card exists).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::WouldLeaveBoard { members } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let hosts: Vec<Iid> = members
                .iter()
                .filter(|m| {
                    m.kind == LeaveKind::Deleted
                        && m.battle
                        && m.facts.as_ref().is_some_and(|d| {
                            d.owner == ctx.controller
                                && d.is_digimon
                                && d.level().matches(|level| level >= 5)
                                && d.matches_trait(&query::PRINTED_1)
                        })
                })
                .map(|m| m.iid.clone())
                .collect();

            use crate::decision::prompt::catalog::bt17_084::HOST_PICK;
            let hosts: Vec<Iid> = hosts
                .iter()
                .filter(|&iid| ctx.game.instance(iid).is_some())
                .cloned()
                .collect();
            let Some(host) = (match hosts.as_slice() {
                [only] => Some(only.clone()),
                _ => ctx
                    .pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK)?
                    .first()
                    .cloned(),
            }) else {
                return Ok(Outcome::Nothing);
            };

            let cands: Vec<(usize, CardId)> = ctx
                .game
                .instance(&host)
                .into_iter()
                .flat_map(|inst| inst.under_cards_with_ids(ctx.registry))
                .filter(|(_, _source_id, card)| {
                    card.printed_card_type() == CardType::Digimon
                        && card.printed_level().matches(|lv| lv <= 4)
                })
                .map(|(index, source_id, _card)| (index, source_id.to_owned()))
                .collect();
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // "you may" → a labeled 0-or-1 pick; the suspend was the gated cost.
            let located: Vec<_> = cands
                .iter()
                .map(|(position, card)| (host.clone(), *position, card.clone()))
                .collect();
            let Some(selected) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Under,
                    ctx.choose_under_locations_prompt(
                        &located
                            .iter()
                            .map(|&(ref host, position, _)| (host.clone(), position))
                            .collect::<Vec<_>>(),
                        (0, 1),
                        &PLAY_PICK,
                    ),
                )?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
                card: selected,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            }]))
        }),
    }),
};

fn end_of_turn_free_attack(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of YOUR Turn]
    }
    // "1 of your [Free] trait Digimon may attack an opponent's Digimon." Optional, Digimon-only scope.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            crate::cards::common::top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| is_free(&d))
                && ctx.can_effect_attack(iid, OptionalAttackScope::Digimon)
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &ATTACK_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker,
        scope: OptionalAttackScope::Digimon,
        end_of_turn: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-084",
    name: "本宮大輔＆一乗寺賢",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Green],
    play_cost: CardNumber::new(5),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] 1 of your [Free] trait Digimon may attack an opponent's Digimon.",
                "【自分のターン終了時】特徴に「フリー」を持つ自分のデジモン1体で相手のデジモンにアタックできる。",
                "【我方回合結束時】可使用我方1隻擁有「自由種」特徵的數碼寶貝攻擊對方的數碼寶貝。",
                "【我方的回合结束时】可以用我方1只拥有“自由”特征的数码宝贝攻击对方数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your level 5 or higher [Free] trait Digimon would be deleted in battle, by suspending this Tamer, you may play 1 level 4 or lower Digimon card from that Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】特徴に「フリー」を持つLv.5以上の自分のデジモンがバトルで消滅するとき、このテイマーをレストさせることで、そのデジモンの進化元から、Lv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】我方擁有「自由種」特徵Lv.5以上的數碼寶貝在對戰中消滅時，使此馴獸師休息，從該數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当我方拥有“自由”特征且Lv.5或更高等级的数码宝贝在战斗中将要被消灭时，可将此驯兽师转换为休息状态，并可以从该数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4的数码宝贝卡牌。",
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
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_FREE_WOULD_BE_DELETED_IN_BATTLE_STAGES,
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_free_attack(ctx),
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

    // A level-5 [Free]-attribute Digimon that loses the battle (the trigger source). It carries a
    // level-3 Digimon as its digivolution card.
    static FREE5: CardDef = CardDef {
        number: "T-FREE5",
        name: "Free5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Free,
        level: CardNumber::new(5),
        dp: CardNumber::new(5000), // low DP so it loses to the opponent's attacker
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER3: CardDef = CardDef {
        number: "T-UN3",
        name: "Under3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FREEDIG: CardDef = CardDef {
        number: "T-FD",
        name: "Freedigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        attribute: Attribute::Free,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPPBIG: CardDef = CardDef {
        number: "T-OPPBIG",
        name: "OppBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000), // beats Free5mon in battle
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPPSMALL: CardDef = CardDef {
        number: "T-OPPS",
        name: "OppSmallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-084"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "≤2 memory set to 3");
    }

    // The original source remains live while the Tamer pays and plays its under-card.
    #[test]
    fn free5_deleted_in_battle_plays_under_card() {
        let reg = Registry::new(vec![&CARD, &FREE5, &UNDER3, &OPPBIG, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — p1 attacks p0's Free5mon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3; // p1's turn → memory on p1's side (else the turn would auto-end)
        g.next_iid = 40;
        // p0: the Tamer (unsuspended) + a level-5 Free Digimon (suspended, so p1 can attack it) with an
        // Under3mon as its digivolution card.
        g.players[0].battle.push(inst(1, &["BT17-084"], false)); // the reactor
        g.players[0]
            .battle
            .push(inst(2, &["T-UN3", "T-FREE5"], true)); // the would-be-deleted Digimon
        g.players[1].battle.push(inst(9, &["T-OPPBIG"], false)); // the attacker (12000 > 5000)
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if e.decision().unwrap().prompt.source.as_deref() == Some("BT17-084") {
                        assert!(e.game().players[0].battle.iter().any(|i| i.iid == 2));
                        assert!(e.game().players[0].trash.is_empty());
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } if !options.is_empty() => {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1 && i.suspended)
                    );
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .any(|i| i.iid == 2 && i.stack().len() == 2)
                    );
                    assert!(e.game().players[0].trash.is_empty());
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Free5mon was deleted in battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "the Tamer suspended (the cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-UN3")),
            "the level-3 dv-card was played directly from the original digivolution cards"
        );
    }

    // [End of Your Turn]: a [Free] Digimon may attack an opponent's Digimon (Digimon-only scope).
    #[test]
    fn end_of_turn_free_attacks_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FREEDIG, &OPPSMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-084"], false));
        g.players[0].battle.push(inst(2, &["T-FD"], false)); // an unsuspended [Free] Digimon
        g.players[1].battle.push(inst(9, &["T-OPPS"], true)); // a suspended opponent Digimon to attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if !options.is_empty() => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9)
                || c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2 && i.suspended),
            "the [Free] Digimon attacked the opponent's Digimon"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"], false));
        g.players[0].security = vec!["BT17-084".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-084")),
            "Davis & Ken was played from security for free"
        );
    }
    #[test]
    fn would_payment_declines_and_direct_play_survive_restore_and_later_barrier() {
        static BARRIER_FREE: CardDef = CardDef {
            number: "T-BARRIER-FREE",
            name: "BarrierFree",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            attribute: Attribute::Free,
            level: CardNumber::new(5),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(7),
            properties: &[Property::Barrier],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FREE5, &BARRIER_FREE, &UNDER3, &OPPBIG, &FILL]);
        for (pay, under, play, barrier) in [
            (false, true, false, false),
            (false, true, false, true),
            (true, false, false, false),
            (true, true, false, false),
            (true, true, true, true),
            (true, true, false, true),
        ] {
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = -3;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT17-084"], false));
            let top = if barrier {
                BARRIER_FREE.number
            } else {
                FREE5.number
            };
            let stack = if under {
                vec![UNDER3.number, top]
            } else {
                vec![top]
            };
            g.players[0].battle.push(inst(2, &stack, true));
            g.players[0].security = vec![FILL.number.into()];
            // A same-number trash copy cannot stand in for the original source.
            g.players[0].trash = vec![UNDER3.number.into()];
            g.players[1].battle.push(inst(9, &[OPPBIG.number], false));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Digimon(2),
            });
            let mut saw_pick = false;
            let mut saw_barrier = false;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseReaction { options, .. } => {
                        let index = if pay {
                            options.iter().position(|o| o.card == CARD.number).unwrap()
                        } else {
                            saw_barrier = true;
                            options.iter().position(|o| matches!(&o.label, ReactionLabel::Keyword(kw) if kw == "Barrier")).unwrap()
                        };
                        e.answer_choice(Answer::Number(index as i32))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        let own_cost =
                            e.decision().unwrap().prompt.source.as_deref() == Some(CARD.number);
                        if !own_cost {
                            saw_barrier = true;
                            let host = e.game().players[0]
                                .battle
                                .iter()
                                .find(|i| i.iid == 2)
                                .unwrap();
                            assert_eq!(host.stack().len(), if play { 1 } else { 2 });
                            assert_eq!(
                                e.game().players[0]
                                    .battle
                                    .iter()
                                    .filter(|i| i.iid != 2
                                        && i.stack_top().is_some_and(|c| c == UNDER3.number))
                                    .count(),
                                usize::from(play)
                            );
                        }
                        e.answer_choice(Answer::Bool(if own_cost { pay } else { true }))
                    }
                    DecisionKind::ChooseCards { min, options, .. } => {
                        saw_pick = true;
                        assert_eq!(min, 0);
                        assert_eq!(options, vec![UNDER3.number.to_string()]);
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .any(|i| i.iid == 1 && i.suspended)
                        );
                        assert_eq!(e.game().players[0].trash, vec![UNDER3.number.to_string()]);
                        let question = e.decision().cloned();
                        let board = serde_json::to_value(e.game()).unwrap();
                        let saved = serde_json::to_string(&e.snapshot()).unwrap();
                        e = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
                        assert_eq!(e.decision(), question.as_ref());
                        assert_eq!(
                            e.answer_choice(Answer::Indices(vec![999])),
                            StepResult::AwaitDecision
                        );
                        assert_eq!(e.decision(), question.as_ref());
                        assert_eq!(serde_json::to_value(e.game()).unwrap(), board);
                        e.answer_choice(Answer::Indices(if play { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(saw_pick, pay && under);
            assert_eq!(saw_barrier, barrier);
            assert!(
                e.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1 && i.suspended == pay)
            );
            assert_eq!(
                e.game().players[0].battle.iter().any(|i| i.iid == 2),
                barrier
            );
            assert_eq!(
                e.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid != 2 && i.stack_top().is_some_and(|c| c == UNDER3.number)),
                play
            );
            assert_eq!(e.game().players[0].security.len(), usize::from(!barrier));
        }
    }
}
