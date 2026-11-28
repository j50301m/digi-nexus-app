//! ST21-12 Joe Kido & Mimi Tachikawa（城戸丈＆太刀川ミミ） — Blue/Green Tamer, play cost 3, [ADVENTURE].
//! Effect: [Start of Your Main Phase] If you have a Digimon with the [ADVENTURE] trait, gain
//!         1 memory.
//!         [Your Turn] When any Digimon cards with the [ADVENTURE] trait would be played from
//!         your hand, by suspending this Tamer, reduce the play cost by 1.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//!
//! - effect[0] `[Start of Your Main Phase]` (`When::StartOf(Phase::Main)`, turn-player-only
//!   emit): gate on a battle-area Digimon with the [ADVENTURE] trait (the Tamer's OWN
//!   [ADVENTURE] trait does not satisfy "a Digimon with …"), then `Op::GainMemory +1`.
//!   The gain is sourced from THIS Tamer card, so it is exempt from ST21-02 Gomamon's G1
//!   memory-gain lock ("other than by Tamer effects") even with the lock on the opponent's
//!   side — covered by a cross-card test below.
//! - effect[1]: the M6 ST20-12/13 shared reducer (`common::adventure_play_discount`,
//!   `When::WouldBePlayed` immediate) with this card's own "Suspend …?" gate prompt.
//! - effect[2] `[Security]` plays the revealed Tamer for free (`Op::PlayThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_12::SUSPEND_GATE;

fn start_of_main(ctx: &Ctx) -> RunResult {
    // "If you have a Digimon with the [ADVENTURE] trait" — a battle-area field Digimon
    // (§4-3-1 incl. egg); this Tamer's own trait does not count.
    if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| {
        adventure(d, &crate::card_query::catalog::st21_12::TRAIT_EXACT_1)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST21-12",
    name: "城戸丈＆太刀川ミミ",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::ADVENTURE],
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
                "[Start of Your Main Phase] If you have a Digimon with the [ADVENTURE] trait, gain 1 memory.",
                "【自分のメインフェイズ開始時】特徴に「アドベンチャー」を持つ自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方擁有「大冒險」特徵的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在拥有“大冒险”特征的数码宝贝，则内存值+1。",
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
                "[Your Turn] When any Digimon cards with the [ADVENTURE] trait would be played from your hand, by suspending this Tamer, reduce the play cost by 1.",
                "【自分のターン】自分の手札から、特徴に「アドベンチャー」を持つデジモンカードが登場するとき、このテイマーをレストさせることで、支払う登場コスト-1。",
                "【我方回合】從我方手牌中，擁有「大冒險」特徵的數碼寶貝卡登場時，使此馴獸師休息，耗費登場消耗值-1。",
                "【我方的回合】当将要从我方的手牌中，登场拥有“大冒险”特征的数码宝贝卡牌时，可将此驯兽师转换为休息状态，并使需支付的登场费用-1。",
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
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::If {
                    condition: |ctx, _| {
                        adventure_play_discount_available(
                            ctx,
                            &crate::card_query::catalog::st21_12::TRAIT_EXACT_1,
                        )
                    },
                    then: &EffectStage::By(CostClause {
                        clause: CostClauseId::By(0),
                        offer: CostOffer::Optional(&SUSPEND_GATE),
                        payment: CostPlan::One(CostPart::SuspendSelf),
                        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(1)),
                    }),
                },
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

    // An [ADVENTURE] Digimon — the start-of-main gate satisfier and the reducer's played card.
    static ADV3: CardDef = CardDef {
        number: "T-ADV3",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A trait-less Digimon: must NOT satisfy the start-of-main gate.
    static PLAIN3: CardDef = CardDef {
        number: "T-PLN3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &ADV3, &PLAIN3])
    }

    #[test]
    fn start_of_main_gains_memory_with_adventure_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 2;
        g.players[0].battle.push(inst(1, "ST21-12", false));
        g.players[0].battle.push(inst(2, "T-ADV3", false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "gained 1 memory");
    }

    // No [ADVENTURE] Digimon: a trait-less Digimon plus the Tamer itself (whose OWN
    // [ADVENTURE] trait is not "a Digimon with the [ADVENTURE] trait") → no gain.
    #[test]
    fn start_of_main_no_gain_without_adventure_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 2;
        g.players[0].battle.push(inst(1, "ST21-12", false));
        g.players[0].battle.push(inst(2, "T-PLN3", false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 2, "no [ADVENTURE] Digimon → no gain");
    }

    // G1 cross-card: the opponent's ST21-02 Gomamon lock ("Your opponent can't gain memory
    // other than by Tamer effects") does NOT block this gain — its source is a Tamer card.
    #[test]
    fn start_of_main_gain_exempt_from_opponents_gomamon_lock() {
        let st21_02 = crate::cards::card("ST21-02").expect("ST21-02 registered");
        let reg = Registry::new(vec![&CARD, &ADV3, st21_02]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 2;
        g.players[0].battle.push(inst(1, "ST21-12", false));
        g.players[0].battle.push(inst(2, "T-ADV3", false));
        g.players[1].battle.push(inst(9, "ST21-02", false)); // the gainer's opponent holds the lock
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "a Tamer-sourced gain is exempt from the G1 lock"
        );
    }

    // M6 happy path: playing an [ADVENTURE] Digimon (cost 2) with the Tamer ready asks the
    // labeled gate; yes → the Tamer suspends and the play pays 1 instead of 2.
    #[test]
    fn reducer_yes_suspends_and_reduces_cost() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // deep on p0's side so paying never flips the turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(5, "ST21-12", false));
        g.players[0].hand = vec!["T-ADV3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("decision").prompt.label.as_ref(),
            Some(SUSPEND_GATE.text()),
            "the gate names this Tamer"
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "paid 2 - 1 = 1");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "the suspend cost was paid"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ADV3".to_string()]),
            "the Digimon was played"
        );
    }

    // M6 §15-7-2: declining pays the full cost and the Tamer stays ready.
    #[test]
    fn reducer_no_pays_full_cost() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(5, "ST21-12", false));
        g.players[0].hand = vec!["T-ADV3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand { player: 0, idx: 0 }
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(
            crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "full cost paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| !i.suspended),
            "no cost paid on decline"
        );
    }

    #[test]
    fn security_plays_the_tamer_for_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-ADV3", false));
        g.players[1].security = vec!["ST21-12".into()];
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
                .any(|i| i.stack() == vec!["ST21-12".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
        assert!(!c.players[1].trash.iter().any(|x| x == "ST21-12"));
    }
}
