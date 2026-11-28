//! BT6-107 Glaive Memory Boost!（グレイブ・メモリーブースト！！） — Purple Option, play cost 3.
//! Effect: [Main] Return 1 purple Digimon card from your trash to your hand. Then, place this card
//!         in your battle area.
//!         [Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You
//!         can't activate this effect the turn this card enters play.)
//!         ・Gain 2 memory.
//! Inherited: (none)
//! Security: [Security] Place this card in its owner's battle area.
//!
//! - Q1492: the place-in-battle still happens even with no purple Digimon in the trash to return
//!   (the return is a "you may"-flavoured but mandatory-when-possible pick; the place is unconditional).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_107::RETURN_PICK;

fn main_return_then_place(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Return 1 purple Digimon card from your trash to your hand" — mandatory when one exists.
    let filter = CardFilter::any()
        .card_type(CardType::Digimon)
        .color(Color::Purple);
    let picks =
        ctx.pick_zone_cards_prompt(ctx.controller, CardZone::Trash, filter, 1, 1, &RETURN_PICK)?;
    if let Some(&idx) = picks.first() {
        ops.push(Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Trash,
            indices: vec![idx],
        });
    }
    // "Then, place this card in your battle area." — Q1492: unconditional (even with nothing to return).
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

use crate::decision::prompt::catalog::bt6_107::DELAY_GATE;

const DELAY_GAIN_TWO_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the
        // run's first question.

        // §16-17: trashing this Option is the ＜Delay＞ activation cost; then gain 2 memory.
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
    number: "BT6-107",
    name: "グレイブ・メモリーブースト！！",
    card_type: CardType::Option,
    colors: &[Color::Purple],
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
                "【安防】将此卡牌置于战斗区。",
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
                "[Main] Return 1 purple Digimon card from your trash to your hand. Then, place this card in your battle area.",
                "【メイン】自分のトラッシュから、紫のデジモンカード1枚を手札に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方廢卡區中，將1張紫色的數碼寶貝卡放回手牌。之後，將此卡片放置在戰鬥區。",
                "【主要】从我方的废弃区中，将1张紫色的数码宝贝卡牌放回到手牌中。此后，将此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You can't activate this effect the turn this card enters play.)・Gain 2 memory.",
                "【メイン】≪ディレイ≫（バトルエリアのこのカードを破棄することで、以下の効果を発揮する。この効果はこのカードを置いたターンには発揮できない）・メモリーを+2する。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・記憶體+2。",
                "【主要】≪延迟≫（可从战斗区中丢弃此卡牌，并发动以下效果。此效果不能在放置此卡牌的回合中发动）\n・内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_return_then_place(ctx),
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

    static PURPLE_DIGI: CardDef = CardDef {
        number: "T-PD",
        name: "Purpledig",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // §4-22 colour source: a purple Digimon for p0 so this purple Option can be USED. Distinct
    // from the trash cards so it never shifts the return-pick candidate indexing.
    static PURPLE_SRC: CardDef = CardDef {
        number: "T-PSRC",
        name: "Purplesrc",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE_DIGI: CardDef = CardDef {
        number: "T-BD",
        name: "Bluedig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: return a purple Digimon from trash, then place the Option in the battle area.
    #[test]
    fn main_returns_purple_then_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &PURPLE_DIGI, &BLUE_DIGI, &PURPLE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT6-107".into()];
        g.players[0].battle.push(stack_of(1, &["T-PSRC"])); // purple colour source for §4-22
        g.players[0].trash = vec!["T-BD".into(), "T-PD".into()]; // only the purple is eligible
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only the purple Digimon matches → index 0 of the candidate list.
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PD"),
            "purple Digimon returned"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-107")),
            "the Option was placed in the battle area"
        );
    }

    // Q1492: with NO purple Digimon in the trash, the place-in-battle still happens.
    #[test]
    fn main_places_even_with_empty_trash() {
        let reg = Registry::new(vec![&CARD, &PURPLE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT6-107".into()];
        g.players[0].battle.push(stack_of(1, &["T-PSRC"])); // purple colour source for §4-22
        // empty trash
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-107")),
            "placed in battle even with nothing to return (Q1492)"
        );
    }

    // ＜Delay＞: a placed Option (entered a previous turn) can be activated → trash it, gain 2.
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
            .push(stack_of(1, &["BT6-107"]).with_effect_placement()); // placed on a prior turn
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // the ＜Delay＞ gate
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was trashed by ＜Delay＞"
        );
        assert_eq!(c.memory, 2, "gained 2 memory");
    }

    // [Security]: place the Option in the owner's battle area.
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-OPP"]));
        g.players[0].security = vec!["BT6-107".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(e.events().iter().any(|event| matches!(
            event,
            ClientEvent::SecurityCardMoved {
                attack_id: Some(1),
                player: 0,
                card,
                to: Zone::BattleArea,
                to_iid: Some(50),
            } if card == "BT6-107"
        )));
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-107")),
            "the Option was placed in the battle area from security"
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
            .push(stack_of(1, &["BT6-107"]).with_effect_placement()); // placed on a prior turn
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
        assert!(!c.players[0].trash.iter().any(|x| x == "BT6-107"));
        assert_eq!(c.memory, 0, "no memory gained");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
