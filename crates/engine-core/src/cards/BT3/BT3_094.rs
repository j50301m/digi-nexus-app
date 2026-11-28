//! BT3-094 Ken Ichijoji（一乗寺賢） — Green Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!         [Your Turn] When one of your green or blue Digimon deletes an opponent's Digimon in
//!           battle and survives, you may suspend this Tamer to gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §14, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_094::SUSPEND_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const ON_GREEN_OR_BLUE_WINS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // [Your Turn]: only on the controller's own turn.
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        let Event::WonBattle { winner, .. } = &ctx.event else {
            return false;
        };
        // "one of YOUR green or blue Digimon": the NEW-9 sweep already scopes the event to the
        // winner controller's own board, so the winner is friendly by construction. Gate on the
        // winner's EFFECTIVE colour (a treated-as-blue/green winner counts, NEW-5).
        let winner_colors = ctx.game.effective_colors(ctx.registry, winner);
        if !winner_colors.contains(&Color::Green) && !winner_colors.contains(&Color::Blue) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7: the "by suspending this Tamer" cost is unavailable if it is already suspended.
        if is_suspended(ctx.game, me) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT3-094",
    name: "一乗寺賢",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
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
                "【自分のターン開始時】自分のメモリーが2以下のとき、3にする。",
                "【我方回合開始時】我方的記憶體在2以下時，會變成3。",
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
                "[Your Turn] When one of your green or blue Digimon deletes an opponent's Digimon in battle and survives, you may suspend this Tamer to gain 1 memory.",
                "【自分のターン】緑か青の自分のデジモンがバトルで相手のデジモンだけを消滅させたとき、このテイマーをレストさせることで、メモリーを+1する。",
                "【我方回合】我方綠色或藍色的數碼寶貝在對戰中只消滅對方的數碼寶貝時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方场上的绿色或蓝色数码宝贝通过战斗仅有对方的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
                turn: TurnScope::YourTurn,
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

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Turn]: 2 memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.players[0].battle.push(on_field(1, "BT3-094"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Start of Your Turn]: > 2 memory → unchanged.
    #[test]
    fn start_of_turn_no_change_above_two() {
        let reg = Registry::new(vec![&CARD, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 4;
        g.players[0].battle.push(on_field(1, "BT3-094"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "memory unchanged");
    }

    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // NEW-9: a friendly GREEN Digimon wins a §14 battle → Ken (a separate Tamer) observes via
    // `When::WhenAllyWinsBattle` and suspends itself to gain 1 memory. Proves the broadcast sweep
    // reaches an ally observer (subject-keyed `WonBattle` alone would not).
    #[test]
    fn ally_green_win_lets_ken_suspend_for_memory() {
        let reg = Registry::new(vec![&CARD, &GREEN, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        // p0: an unsuspended green attacker (7000) + Ken (unsuspended Tamer).
        let mut atk = on_field(1, "T-GREEN");
        atk.entered_turn = 0; // not summoning-sick this turn
        g.players[0].battle.push(atk);
        g.players[0].battle.push(on_field(2, "BT3-094"));
        // p1: a weak SUSPENDED defender (3000) — §11-2-7-1 only a suspended Digimon can be
        // attacked. The 7000 attacker deletes it and survives.
        let mut def = on_field(5, "T-WEAK");
        def.suspended = true;
        g.players[1].battle.push(def);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        // Answer Ken's "suspend to gain 1 memory?" gate with yes.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 5),
            "weak defender deleted in battle"
        );
        let ken = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Ken still on field");
        assert!(ken.suspended, "Ken suspended itself as the cost");
        assert_eq!(c.memory, 1, "p0 gained 1 memory from Ken");
    }

    // [Security]: a checked Ken is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &GREEN]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-GREEN")); // attacker
        g.players[0].security = vec!["BT3-094".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT3-094".to_string()]),
            "Ken entered the field as a Tamer from security"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a Tamer that cannot be suspended pays nothing, so no memory is gained.
    #[test]
    fn a_suspend_locked_ken_gains_no_memory_cannot_be_chosen() {
        let reg = Registry::new(vec![&CARD, &GREEN, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        let mut atk = on_field(1, "T-GREEN");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0]
            .battle
            .push(suspend_locked(on_field(2, "BT3-094")));
        let mut def = on_field(5, "T-WEAK");
        def.suspended = true;
        g.players[1].battle.push(def);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let ken = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Ken");
        assert!(!ken.suspended);
        assert_eq!(c.memory, 0, "no memory for a cost that was not paid");
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT3-094")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }
}
