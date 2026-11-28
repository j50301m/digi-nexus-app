//! BT22-085 Rina Shinomiya（四ノ宮リナ） — Tamer / Blue / play cost 4 / [CS].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [On Play] 1 of your Digimon with [Veedramon] in its name gets +3000 DP until your opponent's
//!     turn ends.
//!   [Your Turn] When one of your Digimon with [Veedramon] in its name attacks, by returning this
//!     Tamer to the hand, that Digimon gains ＜Jamming＞ for the turn.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! (no official Q&A for this card)
//!
//! References: §15-7.

use crate::card_query::catalog::bt22_085 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_085::ATTACK_GATE;
use crate::decision::prompt::catalog::bt22_085::ON_PLAY_PICK;

/// `[Start of Your Turn]`: if memory ≤2, set it to 3.
fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) <= 2 {
        Ok(Outcome::Sequence(vec![Op::SetMemory {
            player: ctx.controller,
            value: 3,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

/// `[On Play]`: 1 of your [Veedramon]-name Digimon gets +3000 DP until the opponent's turn ends.
fn on_play(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::your_digimon().matches_name(&query::PRINTED_1),
        false,
        &ON_PLAY_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: 3000,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[Your Turn]` (`When::WhenYouAttack`): when a [Veedramon]-name Digimon attacks, by returning this
/// Tamer to the hand, that attacker gains ＜Jamming＞ for the turn.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return false;
    };
    let attacker = attacker.clone();
    ctx.matches_name(&attacker, &query::PRINTED_1)
}

const ON_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Attacking { iid: _attacker, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 "by returning this Tamer to the hand" (optional).

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATTACK_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToHand),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![attacker],
                keyword: Kw::Jamming,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-085",
    name: "四ノ宮リナ",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::CS],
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
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] 1 of your Digimon with [Veedramon] in its name gets +3000 DP until your opponent's turn ends.",
                "【登場時】相手のターン終了まで、名称に「ブイドラモン」を含む自分のデジモン1体をDP+3000。",
                "【登場時】在對方回合結束前，我方1隻名稱包含「V龍獸」的數碼寶貝的DP值+3000。",
                "【登场时】直到对方的回合结束为止，我方1只名称中包含“V龙兽”的数码宝贝DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon with [Veedramon] in its name attacks, by returning this Tamer to the hand, that Digimon gains ＜Jamming＞ for the turn.",
                "【自分のターン】名称に「ブイドラモン」を含む自分のデジモンがアタックしたとき、このテイマーを手札に戻すことで、ターン終了まで、そのデジモンは≪ジャミング≫を得る。",
                "【我方回合】我方名稱包含「V龍獸」的數碼寶貝攻擊時，將此馴獸師放回手牌，在回合結束前，該數碼寶貝獲得《干擾》。",
                "【我方的回合】当我方名称中包含“V龙兽”的数码宝贝进行攻击时，可将此驯兽师放回到手牌中，直到回合结束为止，该数码宝贝获得《干扰》效果。",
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
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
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

    static VEEDRAMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: a [Veedramon]-name Digimon gets +3000 DP.
    #[test]
    fn on_play_buffs_veedramon() {
        let reg = Registry::new(vec![&CARD, &VEEDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-VEE"], false));
        g.players[0].hand = vec!["BT22-085".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            5000 + 3000,
            "Veedramon +3000 DP"
        );
    }

    // [Your Turn]: a [Veedramon] attacks → return the Tamer, the attacker gains ＜Jamming＞.
    #[test]
    fn attacking_veedramon_gains_jamming() {
        let reg = Registry::new(vec![&CARD, &VEEDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-085"], false)); // the Tamer
        g.players[0].battle.push(inst(2, &["T-VEE"], false)); // the Veedramon attacker
        g.players[1].security = vec!["T-VEE".into(); 3]; // security so the attack doesn't end the game
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Jamming),
            "the Veedramon gained ＜Jamming＞"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT22-085"),
            "the Tamer returned to hand"
        );
    }

    // [Start of Your Turn] (effect index 0) with low memory: set to 3.
    #[test]
    fn start_of_turn_sets_memory_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-085"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 3);
    }

    // [Security] (effect index 3): a checked Rina is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"], false)); // attacker
        g.players[0].security = vec!["BT22-085".into()];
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
                .any(|i| i.stack() == vec!["BT22-085".to_string()]),
            "Rina entered the field as a Tamer from security"
        );
    }
}
