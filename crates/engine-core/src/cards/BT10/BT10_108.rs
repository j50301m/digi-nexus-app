//! BT10-108 Death the Cannon（デス・ザ・キャノン） — Purple Option, play cost 8.
//! Effect: When this card is trashed from your deck, return it to your hand.
//!         [Main] Delete 1 of your opponent's level 6 or lower Digimon. If there are 10 or more cards
//!         in your trash, add 1 to the maximum level of the Digimon you can delete with this effect.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_108::DELETE_PICK;

/// `When::WhenTrashedFromDeck` (`ActiveAt::Deck`): return the just-milled copy of this card to hand.
fn when_trashed_from_deck(ctx: &Ctx) -> RunResult {
    let Some(idx) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: ctx.controller,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

/// `[Main]` / `[Security]`: delete 1 opponent Digimon of level ≤ 6 (≤ 7 if your trash has 10+).
fn main_delete(ctx: &Ctx) -> RunResult {
    let cap = if ctx.game.trash_len(ctx.controller) >= 10 {
        7
    } else {
        6
    };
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
    number: "BT10-108",
    name: "デス・ザ・キャノン",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(8),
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
                "[Main] Delete 1 of your opponent's level 6 or lower Digimon. If there are 10 or more cards in your trash, add 1 to the maximum level of the Digimon you can delete with this effect.",
                "【メイン】Lv.6以下の相手のデジモン1体を消滅させる。自分のトラッシュが10枚以上のとき、この効果で選べるLv.を+1する。",
                "【主要】消滅對方1隻Lv.6以下的數碼寶貝。我方廢卡區有10張卡片以上時，使用此效果可以選擇的Lv.+1。",
                "【主要】消灭对方1只等级不高于Lv.6的数码宝贝。当我方的废弃区中有10张或更多卡牌时，通过此效果可以选择的Lv.+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from your deck, return it to your hand.",
                "このカードがデッキから破棄されたとき、このカードを手札に戻す。",
                "這張卡片從卡組中被廢除時，將這張卡片放回手牌。",
                "当此卡牌从卡组中被丢弃时，将此卡牌放回到手牌中。",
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
                run: |ctx| when_trashed_from_deck(ctx),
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
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FOE7: CardDef = CardDef {
        number: "T-F7",
        name: "Sevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] under 10 trash: deletes a Lv.6, not a Lv.7.
    #[test]
    fn main_deletes_lv6_not_lv7_under_ten_trash() {
        let reg = Registry::new(vec![&CARD, &PUR, &FOE6, &FOE7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-108".into()];
        g.players[0].battle.push(inst(1, "T-PUR")); // §4-22 colour
        g.players[1].battle.push(inst(10, "T-F6")); // Lv.6 → deletable
        g.players[1].battle.push(inst(11, "T-F7")); // Lv.7 → not (cap 6)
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
                        "cap 6 excludes Lv.7"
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
            "Lv.6 deleted"
        );
    }

    // [Main] with 10+ trash: cap rises to 7 → a Lv.7 becomes deletable.
    #[test]
    fn main_deletes_lv7_with_ten_trash() {
        let reg = Registry::new(vec![&CARD, &PUR, &FOE7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-108".into()];
        g.players[0].battle.push(inst(1, "T-PUR"));
        g.players[0].trash = (0..10).map(|i| format!("J{i}")).map(Into::into).collect(); // 10 in trash → cap 7
        g.players[1].battle.push(inst(11, "T-F7"));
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
            "Lv.7 deletable with 10+ trash"
        );
    }

    // When milled from the deck, this card returns to the hand (Q2038: mill only).
    #[test]
    fn returns_to_hand_when_milled() {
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
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-MILLER"));
        g.players[0].deck = vec!["BT10-108".into()]; // top of deck (tail) → milled
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT10-108"),
            "milled card returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT10-108"),
            "not left in the trash"
        );
    }

    // [Security]: runs the [Main] delete.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &PUR, &FOE6]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-PUR")); // p1 attacker
        g.players[1].battle.push(inst(10, "T-F6"));
        g.players[0].security = vec!["BT10-108".into()];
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
            "[Security] deleted the Lv.6"
        );
    }
}
