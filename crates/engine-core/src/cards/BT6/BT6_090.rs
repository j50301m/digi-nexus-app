//! BT6-090 Izzy Izumi & Joe Kido（泉光子郎＆城戸丈） — Black Tamer, play cost 4.
//! Effect: [Start of Your Turn] If your opponent has 2 or more Digimon in play, gain 2 memory.
//!         [Opponent's Turn] When one of your black Digimon is deleted, you may suspend this Tamer
//!           to trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_090::SUSPEND_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    // "If your opponent has 2 or more Digimon in play" (§4-3-1 — field Digimon incl. eggs).
    if ctx.all_digimons(Filter::opponent_digimon()).len() < 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

const ON_BLACK_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() == ctx.controller {
            return false; // [Opponent's Turn]
        }
        if !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.facts
                    .as_ref()
                    .is_some_and(|f| f.is_digimon && f.colors.contains(&Color::Black))
        }) {
            return false;
        }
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
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT6-090",
    name: "泉光子郎＆城戸丈",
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
                "[Start of Your Turn] If your opponent has 2 or more Digimon in play, gain 2 memory.",
                "【自分のターン開始時】相手のデジモンが2体以上いるとき、メモリーを+2する。",
                "【我方回合開始時】場上存在對方的數碼寶貝2隻以上時，記憶體+2。",
                "【我方的回合开始时】当对方场上存在2只或更多的数码宝贝时，内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When one of your black Digimon is deleted, you may suspend this Tamer to trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【相手のターン】黒の自分のデジモンが消滅したとき、このテイマーをレストさせることで、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【對方回合】我方的黑色數碼寶貝消滅時，使此馴獸師休息，並《1抽》（從我方的卡組中抽取1張卡片）。",
                "【对方的回合】当我方的黑色数码宝贝被消灭时，可将此驯兽师转换为休息状态，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_BLACK_DELETED_STAGES,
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

    static BLACK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: opponent has 2 Digimon → gain 2 memory.
    #[test]
    fn start_of_turn_opp_two_digimon_gains_two() {
        let reg = Registry::new(vec![&CARD, &BLACK, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-090"], false));
        g.players[1].battle.push(stack_of(10, &["T-OPP"], false));
        g.players[1].battle.push(stack_of(11, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 2);
    }

    #[test]
    fn start_of_turn_opp_one_digimon_no_gain() {
        let reg = Registry::new(vec![&CARD, &BLACK, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-090"], false));
        g.players[1].battle.push(stack_of(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0);
    }

    // [Opponent's Turn]: a black Digimon (p0's) is deleted in battle → suspend the Tamer, draw 1.
    #[test]
    fn black_deletion_on_opp_turn_suspends_for_draw() {
        let reg = Registry::new(vec![&CARD, &BLACK, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[0].battle.push(stack_of(1, &["T-BLK"], true)); // p0 black (3000), suspended
        g.players[0].battle.push(stack_of(9, &["BT6-090"], false)); // p0 Tamer
        g.players[1].battle.push(stack_of(20, &["T-OPP"], false)); // p1 attacker (9000)
        g.players[0].deck = vec!["T-BLK".into(); 3];
        let mut e = Engine::new(g, &reg);
        // p1's 9000 attacks p0's suspended 3000 → it loses and is deleted → Izzy & Joe trigger.
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                saw_gate = true;
                e.answer_choice(Answer::Bool(true))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        assert!(saw_gate, "the suspend gate fired on the black deletion");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended
        );
        assert_eq!(c.players[0].hand.len(), 1, "drew 1");
    }

    // On YOUR turn the [Opponent's Turn] line does not fire.
    #[test]
    fn black_deletion_on_your_turn_no_trigger() {
        let reg = Registry::new(vec![&CARD, &BLACK, &OPP]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(stack_of(1, &["T-BLK"], false));
        g.players[0].battle.push(stack_of(9, &["BT6-090"], false));
        g.players[1].battle.push(stack_of(20, &["T-OPP"], true)); // suspended 9000
        g.players[0].deck = vec!["T-BLK".into(); 3];
        let mut e = Engine::new(g, &reg);
        // p0's 3000 attacks the suspended 9000 → p0's black loses & is deleted, but it's YOUR turn.
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        while r == StepResult::AwaitDecision {
            if e.decision().expect("decision").prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(gates, 0, "no trigger on your own turn");
    }

    // [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(stack_of(1, &["T-OPP"], false));
        g.players[0].security = vec!["BT6-090".into()];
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
                .any(|i| i.stack() == vec!["BT6-090".to_string()])
        );
    }
}
