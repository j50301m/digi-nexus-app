//! EX2-071 Death Slinger（デススリンガー） — Option / Purple / play cost 4.
//! [Effect]
//!   When this card is trashed from your deck, gain 1 memory.
//!   [Main] Delete 1 of your opponent's level 4 or lower Digimon. For every 10 cards in your trash,
//!     add 1 to the maximum level of the Digimon you can choose with this effect.
//! [Security]
//!   [Security] Activate this card's [Main] effect.
//! Q&A:
//!   Q3361 — the "when trashed from deck" effect fires only on a genuine mill (not a reveal / search /
//!           look-at) — the engine's `DeckTrashed` dispatch already gates this.
//!
//! - box0 `When::WhenTrashedFromDeck` (`ActiveAt::Deck` self-in-deck reactor): `Op::GainMemory { 1 }`.
//! - box1 `[Main]` / box2 `[Security]` share ONE run (BT10-108 idiom): delete 1 opponent Digimon of
//!   level ≤ `4 + floor(trash/10)`. The cap is read at resolution; for a `[Main]` use the Option is
//!   still in hand (not yet trashed, §9-1-5), so its own copy is NOT counted (Q1278 family).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_071::DELETE_PICK;

/// `When::WhenTrashedFromDeck` (`ActiveAt::Deck`): gain 1 memory.
fn when_milled(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[Main]` / `[Security]`: delete 1 opponent Digimon of level ≤ `4 + floor(trash/10)`.
fn main_delete(ctx: &Ctx) -> RunResult {
    let trash = ctx.game.trash_len(ctx.controller);
    let cap = (4 + trash / 10).min(u8::MAX as usize) as u8;
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(cap),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-071",
    name: "デススリンガー",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's level 4 or lower Digimon. For every 10 cards in your trash, add 1 to the maximum level of the Digimon you can choose with this effect.",
                "【メイン】Lv.4以下の相手のデジモン1体を消滅させる。自分のトラッシュ10枚ごとに、この効果で選べるLv.を+1する。",
                "【主要】消滅對方1隻Lv.4以下的數碼寶貝。我方廢卡區每有10張卡片，使用此效果可以選擇的Lv.+1。",
                "【主要】消灭对方1只等级不高于Lv.4的数码宝贝。我方的废弃区中每有10张卡牌，通过此效果可以选择的Lv.+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from your deck, gain 1 memory.",
                "このカードがデッキから破棄されたとき、メモリー+1。",
                "這張卡片從卡組中被廢除時，記憶體+1。",
                "当此卡牌从卡组中被丢弃时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Deck,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_milled(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUR: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-F4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] under 10 trash: deletes a Lv.4, not a Lv.5.
    #[test]
    fn main_deletes_lv4_not_lv5_under_ten_trash() {
        let reg = Registry::new(vec![&CARD, &PUR, &FOE4, &FOE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["EX2-071".into()];
        g.players[0].battle.push(inst(1, "T-PUR")); // §4-22 colour
        g.players[1].battle.push(inst(10, "T-F4"));
        g.players[1].battle.push(inst(11, "T-F5"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "cap 4 excludes Lv.5"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 deleted"
        );
    }

    // [Main] with 10+ trash: cap rises to 5 → a Lv.5 becomes deletable.
    #[test]
    fn main_deletes_lv5_with_ten_trash() {
        let reg = Registry::new(vec![&CARD, &PUR, &FOE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["EX2-071".into()];
        g.players[0].battle.push(inst(1, "T-PUR"));
        g.players[0].trash = (0..10).map(|i| format!("J{i}")).map(Into::into).collect();
        g.players[1].battle.push(inst(11, "T-F5"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 deletable with 10 trash"
        );
    }

    // When milled from the deck: gain 1 memory.
    #[test]
    fn milled_gains_memory() {
        fn mill_one(ctx: &Ctx) -> RunResult {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashTopDeck {
                    player: ctx.controller,
                    n: 1,
                },
            ]))
        }
        static MILLER: CardDef = CardDef {
            number: "T-MILLER",
            name: "Miller",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| mill_one(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-MILLER"));
        g.players[0].deck = vec!["EX2-071".into()]; // milled
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        assert_eq!(e.committed().memory, 1, "gained 1 memory on the mill");
    }

    // [Security]: runs the [Main] delete.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &PUR, &FOE4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-PUR")); // p1 attacker
        g.players[1].battle.push(inst(10, "T-F4"));
        g.players[0].security = vec!["EX2-071".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] deleted the Lv.4"
        );
    }
}
