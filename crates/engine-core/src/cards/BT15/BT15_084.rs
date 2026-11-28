//! BT15-084 Kari Kamiya（八神ヒカリ） — Tamer / Yellow / play 4.
//! [Effect] When an effect trashes this card from the security stack, 1 of your opponent's Digimon
//!   gains ＜Security A. -1＞ until the end of their turn.
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When an effect removes cards from your security stack, by suspending this Tamer, 1
//!   of your opponent's Digimon gains ＜Security A. -1＞ until the end of their turn.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q2583 — the "when an effect trashes this card from the security stack" box fires ONLY on a
//!   DIRECT effect-trash (NOT on reveal / search / look). Q6240 — when another effect PLAYS this card
//!   directly from security, it is "removed from the security stack" at the same time, so the
//!   `[All Turns]` "when an effect removes cards from your security stack" DOES fire.
//!
//! References: §13, §15-7, §15-7-5, §6-2-1-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_084::GRANT_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt15_084::GRANT_TRASH_PICK;
use crate::decision::prompt::catalog::bt15_084::SUSPEND_GATE;

/// The single `When::Security` box. The carrier event distinguishes the two security paths:
///   - effect-trash chain (`Event::SecurityRemoved`): the head box "when an effect trashes this card
///     from security, 1 opp Digimon gains ＜Security A. -1＞" (Q2583 — direct trash only).
///   - §13 reveal-check (`Event::Attacking`): the printed `[Security]` — play this card for free.
fn security_box(ctx: &Ctx) -> RunResult {
    match &ctx.event {
        Event::SecurityRemoved { .. } => {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_TRASH_PICK)?
            else {
                return Ok(Outcome::Nothing); // opponent has no Digimon
            };
            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::SecurityAttack(-1),
                duration: until_their_turn_end(ctx),
            }]))
        }
        // The §13 reveal-check carrier — play this revealed Tamer for free.
        _ => Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
    }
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

/// `[All Turns]`: a card left YOUR security stack → by suspending this Tamer, grant 1 opp Digimon
/// ＜Security A. -1＞ until the end of their turn.
const ON_YOUR_SECURITY_REMOVED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::SecurityRemoved {
            ref players,
            cause: SecurityRemovalCause::EffectTrash | SecurityRemovalCause::EffectOtherRemoval,
        } = ctx.event.clone()
        else {
            return false;
        };
        if !players.contains(&ctx.controller) {
            return false; // "YOUR security stack" only
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost: suspend THIS Tamer — unavailable if already suspended / can't suspend / declined.
        // §15-7-5: only the cost decides whether to ask; an opponent with no Digimon (the BENEFIT's
        // candidates) does not withhold the offer.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_SUSPEND_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::SecurityAttack(-1),
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT15-084",
    name: "八神ヒカリ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    security_effects_on_effect_trash: true,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When an effect removes cards from your security stack, by suspending this Tamer, 1 of your opponent's Digimon gains ＜Security A. -1＞ until the end of their turn.",
                "【お互いのターン】効果で自分のセキュリティが減ったとき、このテイマーをレストさせることで、相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。",
                "【雙方回合】我方安全區卡片因效果減少時，使此馴獸師休息，在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。",
                "【双方的回合】当我方的安防卡牌因效果减少时，可将此驯兽师转换为休息状态，直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_box(ctx),
            },
        ),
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
            When::WhenSecurityRemoved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_YOUR_SECURITY_REMOVED_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three_when_low() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0; // p0's POV: 0 (≤2) → 3
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT15-084"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3 from ≤2");
    }

    // First box (Q2583): an EFFECT trash of Kari from security → 1 opp Digimon gains ＜Security A. -1＞.
    #[test]
    fn effect_trash_from_security_grants_sec_atk_down() {
        // p1's [Main] effect trashes the top of p0's security.
        static OPP_TRASH: CardDef = CardDef {
            number: "T-OPPTRASH",
            name: "Opptrashmon",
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
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_TRASH, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (Kari belongs to p0)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(20, &["T-OPPTRASH"], false)); // the trasher (p0's opponent)
        // Kari is the TOP security card (Vec tail) of p0.
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("BT15-084".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 20, Property::SecurityAttack(-1)),
            "the opponent's Digimon gained ＜Security A. -1＞ on the effect-trash"
        );
    }

    // [All Turns] (Q6240): a card removed from YOUR security on your turn → by suspending Kari, 1 opp
    // Digimon gains ＜Security A. -1＞. Drive it by trashing your own security via a [Main] effect.
    #[test]
    fn your_security_removed_suspend_grants_sec_atk_down() {
        // A p0 Digimon whose [Main] trashes p0's own top security card.
        static SELF_TRASH: CardDef = CardDef {
            number: "T-SELFTRASH",
            name: "Selftrashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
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
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SELF_TRASH, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-084"], false)); // Kari (unsuspended)
        g.players[0].battle.push(inst(2, &["T-SELFTRASH"], false)); // the self-trasher
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the grant target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay: suspend Kari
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
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Kari paid (suspended)"
        );
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "the opponent's Digimon gained ＜Security A. -1＞"
        );
    }

    // §15-7-5: the suspend cost is payable, so the gate is offered even though the opponent controls
    // no Digimon for the grant half to find.
    #[test]
    fn the_suspend_gate_is_offered_with_no_opponent_digimon() {
        static SELF_TRASH: CardDef = CardDef {
            number: "T-SELFTRASH",
            name: "Selftrashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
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
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SELF_TRASH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-084"], false));
        g.players[0].battle.push(inst(2, &["T-SELFTRASH"], false));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        // p1 controls nothing — the grant half has no candidate.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let kind = d.kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.intent == PickIntent::MayActivate)
            {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt.intent == PickIntent::MayActivate =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // pay: suspend Kari
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_gate,
            "the gate is offered — the suspend cost is payable"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the suspend cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // [Security]: play Kari for free.
    #[test]
    fn security_plays_kari_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        g.players[1].battle.push(inst(1, &["T-FILL"], false));
        g.players[0].security = vec!["BT15-084".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-084")),
            "Kari played from security for free"
        );
    }
}
