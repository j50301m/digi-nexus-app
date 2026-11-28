//! BT11-092 Analogman（アナログマン） — Black Tamer, play cost 4.
//! Effect:
//!   [Start of Your Main Phase] By trashing 1 level 5 card with [Cyborg] in its traits in your hand,
//!     ＜Draw 1＞ and gain 1 memory.
//!   [Opponent's Turn] When an opponent's Digimon attacks a player, by suspending this Tamer, switch
//!     the target of attack to 1 of your level 6 Digimon with [Machine] in its traits.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//! Text override (Rule Changes ②, `docs/official-card-text-overrides.md`): the PRINT reads "gain 1
//! memory and ＜Draw 1＞"; official reordered the clause to fix the processing order (§15-1-2: a
//! single effect resolves in the ORDER WRITTEN, so the printed order IS the resolution order, not
//! typography), so the Effect above quotes the CURRENT text — `storage/cards.jsonl` still holds
//! the old print.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: Q2117, Q2118, §15-7, §15-7-2, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_092::SWITCH_GATE;
use crate::decision::prompt::catalog::bt11_092::SWITCH_PICK;
use crate::decision::prompt::catalog::bt11_092::TRASH_GATE;
use crate::decision::prompt::catalog::bt11_092::TRASH_PICK;

/// "a level 5 card with [Cyborg] in its traits" — the hand-trash predicate (any card type, Lv.5).
fn lv5_cyborg(d: LiveCard<'_>) -> bool {
    d.printed_level().equal_to(5) && crate::card_query::catalog::bt11_092::TRAIT_EXACT_1.matches(&d)
}

const START_MAIN_TRASH_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| lv5_cyborg(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![
            Op::Draw { player: p, n: 1 },
            Op::GainMemory {
                player: p,
                delta: 1,
            },
        ]))
    }),
});

const OPP_ATTACKS_PLAYER_SWITCH_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() == ctx.controller {
            return false; // [Opponent's Turn]
        }
        // "attacks a PLAYER" — read the DECLARED target off the carrying `Event::Attacking` (Q2118: the
        // switch is allowed when the opponent declared the attack against the player). Reading the event's
        // declared target (the BT9-044 / ST14-09 `When::WhenOpponentAttacks` idiom) is the single source
        // of truth at trigger time, rather than the in-flight `current_attack` (which later switches mutate).
        let Event::Attacking { target, .. } = ctx.event.clone() else {
            return false;
        };
        if target != AttackTarget::Player {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 cost = suspend THIS Tamer: unavailable if already suspended / can't suspend / declined.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SWITCH_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Attacking { .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            // §15-8-3-7: the switch pool is read after the suspend was paid.
            let pool: Vec<Iid> = ctx.all_digimons(
                Filter::your_digimon()
                    .min_level(6)
                    .with_trait(&crate::card_query::catalog::bt11_092::TRAIT_EXACT_2),
            );
            let Some(new_target) = ctx
                .pick_from_iids_prompt(pool, 1, 1, &SWITCH_PICK)?
                .first()
                .cloned()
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
    number: "BT11-092",
    name: "アナログマン",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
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
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 level 5 card with [Cyborg] in its traits in your hand, gain 1 memory and ＜Draw 1＞.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「サイボーグ型」を持つLv.5のカード1枚を破棄することで、メモリー+1し、≪1ドロー≫。",
                "【我方主要階段開始時】從我方手牌中，廢除1張擁有「生化型」特徵Lv.5的卡片，記憶體+1，並《1抽》。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“改造型”特征的Lv.5卡牌，并使内存值+1，且《抽1张卡》。",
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
                "[Opponent's Turn] When an opponent's Digimon attacks a player, by suspending this Tamer, switch the target of attack to 1 of your level 6 Digimon with [Machine] in its traits.",
                "【相手のターン】相手のデジモンがプレイヤーにアタックしたとき、このテイマーをレストさせることで、アタックの対象を特徴に「マシーン型」を持つLv.6の自分のデジモン1体に変更する。",
                "【對方回合】對方的數碼寶貝攻擊玩家時，使此馴獸師休息，將攻擊對象變為我方1隻擁有「機械型」特徵Lv.6的數碼寶貝。",
                "【对方的回合】当对方的数码宝贝攻击玩家时，可将此驯兽师转换为休息状态，并将攻击对象变更为我方1只拥有“机械型”特征的Lv.6数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_MAIN_TRASH_DRAW_STAGES,
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &OPP_ATTACKS_PLAYER_SWITCH_STAGES,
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

    static CYBORG5: CardDef = CardDef {
        number: "T-CY5",
        name: "Cyborgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static MACHINE6: CardDef = CardDef {
        number: "T-MC6",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // box1 [Start of Your Main Phase]: trash a Lv.5 [Cyborg] hand card → gain 1 memory + draw 1.
    #[test]
    fn start_main_trash_cyborg_gains_memory_and_draws() {
        let reg = Registry::new(vec![&CARD, &CYBORG5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, "BT11-092")); // Analogman
        g.players[0].hand = vec!["T-CY5".into()]; // the Lv.5 Cyborg to trash
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // draw source
        let before_mem = crate::memory_from(&g, 0);
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-CY5"),
            "the Lv.5 Cyborg was trashed"
        );
        assert_eq!(crate::memory_from(c, 0) - before_mem, 1, "gained 1 memory");
        // trashed 1 (-1) then drew 1 (+1) → hand size unchanged from start.
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "trashed 1 then drew 1 (net 0)"
        );
        // Rule Changes ② reordered the printed clause to "＜Draw 1＞ and gain N memory"
        // to fix the processing order. §15-1-2 ("a single effect resolves in the ORDER WRITTEN")
        // is why that is a rules change and not typography; the event stream is the one surface
        // that shows the order today, so that is where it is asserted.
        assert_eq!(
            common::draw_memory_order(&e),
            ["draw", "memory"],
            "＜Draw 1＞ resolves before the memory gain"
        );
    }

    // box2 [Opponent's Turn]: opponent attacks the player → suspend Analogman, switch onto a Lv.6
    // [Machine] Digimon.
    #[test]
    fn opponent_player_attack_switched_onto_machine_lv6() {
        let reg = Registry::new(vec![&CARD, &MACHINE6, &ATTACKER]);
        let mut g = game();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // p1's turn: memory on p1's side (else §16-16 `turn_should_end` bars the attack)
        g.players[0].battle.push(on_field(1, "BT11-092")); // Analogman (reactor, unsuspended)
        g.players[0].battle.push(on_field(2, "T-MC6")); // a Lv.6 [Machine] (the switch target)
        g.players[0].security = vec!["S0".into()]; // the player has security
        g.players[1].battle.push(on_field(30, "T-ATK")); // the opponent attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 30,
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend to switch
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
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
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Analogman suspended (the cost)"
        );
        // The attack hit the Lv.6 [Machine] (a §14 battle) instead of the player → security untouched.
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the player took no security check (attack redirected)"
        );
    }

    // box2 negative: an attack against a DIGIMON (not a player) does not offer the switch.
    #[test]
    fn opponent_digimon_attack_no_switch() {
        let reg = Registry::new(vec![&CARD, &MACHINE6, &ATTACKER]);
        let mut g = game();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // p1's turn: memory on p1's side (else §16-16 `turn_should_end` bars the attack)
        g.players[0].battle.push(on_field(1, "BT11-092"));
        let mut mc = on_field(2, "T-MC6"); // the only legal target Digimon
        mc.suspended = true; // a Digimon target must be suspended to be attackable
        g.players[0].battle.push(mc);
        g.players[1].battle.push(on_field(30, "T-ATK"));
        let mut e = Engine::new(g, &reg);
        // The opponent attacks the Lv.6 Machine directly (a Digimon target, not the player).
        let mut r = e.act(Action::Attack {
            attacker: 30,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // never accept any (the switch gate isn't offered)
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "no switch offered for a Digimon-target attack → Analogman not suspended"
        );
    }

    // box2b the negative, driven so the attack is provably legal (memory on the CURRENT turn
    // holder's side, §16-16; suspended target) and really resolves: the 4000 DP attacker loses the
    // §14 battle against the 13000 DP Machine, while the switch gate never appears and Analogman
    // stays unsuspended.
    #[test]
    fn digimon_target_attack_really_resolves_without_offering_the_switch() {
        let reg = Registry::new(vec![&CARD, &MACHINE6, &ATTACKER]);
        let mut g = game();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // p1's turn: memory on p1's side (else §16-16 `turn_should_end` bars the attack)
        g.players[0].battle.push(on_field(1, "BT11-092")); // Analogman (reactor, unsuspended)
        let mut mc = on_field(2, "T-MC6");
        mc.suspended = true; // a Digimon target must be suspended to be attackable
        g.players[0].battle.push(mc);
        g.players[1].battle.push(on_field(30, "T-ATK"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 30,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().expect("decision").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(!saw_gate, "no switch gate for a Digimon-target attack");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 30),
            "the attack really resolved: the 4000 DP attacker lost the battle"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Analogman not suspended (no switch cost paid)"
        );
    }

    // §15-7-5 (ruling 99): the "by suspending this Tamer" cost is offered whenever it is payable —
    // owning no level 6 [Machine] Digimon is the half AFTER the cost having nothing to do, not a
    // reason to withhold the question. The Tamer really suspends, the attack is not switched, and no
    // §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_switch_gate_is_offered_with_no_machine_lv6_to_switch_onto() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &FILLER]);
        let mut g = game();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // §16-16: memory on the attacking side
        g.players[0].battle.push(on_field(1, "BT11-092")); // Analogman, unsuspended
        g.players[0].security = vec!["T-FILL".into()]; // no Lv.6 [Machine] anywhere
        g.players[1].battle.push(on_field(30, "T-ATK"));
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 30,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
            "the suspend cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "the attack was never switched — the player took the security check"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn security_plays_analogman_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT11-092".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT11-092")),
            "Analogman played from security for free"
        );
    }
}
