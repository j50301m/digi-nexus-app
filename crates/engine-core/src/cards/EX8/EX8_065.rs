//! EX8-065 Ryutaro Williams（リュウタロー・ウィリアムズ） — Tamer / Red / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When one of your Digimon with [Tyrannomon] in its name attacks, by suspending this
//!     Tamer, that Digimon may digivolve into a Digimon card with [Tyrannomon] in its name or the
//!     [Dinosaur] trait in the hand with the digivolution cost reduced by 1.
//!   [Security] Play this card without paying the cost.
//! [Inherited] (none)
//!
//! References: Q3952, §15-4, §15-7-2, §15-7-5.

use crate::card_query::catalog::ex8_065 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_065::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex8_065::DIGIVOLVE_TARGET;

/// The digivolve TARGET in hand: a Digimon card with [Tyrannomon] in its name OR the [Dinosaur] trait.
fn tyrannomon_name_or_dinosaur(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_TYRANNOMON.matches(&d)
            || crate::card_query::catalog::ex8_065::TRAIT_EXACT_1.matches(&d))
}

/// effect[0] `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_main_gain_memory(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let opp_has_digimon = ctx.game.battle(opp).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    });
    if !opp_has_digimon {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Hand [Tyrannomon]-name / [Dinosaur] Digimon `attacker` can digivolve into, by hand index.
fn digivolve_hand_targets(ctx: &Ctx, attacker: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &attacker,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex8_065::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| tyrannomon_name_or_dinosaur(d),
    )
}

/// effect[1] `[Your Turn]`: when your [Tyrannomon]-name Digimon attacks, suspend this Tamer and let
/// it digivolve into a [Tyrannomon]-name / [Dinosaur] hand card at −1 dv cost.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid, .. } = &ctx.event else {
        return false;
    };
    let attacker = iid.clone();
    crate::find_instance(ctx.game, &attacker).is_some_and(|(o, _)| o == ctx.controller)
        && ctx.matches_name(&attacker, &query::NAME_CONTAINS_TYRANNOMON)
}

const WHEN_ATTACK_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Attacking { iid: _attacker, .. } = ctx.event.clone() else {
            return false;
        };
        // §15-7-2: the suspend cost must be payable.
        if common::is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        // §15-7-5: the offer stands whenever the suspend cost is payable — the hand pool is read after it.

        // "by suspending this Tamer" is the cost; the optional digivolve reads after it.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, on the post-cost board.
            let hand_cands = digivolve_hand_targets(ctx, attacker.clone());
            if hand_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = hand_cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(hand_index) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_TARGET)?
                .first()
                .and_then(|&j| hand_cands.get(j).copied())
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: attacker,
                hand_index,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: crate::effect_evolution::catalog::ex8_065::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX8-065",
    name: "リュウタロー・ウィリアムズ",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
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
                "[Your Turn] When one of your Digimon with [Tyrannomon] in its name attacks, by suspending this Tamer, that Digimon may digivolve into a Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait in the hand with the digivolution cost reduced by 1.",
                "【自分のターン】名称に「ティラノモン」を含む自分のデジモンがアタックしたとき、このテイマーをレストさせることで、そのデジモンを手札の名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカードに支払う進化コスト-1で進化できる。",
                "【我方回合】我方名稱包含「巨龍獸」的數碼寶貝攻擊時，使此馴獸師休息，該數碼寶貝可以耗費進化消耗值-1進化成手牌中名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡。",
                "【我方的回合】当我方名称中包含“巨龙兽”的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并可以将该数码宝贝以需支付的进化费用-1进化成手牌中的名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main_gain_memory(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &WHEN_ATTACK_DIGIVOLVE_STAGES,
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

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Tyrannomon]-name Lv.4 attacker with a printed Lv.4 line for the Lv.5 target.
    static TYRANNO: CardDef = CardDef {
        number: "T-TYR",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // A NON-Tyrannomon attacker (name/trait miss) — never triggers the observer.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Dinosaur]-trait Lv.5 hand target with a printed Lv.4 line (cost 4).
    static MASTER: CardDef = CardDef {
        number: "T-MAS",
        name: "マスターティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::DINOSAUR],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main]: opponent has a Digimon → gain 1 memory.
    // The file charged 4; the printed card charges 3. The `_P2` face is where the 4 came from.
    // Set `play_cost` back to `Some(4)` to fail.
    #[test]
    fn playing_this_tamer_costs_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["EX8-065".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(before - e.committed().memory, 3, "printed play cost 3");
    }

    #[test]
    fn start_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-065"]));
        g.players[1].battle.push(on_field(2, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(crate::memory_from(e.committed(), 0), 2, "gained 1 memory");
    }

    // [Start of Your Main]: opponent has NO Digimon → no memory gained. Revert-proof for the condition.
    #[test]
    fn start_main_no_memory_without_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-065"]));
        // opponent field empty
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            1,
            "no opponent Digimon → no memory"
        );
    }

    // [Your Turn] when a [Tyrannomon]-name Digimon attacks → suspend Tamer, digivolve into a
    // [Dinosaur] hand card at cost 4-1=3.
    #[test]
    fn attack_digivolves_tyrannomon_at_minus_one() {
        let reg = Registry::new(vec![&CARD, &TYRANNO, &MASTER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-065"])); // the Tamer
        g.players[0].battle.push(on_field(2, &["T-TYR"])); // the Tyrannomon attacker
        g.players[0].hand = vec!["T-MAS".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3]; // §8-1-3 draw
        g.players[1].security = vec![SecCard {
            card: "T-OPP".into(),
            faceup: false,
        }];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the attacker");
        assert_eq!(
            attacker.stack_top().map(String::as_str),
            Some("T-MAS"),
            "digivolved into the [Dinosaur] hand card"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 3,
            "digivolve cost 4 - 1 = 3 paid"
        );
    }

    // §15-7-5: an empty hand pool does not hide the gate — the suspend cost is payable, so the offer
    // stands, and accepting it really suspends the Tamer with nothing to digivolve into.
    #[test]
    fn the_gate_is_offered_with_no_hand_target() {
        let reg = Registry::new(vec![&CARD, &TYRANNO, &MASTER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-065"])); // the Tamer (unsuspended)
        g.players[0].battle.push(on_field(2, &["T-TYR"])); // the Tyrannomon attacker
        g.players[0].hand = Vec::new(); // no [Tyrannomon]/[Dinosaur] card to digivolve into
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[1].security = vec![SecCard {
            card: "T-OPP".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DIGIVOLVE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DIGIVOLVE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate is offered with no digivolve target");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid (the Tamer suspended)"
        );
        assert_eq!(
            c.next_digivolve_discount, 0,
            "the empty benefit leaves no discount for a later digivolve"
        );
    }

    // A non-[Tyrannomon] attacker never triggers the observer (no digivolve prompt). Revert-proof for
    // the name gate: a plain attacker with a valid hand target still must NOT offer the digivolve.
    #[test]
    fn non_tyrannomon_attacker_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &MASTER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-065"]));
        g.players[0].battle.push(on_field(2, &["T-PLN"])); // NON-Tyrannomon attacker
        g.players[0].hand = vec!["T-MAS".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[1].security = vec![SecCard {
            card: "T-OPP".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&DIGIVOLVE_GATE)
            {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !saw_gate,
            "a non-[Tyrannomon] attacker never opens the digivolve gate"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the Tamer stays unsuspended"
        );
    }

    // [Security]: a checked Ryutaro is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-OPP"])); // attacker
        g.players[0].security = vec!["EX8-065".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX8-065")),
            "the Tamer played from security for free"
        );
    }
}
