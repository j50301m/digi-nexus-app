//! BT8-094 Digimon Emperor（デジモンカイザー） — White Tamer, play cost 3.
//! Effect: [All Turns] When one of your opponent's level 5 or lower Digimon is deleted, you may
//!           suspend this Tamer to ＜Draw 1＞. (Draw 1 card from your deck.)
//!         [Opponent's Turn] When one of your opponent's level 3 Digimon is moved from their breeding
//!           area to their battle area, gain 2 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: Q1769, Q1770, §15-7, §6-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_094::SUSPEND_GATE;

const ON_OPPONENT_LOW_LEVEL_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !ctx.event.deletions().iter().any(|m| {
            m.owner != ctx.controller
                && m.facts
                    .as_ref()
                    .is_some_and(|f| f.is_digimon && f.level().matches(|l| l <= 5))
        }) {
            return false;
        }

        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

fn on_opponent_lv3_moves(ctx: &Ctx) -> RunResult {
    let Event::MovedToBattle { iid, owner } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [Opponent's Turn] + "one of your OPPONENT's": the move is the opponent's, on the opponent's turn.
    if ctx.game.turn() == ctx.controller || owner == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "level 3 Digimon" — the MOVED Digimon's current top is exactly level 3.
    let is_lv3 = top_card_def(ctx.game, ctx.registry, iid)
        .map_or(CardNumber::ABSENT, |d| d.effective_level())
        == 3;
    if !is_lv3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-094",
    name: "デジモンカイザー",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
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
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your opponent's level 5 or lower Digimon is deleted, you may suspend this Tamer to ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【お互いのターン】Lv.5以下の相手のデジモンが消滅したとき、このテイマーをレストさせることで、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【雙方回合】對方Lv.5以下的數碼寶貝消滅時，使此馴獸師休息，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【双方的回合】当对方等级不高于Lv.5的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When one of your opponent's level 3 Digimon is moved from their breeding area to their battle area, gain 2 memory.",
                "【相手のターン】Lv.3の相手のデジモンが育成エリアからバトルエリアに移動したとき、メモリー+2。",
                "【對方回合】對方Lv.3的數碼寶貝從育成區移動到戰鬥區時，記憶體+2。",
                "【对方的回合】当对方Lv.3的数码宝贝从养成区中移动至战斗区时，内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_OPPONENT_LOW_LEVEL_DELETED_STAGES,
            },
        ),
        Effect::new(
            When::WhenDigimonMovesToBattle,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_opponent_lv3_moves(ctx),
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

    // A Lv.5 opponent Digimon (≤5 → eligible for effect[0]).
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A Lv.6 opponent Digimon (>5 → NOT eligible for effect[0]).
    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A Lv.3 Digimon (for the move box).
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 Digimon (move box negative).
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The attacker that deletes the Lv.5/Lv.6 in battle.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // A helper whose [Main] moves a breeding Digimon to battle (the BT5-044 idiom).
    static MOVE_TRIGGER: CardDef = CardDef {
        number: "T-TRIG",
        name: "Trigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveBreedingToBattle {
                            player: ctx.controller,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[0]: an opponent's Lv.5 Digimon is deleted in battle → suspend the Emperor, draw 1.
    #[test]
    fn opponent_low_level_deletion_lets_emperor_suspend_and_draw() {
        let reg = Registry::new(vec![&CARD, &LV5, &BIG]);
        let mut g = Game::new();
        g.turn = 0; // your turn: your BIG attacks the opponent's suspended Lv.5 and deletes it
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-094"], false)); // the Emperor (unsuspended)
        let mut atk = inst(2, &["T-BIG"], false); // your 13000 attacker
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].deck = vec!["T-LV5".into(); 2];
        g.players[1].battle.push(inst(10, &["T-L5"], true)); // opponent's suspended Lv.5
        let deck_before = 2;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // suspend the Emperor to draw
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the Emperor offered its gate when an opponent Lv.5 was deleted"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Lv.5 was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Emperor suspended"
        );
        assert!(c.players[0].deck.len() < deck_before, "drew 1 card");
    }

    // effect[0] negative: an opponent's Lv.6 deletion does NOT open the window (>5).
    #[test]
    fn opponent_lv6_deletion_does_not_offer() {
        let reg = Registry::new(vec![&CARD, &LV6, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-094"], false));
        let mut atk = inst(2, &["T-BIG"], false); // 13000 > the 12000 Lv.6
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].deck = vec!["T-L6".into(); 2];
        g.players[1].battle.push(inst(10, &["T-L6"], true)); // suspended Lv.6 (12000)
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            gates, 0,
            "an opponent Lv.6 deletion does not open the window"
        );
    }

    // effect[1]: on the opponent's turn, their Lv.3 moves breeding→battle → gain 2 memory.
    #[test]
    fn opponent_lv3_move_gains_two_memory() {
        let reg = Registry::new(vec![&CARD, &LV3, &MOVE_TRIGGER]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // deep on p1's side so p1 can act; gain lands on p0's view
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-094"], false)); // the Emperor (p0)
        g.players[1].battle.push(inst(3, &["T-TRIG"], false)); // p1's move driver
        g.players[1].breeding.push(inst(2, &["T-L3"], false)); // p1's Lv.3 in breeding
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the opponent Lv.3 moved to battle"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before + 2,
            "p0 gained 2 memory"
        );
    }

    // effect[1] negative: an opponent's Lv.4 move does NOT trigger (not level 3).
    #[test]
    fn opponent_lv4_move_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &LV4, &MOVE_TRIGGER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-094"], false));
        g.players[1].battle.push(inst(3, &["T-TRIG"], false));
        g.players[1].breeding.push(inst(2, &["T-L4"], false)); // Lv.4 (not 3)
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            mem_before,
            "no memory gained for a Lv.4 move"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-BIG"], false));
        g.players[1].security = vec!["BT8-094".into()];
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
            e.committed().players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT8-094")),
            "Digimon Emperor was played from security for free"
        );
    }
}
