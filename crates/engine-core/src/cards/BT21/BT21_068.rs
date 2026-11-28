//! BT21-068 Growlmon（グラウモン） — Purple/Red Digimon, Lv.4, DP 5000, play cost 5, Champion, Virus,
//! [Dark Dragon].
//! Digivolve: Purple/Red Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Guilmon] in name: Cost 2
//!         [On Play] [When Digivolving] Delete 1 of your opponent's Digimon with 4000 DP or less. If
//!           this effect didn't delete, trash the top 2 cards of your deck.
//! Inherited: [On Deletion] Gain 1 memory.
//! Security: (none)
//! Q4575/Q4576: an eligible target must be chosen; a protected target that survives still
//! satisfies the no-deletion condition.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_068::DELETE_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let cap = CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus());
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?;
    // "If this effect didn't delete" — read from the applied report → trash the top 2 of your deck.
    delete_or_else(ctx, target, move |ctx| {
        Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 2,
        }]))
    })
}

fn on_deletion_gain(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-068",
    name: "グラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Guilmon] in name: Cost 2 (any colour).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("ギルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 1 memory.",
                "【消滅時】メモリー+1。",
                "【消滅時】記憶體+1。",
                "【消灭时】内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with 4000 DP or less. If this effect didn't delete, trash the top 2 cards of your deck.",
                "【登場時】【進化時】DP4000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、自分のデッキの上から2枚破棄する。",
                "【登場時】【進化時】消滅對方1隻DP值4000以下的數碼寶貝。若以此效果沒有消滅，從我方卡組最上面廢除2張卡片。",
                "【登场时】【进化时】消灭对方1只DP不高于4000的数码宝贝。若通过此效果没有消灭，则丢弃我方卡组最上方的2张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_gain(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000), // = cap, eligible
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000), // above cap → not eligible
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &BASE3, &WEAK, &BIG])
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert_eq!(CARD.digivolve[2].name, Some("ギルモン"));
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [On Play] with a ≤4000 opponent → mandatory delete (deck untouched).
    #[test]
    fn deletes_low_dp_target() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-068".into()];
        g.players[0].deck = vec!["T-B3".into(), "T-B3".into(), "T-B3".into()];
        g.players[1].battle.push(inst(10, &["T-WK"]));
        let deck_before = 3;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤4000 opp deleted"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before,
            "deck untouched (it deleted)"
        );
    }

    // [When Digivolving] with a ≤4000 opponent → mandatory delete (separate effect slot from
    // [On Play]'s identical body).
    #[test]
    fn when_digivolving_deletes_low_dp_target() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].hand = vec!["BT21-068".into()];
        g.players[0].deck = vec!["T-B3".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-WK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤4000 opp deleted on digivolve"
        );
    }

    // inherited [On Deletion]: a buried Growlmon gains 1 memory when the carrier is deleted.
    #[test]
    fn inherited_on_deletion_gains_memory() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE3, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 acts, deleting p0's carrier
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-068", "T-B3"])); // Growlmon buried under a carrier
        g.players[1].battle.push(inst(2, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "gained 1 memory when the carrier was deleted"
        );
    }

    // [On Play] with NO eligible target → trash the top 2 of the deck.
    #[test]
    fn no_target_trashes_top_two() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-068".into()];
        g.players[0].deck = vec!["T-B3".into(), "T-B3".into(), "T-B3".into()];
        g.players[1].battle.push(inst(10, &["T-BG"])); // 6000 > cap
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "big opp untouched"
        );
        assert_eq!(c.players[0].deck.len(), 1, "top 2 of deck trashed");
        assert_eq!(c.players[0].trash.len(), 2);
    }

    // (Q4576 / Q1814's family): the only ≤4000 target can't be deleted by effects — the
    // pick is still mandatory (Q4575), the deletion is prevented, and "this effect didn't delete"
    // is read from the applied report ⇒ the top 2 of your deck are trashed.
    #[test]
    fn fallback_trashes_top_two_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE3, &IMMUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-068".into()];
        g.players[0].deck = vec!["T-B3".into(), "T-B3".into(), "T-B3".into()];
        g.players[1].battle.push(inst(10, &["T-IMM"])); // 4000 ⇒ eligible, but immune
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune ≤4000 foe is still offered");
                    saw_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_pick,
            "the delete pick is mandatory even though the target is immune"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the target was chosen but not deleted ⇒ top 2 of the deck trashed"
        );
        assert_eq!(c.players[0].trash.len(), 2);
    }
}
