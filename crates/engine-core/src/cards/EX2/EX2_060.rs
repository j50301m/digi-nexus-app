//! EX2-060 Rika Nonaka（牧野留姫） — Yellow Tamer, play cost 4.
//! Effect:
//!   [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!   [Your Turn] When you attack with a Digimon with [Renamon], [Kyubimon], [Taomon], or
//!             [Sakuyamon] in its name, you may suspend this Tamer to use 1 Option card with
//!             [Plug-In] in its name from your hand without paying its memory cost.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//! (ja) 【自分のターン開始時】メモリーが2以下のとき、3にする。
//!      【自分のターン】名称に「レナモン」か「キュウビモン」か「タオモン」か「サクヤモン」を含む自分の
//!      デジモンがアタックしたとき、このテイマーをレストさせることで、自分の手札から名称に「プラグイン」を
//!      含むオプションカード1枚をコストを支払わずに使用できる。
//!      【セキュリティ】このカードをコストを支払わず登場させる。
//!
//! References: §15-7.

use crate::card_query::catalog::ex2_060 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_060::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex2_060::USE_PICK;

fn plug_in_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && d.matches_option_name(&query::PRINTED_1)
}

/// §2-3-1-3 "in its name" (contains, alias-aware) — Renamon/Kyubimon/Taomon/Sakuyamon.
fn named_line(d: &impl CardFacts) -> bool {
    [
        &crate::card_query::catalog::ex2_060::NAME_CONTAINS_1,
        &crate::card_query::catalog::ex2_060::NAME_CONTAINS_2,
        &crate::card_query::catalog::ex2_060::NAME_CONTAINS_3,
        &crate::card_query::catalog::ex2_060::NAME_CONTAINS_4,
    ]
    .iter()
    .any(|n| d.matches_name(n))
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// [Plug-In] Options in HAND usable for free (§4-22 colour met — only the cost is waived).
fn free_plug_in_options(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(plug_in_option)
                && ctx.option_usable_free(ctx.controller, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    top_card_def(ctx.game, ctx.registry, attacker).is_some_and(|d| d.is_digimon() && named_line(&d))
}

const WHEN_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / suspend-locked.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: whether a usable [Plug-In] Option sits in hand is read after the cost is paid.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let cands = free_plug_in_options(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &USE_PICK)?.first() else {
                return Ok(Outcome::Nothing);
            };
            let Some(&(idx, _)) = cands.get(pos) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::UseOptionFree {
                player: ctx.controller,
                source: OptionUseSource::Hand(idx),
                payment: Payment::WithoutPaying, // "without paying the cost" — the free use
                used_to_security: false,
                waive_color: false, // §4-22 colour still binds (only the cost is waived)
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX2-060",
    name: "牧野留姫",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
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
                "[Your Turn] When you attack with a Digimon with [Renamon], [Kyubimon], [Taomon], or [Sakuyamon] in its name, you may suspend this Tamer to use 1 Option card with [Plug-In] in its name from your hand without paying its memory cost.",
                "【自分のターン】名称に「レナモン」か「キュウビモン」か「タオモン」か「サクヤモン」を含む自分のデジモンがアタックしたとき、このテイマーをレストさせることで、自分の手札から名称に「プラグイン」を含むオプションカード1枚をコストを支払わずに使用できる。",
                "【我方回合】我方名稱包含「妖狐獸」或「九尾狐獸」或「祭師獸」或「沙古牙獸」的數碼寶貝攻擊時，使此馴獸師休息，我方手牌中1張名稱包含「外掛程式」的行動卡不需耗費消耗值即可使用。",
                "【我方的回合】当我方名称中包含“狐狸兽”或“九尾兽”或“道士兽”或“咲耶兽”的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并可以从我方手牌中不支付费用使用1张名称中包含“插件”的选项卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &WHEN_YOU_ATTACK_STAGES,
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

    static RENAMON: CardDef = CardDef {
        number: "T-REN",
        name: "レナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLUGIN: CardDef = CardDef {
        number: "T-PLUG",
        name: "アメジストプラグインα",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.players[0].battle.push(on_field(1, "EX2-060"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
    }

    // [Your Turn]: attacking with a Renamon → suspend Rika, use the [Plug-In] Option from hand free.
    #[test]
    fn renamon_attack_uses_plugin_free() {
        let reg = Registry::new(vec![&CARD, &RENAMON, &PLUGIN]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, "EX2-060")); // Rika
        let mut atk = on_field(2, "T-REN"); // Renamon attacker (yellow → §4-22 colour source)
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-PLUG".into()];
        g.players[1].security = vec!["T-REN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (label.as_ref() == Some(&SUSPEND_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                _ if label.as_ref() == Some(&SUSPEND_GATE) => {
                    saw_gate = true;
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&USE_PICK) => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the suspend gate was offered on a Renamon attack");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Rika suspended"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PLUG".to_string()),
            "the Plug-In Option left the hand (used)"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PLUG".to_string()),
            "the used Option went to the trash"
        );
    }

    // §15-7-5 (裁決 99): the [Plug-In] Option is the BENEFIT, so an empty hand does not close the
    // gate — the suspend is still offered and still paid.
    #[test]
    fn the_gate_is_offered_with_no_plug_in_in_hand() {
        let reg = Registry::new(vec![&CARD, &RENAMON, &PLUGIN]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, "EX2-060")); // Rika
        let mut atk = on_field(2, "T-REN");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec![]; // no [Plug-In] Option to use
        g.players[1].security = vec!["T-REN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the suspend cost was offered as a labeled gate");
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Rika suspended — the cost really was paid"
        );
    }

    #[test]
    fn declining_the_option_after_paying_suspend_keeps_it_in_hand() {
        let reg = Registry::new(vec![&CARD, &RENAMON, &PLUGIN]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, "EX2-060"));
        let mut atk = on_field(2, "T-REN");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-PLUG".into()];
        g.players[1].security = vec!["T-REN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_use_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&SUSPEND_GATE) =>
                {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChooseCards { .. } if d.prompt.label.as_ref() == Some(&USE_PICK) => {
                    saw_use_pick = true;
                    assert!(e.game().players[0].battle[0].suspended);
                    assert_eq!(e.game().players[0].hand, vec!["T-PLUG".to_string()]);
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("unexpected extra confirmation")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "decision loop finished");
        assert!(saw_use_pick);
        assert!(e.committed().players[0].battle[0].suspended);
        assert_eq!(e.committed().players[0].hand, vec!["T-PLUG".to_string()]);
        assert!(
            !e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PLUG".to_string())
        );
    }

    // [Your Turn]: a non-matching attacker does NOT open the window.
    #[test]
    fn plain_attacker_does_not_open_window() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &PLUGIN]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, "EX2-060"));
        let mut atk = on_field(2, "T-PLAIN");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-PLUG".into()];
        g.players[1].security = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if e.decision().and_then(|d| d.prompt.label.clone()).as_ref() == Some(&SUSPEND_GATE) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "a non-matching attacker does not open the suspend window"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.turn = 1;
        g.turn_count = 3;
        g.memory = -3; // p1's turn: keep memory on the turn player's side so the attack is legal
        g.players[1].battle.push(on_field(1, "T-PLAIN")); // attacker
        g.players[0].security = vec!["EX2-060".into()];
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
                .any(|i| i.stack() == vec!["EX2-060".to_string()]),
            "Rika entered the field as a Tamer from security"
        );
    }
}
