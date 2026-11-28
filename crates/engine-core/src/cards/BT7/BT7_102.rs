//! BT7-102 Dino Memory Boost!（ダイノ・メモリーブースト！！） — Green Option, play cost 3.
//! Effect: [Main] Suspend 1 of your opponent's Digimon. Then, place this card in your battle area.
//!         [Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You
//!         can't activate this effect the turn this card enters play.)
//!         ・Gain 2 memory.
//! Inherited: (none)
//! Security: [Security] Place this card in its owner's battle area.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_102::SUSPEND_PICK;

fn main_body(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) "Suspend 1 of your opponent's Digimon."
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    // (2) "Then, place this card in your battle area." (always)
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

use crate::decision::prompt::catalog::bt7_102::DELAY_GATE;

const DELAY_GAIN_TWO_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the
        // run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT7-102",
    name: "ダイノ・メモリーブースト！！",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in its owner's battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Suspend 1 of your opponent's Digimon. Then, place this card in your battle area.",
                "【メイン】相手のデジモン1体をレストさせる。その後、このカードをバトルエリアに置く。",
                "【主要】使對方1隻數碼寶貝休息。之後，將此卡片放置在戰鬥區。",
                "【主要】将对方的1只数码宝贝转换为休息状态。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You can't activate this effect the turn this card enters play.) ・Gain 2 memory.",
                "【メイン】≪ディレイ≫（バトルエリアのこのカードを破棄することで、以下の効果を発揮する。この効果はこのカードを置いたターンには発揮できない）・メモリーを+2する。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・記憶體+2。",
                "【主要】《延迟》（可从战斗区中丢弃此卡牌并发动以下效果。此效果无法在放置此卡牌的回合中发动）\n・内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_GAIN_TWO_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Digimon on the user's field satisfies §4-22 for this green Option.
    static USER_GREEN: CardDef = CardDef {
        number: "T-UG",
        name: "Usergreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: suspend an opponent Digimon, then place the Option in the battle area.
    #[test]
    fn main_suspends_then_places() {
        let reg = Registry::new(vec![&CARD, &USER_GREEN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-102".into()];
        g.players[0].battle.push(stack_of(1, &["T-UG"]));
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-102")),
            "placed in the battle area"
        );
    }

    // ＜Delay＞: a placed Option (prior turn) → trash it, gain 2.
    #[test]
    fn delay_trashes_and_gains_two() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-102"]).with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // the ＜Delay＞ gate
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "trashed by ＜Delay＞"
        );
        assert_eq!(c.memory, 2, "gained 2 memory");
    }

    // [Security]: place the Option in the owner's battle area.
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-FOE"]));
        g.players[0].security = vec!["BT7-102".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-102")),
            "placed in battle from security"
        );
    }

    // §15-7-4: declining the gate leaves the Option in the battle area and pays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-102"]).with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "BT7-102"));
        assert_eq!(c.memory, 0, "no memory gained");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
