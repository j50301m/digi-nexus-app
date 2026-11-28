//! BT14-100 Pummel Whack（覇王拳） — Option / Purple / play 3
//! [Effect]
//!   When one of your effects trashes this card in your hand, ＜Draw 1＞.
//!   [Main] Delete 1 of your opponent's level 4 or lower Digimon.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect.
//! Q&A: (no official Q&A). effect[0] is a SELF-IN-TRASH reactor (`When::HandTrashedByEffect`,
//!   `ActiveAt::Hand`, the BT6-078 family): when one of the controller's effects trashes THIS card
//!   from the hand, the just-trashed copy mandatorily ＜Draw 1＞. effect[1]/[2] = the [Main]/[Security]
//!   delete of 1 opponent Lv≤4 Digimon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_100::DELETE_PICK;

/// effect[0] (self-in-trash reactor): when one of your effects trashes THIS card in your hand,
/// ＜Draw 1＞ (mandatory). The event already scoped the trashing player; this run only fires for the
/// controller's own hand-trash (the `ActiveAt::Hand` dispatch over the just-trashed cards).
fn self_trashed_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

fn main_delete_le4(ctx: &Ctx) -> RunResult {
    // "Delete 1 of your opponent's level 4 or lower Digimon." (mandatory when a target exists)
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-100",
    name: "覇王拳",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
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
                "[Main] Delete 1 of your opponent's level 4 or lower Digimon.",
                "【メイン】Lv.4以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻Lv.4以下的數碼寶貝。",
                "【主要】消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "before-timing-header",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When one of your effects trashes this card in your hand, ＜Draw 1＞.",
                "自分の効果でこのカードが手札から破棄されたとき、≪1ドロー≫。",
                "因我方的效果而使這張卡片從手牌中被廢除時，《1抽》。",
                "当此卡牌因我方的效果从手牌中被丢弃时，《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::TrashedByEffect,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_trashed_draw(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_le4(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_delete_le4(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE4: CardDef = CardDef {
        number: "T-FOE4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-FOE5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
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
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: delete 1 opponent Lv≤4 (a Lv.5 is not a legal target).
    #[test]
    fn main_deletes_le4() {
        let reg = Registry::new(vec![&CARD, &PUR, &FOE4, &FOE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-PUR")); // purple §4-22 colour
        g.players[0].hand = vec!["BT14-100".into()];
        g.players[1].battle.push(inst(10, "T-FOE4")); // Lv.4 — legal
        g.players[1].battle.push(inst(11, "T-FOE5")); // Lv.5 — NOT legal
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv≤4 is legal"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 survived"
        );
    }

    // self-in-trash reactor: an effect that trashes Pummel Whack from hand → ＜Draw 1＞.
    #[test]
    fn self_trashed_from_hand_draws() {
        // A p0 [Main] effect that trashes the controller's hand card at index 0 (Pummel Whack).
        static TRASHER: CardDef = CardDef {
            number: "T-TRSH",
            name: "Trashmon",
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
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashFromHand {
                                player: ctx.controller,
                                indices: vec![0],
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-TRSH"));
        g.players[0].hand = vec!["BT14-100".into()]; // index 0 — gets trashed by the effect
        g.players[0].deck = vec!["T-FILL".into(); 5]; // draw fuel
        let hand_before_after_trash = 0; // hand becomes empty after the trash, then +1 from the draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // Pummel Whack reached the trash, and the self-in-trash ＜Draw 1＞ fired (hand = 1 drawn card).
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT14-100".to_string()),
            "Pummel Whack trashed from hand"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before_after_trash + 1,
            "the self-in-trash ＜Draw 1＞ fired"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK100",
        name: "Attackmon100",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [Security]: activate the [Main] effect — delete 1 opponent Lv≤4 Digimon.
    #[test]
    fn security_activates_main_delete_le4() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &FOE4, &FOE5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-ATK100"));
        g.players[1].battle.push(inst(10, "T-FOE4")); // Lv.4 — legal target from p0's view
        g.players[0].security = vec!["BT14-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the [Security] activation deleted the Lv.4 opponent Digimon"
        );
    }
}
