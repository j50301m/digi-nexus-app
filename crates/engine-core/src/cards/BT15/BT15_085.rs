//! BT15-085 Izzy Izumi（泉光子郎） — Tamer / Green / play 4.
//! [Effect] [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Opponent's Turn] When an opponent's Digimon attacks, by suspending this Tamer, switch the
//!   target of attack to 1 of your suspended Digimon with the [Insectoid] trait.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: §11-2-7-2/3, §15-7, §15-7-5, §6-2-1-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_085::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt15_085::SWITCH_TARGET_PROMPT;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const ON_OPPONENT_ATTACKS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // The M4 sweep already scopes this to the defending side; honour `[Opponent's Turn]` explicitly.
        if ctx.game.turn() == ctx.controller {
            return false;
        }
        let Event::Attacking { .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / can't suspend / declined.
        // §15-7-5: only the cost decides whether to ask — having no suspended [Insectoid] to redirect to
        // (the BENEFIT's candidates) does not withhold the offer.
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
            // §15-8-3-7: the redirect candidates are read after the suspend was paid.
            let cands: Vec<Iid> = ctx.all_digimons(
                Filter::your_digimon()
                    .with_trait(&crate::card_query::catalog::bt15_085::TRAIT_EXACT_1)
                    .suspended(true),
            );
            let Some(new_target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &SWITCH_TARGET_PROMPT)?
                .into_iter()
                .next()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
                target: AttackTarget::Digimon(new_target),
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT15-085",
    name: "泉光子郎",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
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
                "[Security] Play this card without paying the cost.",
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
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an opponent's Digimon attacks, by suspending this Tamer, switch the target of attack to 1 of your suspended Digimon with the [Insectoid] trait.",
                "【相手のターン】相手のデジモンがアタックしたとき、このテイマーをレストさせることで、アタックの対象を特徴に「昆虫型」を持つレスト状態の自分のデジモン1体に変更する。",
                "【對方回合】對方的數碼寶貝攻擊時，使此馴獸師休息，將攻擊對象變為我方1隻擁有「昆蟲型」特徵休息狀態的數碼寶貝。",
                "【对方的回合】当对方的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并将攻击对象变更为我方1只拥有“昆虫型”特征且处于休息状态的数码宝贝。",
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
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_OPPONENT_ATTACKS_STAGES,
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

    // p1's attacker.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A suspended [Insectoid] Digimon of p0 (the redirect target).
    static INSECT: CardDef = CardDef {
        number: "T-INS",
        name: "Insectmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::INSECTOID],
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Opponent's Turn]: p1's 6000 attacks the player; Izzy redirects (suspending itself) to p0's
    // suspended [Insectoid] (3000 DP) — which is battled & deleted by the bigger attacker.
    #[test]
    fn switches_attack_to_suspended_insectoid() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &INSECT]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        // Memory on the turn player's (p1's) side so p1's attack is legal (§16-16: a non-Blitz
        // attack is barred once memory has crossed to the non-turn-player's side).
        g.memory = -3;
        g.next_iid = 20;
        // p0: Izzy (unsuspended) + a suspended [Insectoid].
        g.players[0].battle = vec![inst(9, &["BT15-085"], false), inst(3, &["T-INS"], true)];
        // p1: the attacker.
        g.players[1].battle = vec![inst(1, &["T-ATK"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay: suspend the Tamer
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&3),
                        "the suspended [Insectoid] is the redirect target"
                    );
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the redirected [Insectoid] was battled & deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "Izzy paid its cost (suspended)"
        );
    }

    // §15-7-5: with no suspended [Insectoid] to redirect to, the suspend cost is still payable, so the
    // gate IS offered; answering yes really suspends Izzy and the switch half finds nothing.
    #[test]
    fn the_suspend_gate_is_offered_with_no_suspended_insectoid() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &INSECT, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // p1's turn: memory on p1's side (else §16-16 `turn_should_end` bars the attack)
        g.next_iid = 20;
        // p0: Izzy + an UNSUSPENDED [Insectoid] (not a candidate) + a suspended non-Insectoid.
        g.players[0].battle = vec![
            inst(9, &["BT15-085"], false),
            inst(3, &["T-INS"], false), // [Insectoid] but NOT suspended
            inst(4, &["T-FILL"], true), // suspended but NOT [Insectoid]
        ];
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle = vec![inst(1, &["T-ATK"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                    e.answer_choice(Answer::Bool(true)) // pay: suspend Izzy
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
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
                .find(|i| i.iid == 9)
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
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 3),
            "the unsuspended [Insectoid] was never redirected to"
        );
    }

    // Paying with no redirect candidate does not derail the attack: the target is unchanged, so the
    // player-attack still checks p0's 1 security card (security 1 → 0), §16-16 memory permitting.
    #[test]
    fn paying_with_no_candidate_still_lets_the_attack_resolve() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &INSECT, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // p1's turn: memory on p1's side (else §16-16 `turn_should_end` bars the attack)
        g.next_iid = 20;
        // p0: Izzy + an UNSUSPENDED [Insectoid] (not a candidate) + a suspended non-Insectoid.
        g.players[0].battle = vec![
            inst(9, &["BT15-085"], false),
            inst(3, &["T-INS"], false), // [Insectoid] but NOT suspended
            inst(4, &["T-FILL"], true), // suspended but NOT [Insectoid]
        ];
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle = vec![inst(1, &["T-ATK"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            0,
            "the attack really resolved: p0's security card was checked"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker survived the security check"
        );
    }

    // [Start of Your Turn]: with ≤2 memory it is set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three_when_low() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1; // p0's POV: 1 (≤2) → set to 3
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT15-085"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3 from ≤2");
    }

    // [Security]: play Izzy for free.
    #[test]
    fn security_plays_izzy_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        g.players[1].battle.push(inst(1, &["T-FILL"], false));
        g.players[0].security = vec!["BT15-085".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-085")),
            "Izzy played from security for free"
        );
    }
}
