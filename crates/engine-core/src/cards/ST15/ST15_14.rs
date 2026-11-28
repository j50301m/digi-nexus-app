//! ST15-14 Tai Kamiya（八神太一） — Black Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 or fewer memory, set it to 3.
//!         [All Turns] When an attack target is switched, by suspending this Tamer, ＜Draw 1＞ and
//!           1 of your Digimon gets +2000 DP until the end of the turn.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//!
//! References: §15-7, §6-2-1-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st15_14::BUFF_TARGET;
use crate::decision::prompt::catalog::st15_14::SUSPEND_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    // §6-2-1-1 turn-player-only emit already scopes "your turn"; gate on "2 or fewer memory".
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const ON_TARGET_SWITCHED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if it is already suspended.
        let tamer_suspended = is_suspended(ctx.game, me);
        if tamer_suspended {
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
                vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }],
                |ctx, _| {
                    let target =
                        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_TARGET)?;
                    Ok(match target {
                        Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                            iid,
                            delta: 2000,
                            duration: Duration::ThisTurn,
                        }]),
                        None => Outcome::Nothing,
                    })
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST15-14",
    name: "八神太一",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or fewer memory, set it to 3.",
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
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When an attack target is switched, by suspending this Tamer, ＜Draw 1＞ and 1 of your Digimon gets +2000 DP until the end of the turn.",
                "【お互いのターン】アタックの対象が変更されたとき、このテイマーをレストさせることで、≪1ドロー≫し、ターン終了まで、自分のデジモン1体をDP+2000。",
                "【雙方回合】攻擊對象變更時，使此馴獸師休息，《1抽》，在回合結束前，我方1隻數碼寶貝的DP值+2000。",
                "【双方的回合】当攻击对象被变更时，可将此驯兽师转换为休息状态，并《抽1张卡》，且直到回合结束为止，我方1只数码宝贝的DP+2000。",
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
            When::TargetSwitched,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_TARGET_SWITCHED_STAGES,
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

    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn start_of_turn_sets_memory_to_3_when_2_or_fewer() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 2;
        g.memory = 1; // p0's POV: 1 (≤ 2) → set to 3
        g.players[0].battle.push(stack_of(1, &["ST15-14"]));
        let mut e = Engine::new(g, &reg);
        // Advance one phase (Unsuspend → Draw); the [Start of Your Turn] fires first.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    #[test]
    fn start_of_turn_no_change_above_2() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 2;
        g.memory = 4; // p0's POV: 4 (> 2) → untouched
        g.players[0].battle.push(stack_of(1, &["ST15-14"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "memory unchanged");
    }

    #[test]
    fn start_of_turn_sets_memory_to_3_for_p1_controller() {
        // Sign check for A2 SetMemory: Tai on p1's side, p1's turn, p1 has 2 memory (internal
        // p0-signed marker = -2) → set to 3 from p1's POV (internal marker = -3).
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = -2; // p1's POV: 2 (≤ 2) → set to 3
        g.players[1].battle.push(stack_of(1, &["ST15-14"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            -3,
            "p1's memory set to 3 (p0-signed -3)"
        );
    }

    #[test]
    fn target_switch_suspends_tai_to_draw_and_buff() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &BIG, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn: p1 attacks, p0 blocks → target switches → Tai's [All Turns] fires
        g.phase = Phase::Main;
        g.turn_count = 2;
        // p0 has Tai + a <Blocker> + a big Digimon to buff (and serve as the suspended attack
        // target); p0's deck has a draw card.
        g.players[0].battle.push(stack_of(1, &["ST15-14"])); // Tai (unsuspended)
        g.players[0].battle.push(stack_of(2, &["T-BLK"])); // <Blocker>
        let mut target = stack_of(3, &["T-BIG"]); // buff target + the suspended attack target
        target.suspended = true;
        g.players[0].battle.push(target);
        g.players[0].deck = vec!["T-BIG".into()]; // a card to draw
        // p1's (turn player's) attacker.
        g.players[1].battle.push(stack_of(4, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 4,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::AwaitDecision
        );
        // p0 blocks with the <Blocker> (iid 2) → target switches → Tai's TargetSwitched fires.
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        // Tai: "by suspending this Tamer" → yes.
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.game().players[0].hand,
            vec!["T-BIG".to_string()],
            "draw before choosing the DP recipient"
        );
        // Pick the big Digimon (iid 3) for the +2000 DP.
        let mut r = e.answer_choice(Answer::Iids(vec![3]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tai suspended"
        );
        assert_eq!(c.players[0].hand.len(), 1, "drew 1");
        assert_eq!(
            crate::effective_dp(c, &reg, 3),
            8000,
            "buffed +2000 (6000 → 8000)"
        );
    }

    #[test]
    fn security_plays_tai_for_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-ATK"]));
        g.players[1].security = vec!["ST15-14".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST15-14".to_string()])
        );
        assert!(c.players[1].security.is_empty());
        let _ = &SECOPT;
    }
}
