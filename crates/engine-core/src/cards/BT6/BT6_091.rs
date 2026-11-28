//! BT6-091 Sora Takenouchi & Mimi Tachikawa（武之内空＆太刀川ミミ） — Purple Tamer, play cost 4.
//! Effect: [Start of Your Turn] If your opponent doesn't have a level 4 or lower Digimon in play,
//!           gain 2 memory.
//!         [Your Turn] When one of your purple Digimon attacks, you may suspend this Tamer to
//!           trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: Q1480, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_091::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt6_091::TRASH_PICK;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    // "If your opponent doesn't have a level 4 or lower Digimon in play" (Q1480: true with 0 opp
    // Digimon). §4-3-1: a field Digi-Egg counts as a Digimon — `Filter` Digimon includes eggs.
    if !ctx
        .all_digimons(Filter::opponent_digimon().max_level(4))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return false;
    };
    crate::find_instance(ctx.game, attacker.clone()).is_some_and(|(p, _)| p == ctx.controller)
        && ctx
            .game
            .effective_colors(ctx.registry, attacker)
            .contains(&Color::Purple)
}

const ON_PURPLE_ATTACKS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an already-suspended Tamer (or one under a "can't suspend" lock) can't pay.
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
            let p = ctx.controller;

            Ok(Outcome::then_sequence(
                vec![Op::Draw { player: p, n: 1 }],
                |ctx, _applied| {
                    let p = ctx.controller;
                    let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
                    // "Then, trash 1 card in your hand" — mandatory when there is a card to trash.
                    if hand.is_empty() {
                        return Ok(Outcome::Nothing);
                    }
                    let Some(&idx) = ctx.pick_from_cards_prompt(hand, 1, 1, &TRASH_PICK)?.first()
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                        player: p,
                        indices: vec![idx],
                    }]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT6-091",
    name: "武之内空＆太刀川ミミ",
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
                "[Start of Your Turn] If your opponent doesn't have a level 4 or lower Digimon in play, gain 2 memory.",
                "【自分のターン開始時】Lv.4以下の相手のデジモンがいないとき、メモリーを+2する。",
                "【我方回合開始時】場上不存在對方Lv.4以下的數碼寶貝時，記憶體+2。",
                "【我方的回合开始时】当对方场上不存在等级不高于Lv.4的数码宝贝时，内存值+2。",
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
                "[Your Turn] When one of your purple Digimon attacks, you may suspend this Tamer to trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
                "【自分のターン】紫の自分のデジモンがアタックしたとき、このテイマーをレストさせることで、≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
                "【我方回合】我方的紫色數碼寶貝攻擊時，使此馴獸師休息，並《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方1張手牌。",
                "【我方的回合】当我方的紫色数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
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
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &ON_PURPLE_ATTACKS_STAGES,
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

    // The purple attacker. DP 6000 so it WINS the security battle in `purple_attack_…` (vs the
    // 5000 security Digimon) and survives — otherwise a tie (§14-2-1) would delete it into p0's
    // trash and inflate the "exactly 1 card trashed by the effect" count. DP is irrelevant in the
    // other tests (it is only ever a board body there).
    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_LV4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_LV6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: opponent has only a Lv.6 (no Lv≤4) → gain 2.
    #[test]
    fn start_of_turn_no_lv4_gains_two() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &OPP_LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-091"], false));
        g.players[1].battle.push(stack_of(10, &["T-OPP6"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 2);
    }

    // Q1480: opponent has NO Digimon at all → still gains 2.
    #[test]
    fn start_of_turn_no_opp_digimon_gains_two() {
        let reg = Registry::new(vec![&CARD, &PURPLE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-091"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 2, "no opp Digimon → still gains");
    }

    // Opponent has a Lv.4 → no gain.
    #[test]
    fn start_of_turn_opp_has_lv4_no_gain() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-091"], false));
        g.players[1].battle.push(stack_of(10, &["T-OPP4"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0);
    }

    // [Your Turn]: a purple Digimon attacks → suspend the Tamer, draw 1, then trash 1.
    #[test]
    fn purple_attack_suspends_draw_then_trash() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["T-PUR"], false)); // purple attacker
        g.players[0].battle.push(stack_of(9, &["BT6-091"], false)); // the Tamer
        g.players[0].hand = vec!["T-PUR".into()]; // 1 card to trash
        g.players[0].deck = vec!["T-PUR".into(), "T-PUR".into()]; // draw fodder
        g.players[1].security = vec!["T-OPP4".into()];
        let start_hand = 1;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                e.answer_choice(Answer::Bool(true))
            } else if d.prompt.label.as_ref() == Some(&TRASH_PICK) {
                e.answer_choice(Answer::Indices(vec![0]))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended
        );
        // +1 from the draw, −1 from the trash → net unchanged hand size.
        assert_eq!(c.players[0].hand.len(), start_hand, "drew 1 then trashed 1");
        assert_eq!(c.players[0].trash.len(), 1, "exactly 1 card trashed");
    }

    // [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(stack_of(1, &["T-OPP4"], false));
        g.players[0].security = vec!["BT6-091".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT6-091".to_string()])
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the "Then, trash 1 card in your hand" pick reads the hand that
    // ＜Draw 1＞ produced, never the deck.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &PURPLE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].battle.push(stack_of(1, &["BT6-091"], false)); // the Tamer (unsuspended)
        g.players[0].battle.push(stack_of(2, &["T-PUR"], false)); // the purple attacker
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-PUR".into()];
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )]; // the §15-7 suspend gate
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT6-091".into()),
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
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, then, .. }) =
            CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("expected the §15-7 cost/benefit split");
        };
        assert!(matches!(
            cost.as_slice(),
            [crate::OpData::Suspend { iid: 1 }]
        ));
        let paid = crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]);
        let crate::OutcomeData::ThenSequence { ops, then } = then(&ctx, &paid).expect("no pause")
        else {
            panic!("expected the draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        assert!(
            matches!(
                then(&ctx, &paid).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an empty hand has nothing to trash; the deck top is not a candidate"
        );
    }
}
