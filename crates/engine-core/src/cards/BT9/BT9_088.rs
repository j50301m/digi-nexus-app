//! BT9-088 Mimi Tachikawa & Joe Kido（太刀川ミミ＆城戸丈） — Green/Blue Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have a suspended Digimon in play, gain 1 memory. If your
//!           opponent has a suspended Digimon in play, gain 1 memory.
//!         [All Turns] When one of your green or blue Digimon deletes an opponent's Digimon in battle
//!           and survives, you may suspend this Tamer to ＜Draw 1＞. (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: Q1891, §14, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_088::SUSPEND_GATE;

fn has_suspended(ctx: &Ctx, player: Pid) -> bool {
    ctx.game.battle(player).any(|inst| {
        inst.suspended()
            && top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    })
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if has_suspended(ctx, ctx.controller) {
        return Ok(Outcome::then_sequence(
            vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }],
            |ctx, _| opponent_condition_gain(ctx),
        ));
    }
    opponent_condition_gain(ctx)
}

fn opponent_condition_gain(ctx: &Ctx) -> RunResult {
    Ok(if has_suspended(ctx, 1 - ctx.controller) {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

const ON_GREEN_OR_BLUE_WINS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // [All Turns]: fires on either player's turn, so no turn gate.
        let Event::WonBattle { winner, .. } = &ctx.event else {
            return false;
        };
        // The NEW-9 sweep scopes the event to the winner controller's own board, so the winner is
        // friendly. Gate on its EFFECTIVE colour (a treated-as-green/blue winner counts, NEW-5).
        let winner_colors = ctx.game.effective_colors(ctx.registry, winner);
        if !winner_colors.contains(&Color::Green) && !winner_colors.contains(&Color::Blue) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7: the "by suspending this Tamer" cost is unavailable if it is already suspended / locked.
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
    number: "BT9-088",
    name: "太刀川ミミ＆城戸丈",
    card_type: CardType::Tamer,
    colors: &[Color::Green, Color::Blue],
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
                "[Start of Your Turn] If you have a suspended Digimon in play, gain 1 memory. If your opponent has a suspended Digimon in play, gain 1 memory.",
                "【自分のターン開始時】レスト状態の自分のデジモンがいるとき、メモリー+1。レスト状態の相手のデジモンがいるとき、メモリー+1。",
                "【我方回合開始時】場上存在我方休息狀態的數碼寶貝時，記憶體+1。場上存在對方休息狀態的數碼寶貝時，記憶體+1。",
                "【我方的回合开始时】当我方场上存在休息状态的数码宝贝时，内存值+1。当对方场上存在休息状态的数码宝贝时，内存值+1。",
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
                "[All Turns] When one of your green or blue Digimon deletes an opponent’s Digimon in battle and survives, you may suspend this Tamer to ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【お互いのターン】緑か青の自分のデジモンがバトルで相手のデジモンだけを消滅させたとき、このテイマーをレストさせることで、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【雙方回合】我方綠色或藍色的數碼寶貝在對戰中只消滅對方的數碼寶貝時，使此馴獸師休息，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【双方的回合】当我方绿色或蓝色数码宝贝通过战斗仅有对方的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
            When::WhenAllyWinsBattle,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_GREEN_OR_BLUE_WINS_STAGES,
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

    static GREEN: CardDef = CardDef {
        number: "T-GREEN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A red attacker (the loser — it dies in battle to the 7000 green winner).
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Turn]: both sides have a suspended Digimon → +2 (Q1891).
    #[test]
    fn start_of_turn_gains_two_with_both_suspended() {
        for (own_condition, theirs) in [(true, true), (true, false), (false, true), (false, false)]
        {
            let reg = Registry::new(vec![&CARD, &GREEN]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Unsuspend; // one AdvancePhase processes Unsuspend → [Start of Your Turn] fires BEFORE the sweep
            g.turn_count = 3;
            g.memory = 0;
            g.next_iid = 50;
            g.players[0].battle.push(on_field(1, "BT9-088"));
            // §6-2-1-1: `[Start of Your Turn]` fires BEFORE the unsuspend sweep, so a suspended own
            // Digimon is still suspended when the trigger reads the board.
            let mut mine = on_field(2, "T-GREEN");
            mine.suspended = own_condition;
            g.players[0].battle.push(mine);
            let mut opp = on_field(10, "T-GREEN");
            opp.suspended = theirs;
            g.players[1].battle.push(opp);
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(false));
            }
            assert_eq!(
                crate::memory_from(e.committed(), 0),
                i32::from(own_condition) + i32::from(theirs),
                "each condition is read before the sweep"
            );
            assert_eq!(r, StepResult::Idle);
        }
    }

    // [All Turns]: a green Digimon wins a battle and survives → suspend the Tamer, draw 1.
    #[test]
    fn green_wins_battle_suspends_tamer_and_draws() {
        let reg = Registry::new(vec![&CARD, &GREEN, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-088")); // Tamer
        let mut atk = on_field(2, "T-GREEN"); // 7000 attacker
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].deck = vec!["T-GREEN".into(), "T-GREEN".into()];
        let mut foe = on_field(10, "T-RED"); // 3000 — dies in battle
        foe.suspended = true; // a suspended Digimon is a legal Digimon-attack target
        g.players[1].battle.push(foe);
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
        assert_eq!(c.players[0].hand.len(), before + 1, "drew 1 card");
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &GREEN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-GREEN"));
        g.players[0].security = vec!["BT9-088".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-088")),
            "Mimi & Joe was played from security for free"
        );
    }
}
