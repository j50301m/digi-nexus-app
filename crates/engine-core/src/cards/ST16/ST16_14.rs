//! ST16-14 Matt Ishida（石田ヤマト） — Purple Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 or fewer memory, set it to 3.
//!         [All Turns] When one of your effects trashes a card in your hand, by suspending this
//!           Tamer, gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//!
//! References: §15-5-2, §15-7, §4-27, §6-2-1-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st16_14::SUSPEND_GATE;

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

const ON_HAND_TRASHED_STAGES: EffectStage = EffectStage::If {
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
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST16-14",
    name: "石田ヤマト",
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
                "[All Turns] When one of your effects trashes a card in your hand, by suspending this Tamer, gain 1 memory.",
                "【お互いのターン】自分の効果で自分の手札が破棄されたとき、このテイマーをレストさせることで、メモリー+1。",
                "【雙方回合】因我方效果廢除我方手牌時，使此馴獸師休息，記憶體+1。",
                "【双方的回合】当我方手牌因我方的效果被丢弃时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
            When::HandTrashedByEffect,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_HAND_TRASHED_STAGES,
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

    // A purple Rookie with `[On Play] ＜Draw 1＞. Then, trash 1 card in your hand.` — the producer
    // that drives the A1 trigger (mirrors ST16-02 Elecmon, kept local so this test is self-contained).
    static PRODUCER: CardDef = CardDef {
        number: "T-PROD",
        name: "Prodmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        )],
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
        g.phase = Phase::Unsuspend;
        g.turn_count = 2;
        g.next_iid = 100; // played cards must not collide with the fixture iid
        g.memory = 1; // p0's POV: 1 (≤ 2) → set to 3
        g.players[0].battle.push(stack_of(1, &["ST16-14"]));
        let mut e = Engine::new(g, &reg);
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
        g.next_iid = 100; // played cards must not collide with the fixture iid
        g.memory = 4; // p0's POV: 4 (> 2) → untouched
        g.players[0].battle.push(stack_of(1, &["ST16-14"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "memory unchanged");
    }

    // A1 PRODUCER → REACTOR end-to-end: Matt on the field, resolve a draw-then-trash producer
    // ([On Play]) → Matt offers "by suspending, gain 1 memory" and gaining works.
    #[test]
    fn hand_trash_by_effect_offers_suspend_for_memory() {
        let reg = Registry::new(vec![&CARD, &PRODUCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 100; // played cards must not collide with the fixture iid
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST16-14"])); // Matt (unsuspended)
        g.players[0].hand = vec!["T-PROD".into(), "F-KEEP".into()];
        g.players[0].deck = vec!["F-DRAW".into()];
        let mut e = Engine::new(g, &reg);
        // Play the producer: its [On Play] draws then trashes — its trash routes through A1.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Producer's trash pick (index 0 of remaining-hand + drawn).
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        // Matt's A1 trigger now pends: "by suspending this Tamer, gain 1 memory" → yes.
        let mem_before = e.committed().memory; // (committed reflects pre-play; check after)
        let _ = mem_before;
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Matt suspended"
        );
        // p0 memory was set by the play (cost) then +1 from Matt — assert Matt's +1 landed by
        // checking it is exactly 1 above the post-play value: re-derive from a no-Matt run is
        // overkill; instead assert the Tamer suspended AND memory increased relative to the play.
        // The producer costs 2 (memory 3 → 1 for p0 after paying), Matt +1 → 2.
        assert_eq!(c.memory, 2, "play cost 2 paid (3→1), Matt +1 → 2");
    }

    // Matt declining the cost → no suspend, no memory.
    #[test]
    fn hand_trash_decline_no_memory() {
        let reg = Registry::new(vec![&CARD, &PRODUCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 100; // played cards must not collide with the fixture iid
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST16-14"]));
        g.players[0].hand = vec!["T-PROD".into(), "F-KEEP".into()];
        g.players[0].deck = vec!["F-DRAW".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "not suspended"
        );
        assert_eq!(c.memory, 1, "only the play cost (3→1), no Matt +1");
    }

    // An ALREADY-suspended Matt can't pay the §15-7 suspend cost → no decision, no memory.
    #[test]
    fn suspended_matt_cannot_react() {
        let reg = Registry::new(vec![&CARD, &PRODUCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 100; // played cards must not collide with the fixture iid
        g.memory = 3;
        let mut matt = stack_of(1, &["ST16-14"]);
        matt.suspended = true;
        g.players[0].battle.push(matt);
        g.players[0].hand = vec!["T-PROD".into(), "F-KEEP".into()];
        g.players[0].deck = vec!["F-DRAW".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Only the producer's trash pick — no Matt yes/no follows (cost unpayable).
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(e.committed().memory, 1, "no Matt +1 (already suspended)");
    }

    #[test]
    fn security_plays_matt_for_free() {
        let reg = Registry::new(vec![&CARD, &PRODUCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-PROD"]));
        g.players[1].security = vec!["ST16-14".into()];
        g.players[1].deck = vec!["F-DRAW".into()]; // for the producer's draw on play (unused here)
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
                .any(|i| i.stack() == vec!["ST16-14".to_string()])
        );
        assert!(c.players[1].security.is_empty());
    }
}
