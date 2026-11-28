//! EX1-066 Analog Youth（アナログの少年） — Tamer / White / play cost 2.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card among them to your
//!         hand. Trash the remaining cards.
//!         [All Turns] When one of your level 5 or higher Digimon with a digivolution card is
//!         deleted, you may suspend this Tamer. If you do, gain 1 memory, then hatch 1 Digi-Egg card
//!         to your Breeding Area if it's empty.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//! Q&A:
//!   Q3254: you may still suspend this Tamer and gain 1 memory even if your breeding area ISN'T empty
//!          — you just can't hatch a Digi-Egg in that case.
//!
//! References: §15-7, §15-8-3-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_066::SUSPEND_GATE;

/// "a Digimon card among them" — the `[On Play]` reveal-add predicate.
fn is_digimon_card(c: &impl CardFacts) -> bool {
    c.is_digimon_card()
}

fn on_play_reveal_three(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest(ctx, 3, is_digimon_card)
}

const ALL_TURNS_ON_LV5_DELETION_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // "one of YOUR level 5 or higher Digimon WITH a digivolution card is deleted."
        if !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.had_digivolution
                && m.facts
                    .as_ref()
                    .is_some_and(|f| f.is_digimon && f.level().matches(|l| l >= 5))
        }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7: the "by suspending this Tamer" cost is unavailable if it is already suspended.
        if is_suspended(ctx.game, me) {
            return false;
        }

        // Q3254: suspend + gain 1 memory always; HatchDigiEgg self-gates on an empty breeding area.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::IfYouDo(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![
                Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                },
                Op::HatchDigiEgg {
                    player: ctx.controller,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX1-066",
    name: "アナログの少年",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card among them to your hand. Trash the remaining cards.",
                "【登場時】自分のデッキの上から3枚オープンする。その中のデジモンカード1枚を手札に加える。残ったカードは破棄する。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張數碼寶貝卡加入手牌。廢除其餘卡片。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张数码宝贝卡牌加入手牌。剩余的卡牌丢弃。",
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
                "[All Turns] When one of your level 5 or higher Digimon with a digivolution card is deleted, you may suspend this Tamer. If you do, gain 1 memory, then hatch 1 Digi-Egg card to your Breeding Area if it's empty.",
                "【お互いのターン】進化元を持つLv.5以上の自分のデジモンが消滅したとき、このテイマーをレストできる。そうしたとき、メモリーを+1し、空いている自分の育成エリアにデジタマカード1枚を孵化させる。",
                "【雙方回合】我方持有進化元的Lv.5以上數碼寶貝消滅時，可以使此馴獸師休息。同時，記憶體+1，並在我方育成區空位孵化1張數碼蛋卡片。",
                "【双方的回合】当我方持有进化源的Lv.5或更高等级的数码宝贝被消灭时，可以将此驯兽师转换为休息状态。那样做时，内存值+1，并在我方空闲的养成区中孵化1张数码蛋卡牌。",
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
                run: |ctx| on_play_reveal_three(ctx),
            },
        ),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ALL_TURNS_ON_LV5_DELETION_STAGES,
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

    static DIGI: CardDef = CardDef {
        number: "T-DIGI",
        name: "Digimon Card",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Opt",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A Lv.5 own Digimon (the deleted host — WITH a digivolution card under it).
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(1000), // low so a §17 rule check can delete it via a DP debuff
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent Digimon that can suspend then delete our Lv.5 via a -DP main effect.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    // Delete the Lv.5 host (iid 2) directly.
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: _ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &DIGI, &OPT, &LV5, &UNDER, &KILLER, &EGG])
    }

    // [On Play]: reveal 3, add a Digimon to hand, trash the rest.
    #[test]
    fn on_play_reveals_three_adds_a_digimon() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 1;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX1-066".into()];
        // Top 3 (Vec tail = top): a Digimon on top, then two Options.
        g.players[0].deck = vec!["T-OPT".into(), "T-OPT".into(), "T-DIGI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Indices(vec![0])); // add the sole Digimon
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DIGI"),
            "Digimon added to hand"
        );
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-OPT").count() == 2,
            "rest trashed"
        );
    }

    // [All Turns]: our Lv.5 (with a digivolution card) is deleted → pay the gate → suspend + 1 memory
    // + hatch (breeding empty). Q3254 path (empty) hatches an egg.
    #[test]
    fn lv5_with_dvc_deletion_suspends_gains_memory_and_hatches() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1; // [All Turns] — opponent's turn
        g.turn_count = 4;
        g.phase = Phase::Main;
        g.memory = -3; // on p1's side so the opponent may act
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-066"])); // Analog Youth (unsuspended)
        // The Lv.5 host: top = Lv.5, under = a digivolution card (so had_digivolution == true).
        g.players[0].battle.push(inst(2, &["T-UNDER", "T-LV5"]));
        g.players[0].egg_deck = vec!["T-EGG".into()]; // breeding empty + egg available
        g.players[1].battle.push(inst(9, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(SUSPEND_GATE.text()))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(SUSPEND_GATE.text()) =>
                {
                    saw_gate = true;
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_gate,
            "the suspend gate was offered on a Lv.5-with-dvc deletion"
        );
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert!(tamer.suspended, "Analog Youth suspended (the cost)");
        assert!(
            !c.players[0].breeding.is_empty(),
            "an egg was hatched (breeding was empty)"
        );
    }

    // A deleted Lv.5 with NO digivolution card does not trigger the box.
    #[test]
    fn lv5_without_dvc_does_not_trigger() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1;
        g.turn_count = 4;
        g.phase = Phase::Main;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-066"]));
        g.players[0].battle.push(inst(2, &["T-LV5"])); // no digivolution card under
        g.players[1].battle.push(inst(9, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            assert_ne!(
                d.prompt.label.as_ref(),
                Some(SUSPEND_GATE.text()),
                "no gate without a dvc"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let tamer = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert!(!tamer.suspended, "the Tamer stayed unsuspended");
    }

    // box #2 [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-UNDER"])); // attacker
        g.players[0].security = vec!["EX1-066".into()];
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
                .any(|i| i.stack() == vec!["EX1-066".to_string()]),
            "the Tamer entered the field for free from security"
        );
    }
}
