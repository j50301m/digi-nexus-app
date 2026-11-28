//! BT9-091 Meiko Mochizuki（望月芽心） — Purple Tamer, play cost 3.
//! Effect: [On Play] You may reveal the top 3 cards of your deck. Add 1 purple or yellow Digimon card
//!           among them to your hand. Trash the rest.
//!         [All Turns] When you play a 2-color purple and yellow Digimon, you may suspend this Tamer
//!           to gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: §15-7, §2-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_091::REVEAL_GATE;
use crate::decision::prompt::catalog::bt9_091::SUSPEND_GATE;

/// A purple-OR-yellow Digimon card (PRINTED colours — revealed cards' effects don't activate).
fn purple_or_yellow_digimon(c: &impl CardFacts) -> bool {
    c.is_digimon_card() && (c.has_color(Color::Purple) || c.has_color(Color::Yellow))
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    // "You may reveal" — an optional reveal, labeled yes/no gate first.
    if !ctx.activation_gate(&REVEAL_GATE)? {
        return Ok(Outcome::Nothing);
    }
    reveal_add_one_trash_rest(ctx, 3, purple_or_yellow_digimon)
}

fn when_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "when YOU play …": the play must be on the controller's side.
        if player != ctx.controller {
            return false;
        }
        // "a 2-color purple and yellow Digimon" — the played card's CURRENT colours: exactly the
        // purple+yellow pair (§2-2; a recolour changes the answer).
        let played_ok = top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.is_digimon())
            && {
                let cols = ctx.game.effective_colors(ctx.registry, iid);
                cols.len() == 2 && cols.contains(&Color::Purple) && cols.contains(&Color::Yellow)
            };
        if !played_ok {
            return false;
        }
        true
    })
}

const WHEN_PLAYED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / locked.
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
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-091",
    name: "望月芽心",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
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
                "[On Play] You may reveal the top 3 cards of your deck. Add 1 purple or yellow Digimon card among them to your hand. Trash the rest.",
                "【登場時】自分のデッキの上から3枚オープンできる。その中の紫か黄のデジモンカード1枚を手札に加える。残りは破棄する。",
                "【登場時】可以從我方卡組最上面翻開3張卡片。將其中1張紫色或黃色的數碼寶貝卡加入手牌。廢除其餘卡片。",
                "【登场时】可以翻开我方卡组最上方的3张卡牌。将其中的1张紫色或黄色数码宝贝卡牌加入手牌。剩余的卡牌丢弃。",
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
                "[All Turns] When you play a 2-color purple and yellow Digimon, you may suspend this Tamer to gain 1 memory.",
                "【お互いのターン】紫と黄2色の自分のデジモンが登場したとき、このテイマーをレストさせることで、メモリー+1。",
                "【雙方回合】我方紫色和黃色的2色數碼寶貝登場時，使此馴獸師休息，記憶體+1。",
                "【双方的回合】当我方颜色为紫色和黄色的2色数码宝贝登场时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(when_played_trigger)),
                stages: &WHEN_PLAYED_STAGES,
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

    static PURPLE_DIGI: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 2-color purple/yellow Lv.3 Digimon (cheap to play, the WhenPlayed trigger).
    static PY_PAIR: CardDef = CardDef {
        number: "T-PY",
        name: "Pymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A mono-purple Lv.3 Digimon (does NOT open the WhenPlayed window).
    static MONO_PURPLE: CardDef = CardDef {
        number: "T-MP",
        name: "Monopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [On Play]: accept the reveal → add a purple Digimon, trash the rest.
    #[test]
    fn on_play_reveals_adds_purple_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &PURPLE_DIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT9-091".into()];
        // revealed top 3 = PURPLE(o0), FILLER(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-PUR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the reveal
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PUR".to_string()),
            "purple Digimon added"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "rest trashed"
        );
    }

    // [On Play]: decline the reveal → nothing happens.
    #[test]
    fn on_play_decline_reveal_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PURPLE_DIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT9-091".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-PUR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // decline everything
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.is_empty(),
            "declined: nothing revealed/trashed"
        );
        assert_eq!(c.players[0].deck.len(), 3, "deck untouched");
    }

    // [All Turns]: playing a 2-color purple/yellow Digimon → suspend the Tamer, +1 memory.
    #[test]
    fn play_purple_yellow_pair_suspends_tamer_for_memory() {
        let reg = Registry::new(vec![&CARD, &PY_PAIR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-091")); // Tamer
        g.players[0].hand = vec!["T-PY".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
        // played for 0 → memory unchanged by the play; +1 from the trigger.
        assert!(crate::memory_from(c, 0) > before, "gained memory");
    }

    // An aura that makes every friendly card ALSO yellow on the board (§2-2, the Q1728
    // "gained colour" — a current fact the print cannot see).
    static YELLOW_AURA: CardDef = CardDef {
        number: "T-AURA-Y",
        name: "Yellow Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Yellow)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "a 2-color purple and yellow Digimon" is judged by the played card's
    // CURRENT colours. A printed mono-purple Digimon the board also makes yellow IS purple+yellow
    // — the suspend window opens. (The printed read saw mono-purple and stayed silent.)
    #[test]
    fn play_a_purple_digimon_that_is_also_yellow_by_board_effect_offers() {
        let reg = Registry::new(vec![&CARD, &MONO_PURPLE, &YELLOW_AURA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-091"));
        g.players[0].battle.push(on_field(2, "T-AURA-Y"));
        g.players[0].hand = vec!["T-MP".into()]; // printed mono-PURPLE
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("tamer")
                .suspended,
            "the played Digimon is purple+yellow NOW, so Meiko's window opened"
        );
        assert!(crate::memory_from(c, 0) > before);
    }

    // [All Turns]: playing a MONO-purple Digimon does NOT open the window.
    #[test]
    fn play_mono_purple_does_not_offer() {
        let reg = Registry::new(vec![&CARD, &MONO_PURPLE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-091"));
        g.players[0].hand = vec!["T-MP".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "a mono-purple play never opens the suspend window"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT9-091".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-091")),
            "Meiko was played from security for free"
        );
    }
}
