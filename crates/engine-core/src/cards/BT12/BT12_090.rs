//! BT12-090 Davis Motomiya（本宮大輔） — Tamer / Blue / play 3
//! Traits: (none)
//! [Effect]
//!   [Start of Your Main Phase] If you have a Digimon with the [Free] trait or a Tamer with [Ken
//!     Ichijoji] in its name in play, gain 1 memory.
//!   [Your Turn] When one of your 2-color blue and green Digimon attacks, by suspending this Tamer,
//!     that Digimon may digivolve into a Digimon card with [Imperialdramon] in its name in your hand
//!     for the cost.
//!   [Security] Play this card without paying the cost.
//! [Inherited] (none)
//!
//! References: Q2225, Q2226.

use crate::card_query::catalog::bt12_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_090::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt12_090::DIGIVOLVE_TARGET;

/// "a Digimon with the [Free] trait OR a Tamer with [Ken Ichijoji] in its name in play."
fn has_free_or_ken(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    ctx.game.battle(p).any(|inst| {
        let Some(def) = top_card_def(ctx.game, ctx.registry, inst.iid()) else {
            return false;
        };
        // §2-3-2: [Free] is the attribute cell, which is a trait like the other two cells.
        (def.is_digimon() && crate::card_query::catalog::bt12_090::TRAIT_EXACT_1.matches(&def))
            || (def.is_tamer() && def.matches_name(&query::NAME_CONTAINS_1))
    })
}

fn start_main_gain_memory(ctx: &Ctx) -> RunResult {
    if !has_free_or_ken(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Hand candidates: an [Imperialdramon]-name Digimon whose printed line accepts the attacker.
fn imperialdramon_hand(ctx: &Ctx, attacker: Iid) -> Vec<usize> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_2.matches(&d)
            }) && ctx.hand_digivolution_payment_allows(&attacker, *index, &Payment::FULL)
        })
        .map(|(i, _)| i)
        .collect()
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid, .. } = &ctx.event else {
        return false;
    };
    let attacker = iid.clone();
    let colors = ctx.game.effective_colors(ctx.registry, &attacker);
    let exactly_blue_green =
        colors.len() == 2 && colors.contains(&Color::Blue) && colors.contains(&Color::Green);
    exactly_blue_green
        && crate::find_instance(ctx.game, attacker).is_some_and(|(o, _)| o == ctx.controller)
}

const WHEN_ATTACK_DIGIVOLVE_IMPERIAL_STAGES: EffectStage = EffectStage::If {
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

        // §15-7-5: the suspend is offered whenever it is payable — an empty hand pool just leaves the
        // digivolve half with nothing to do.

        // "by suspending this Tamer" (cost), then digivolve the ATTACKER into the chosen card "for the
        // cost" (reqs + line cost enforced — the standard-routes effect digivolution).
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

            // §15-8-3-7: the hand is read after the suspend was paid.
            let hand_cands = imperialdramon_hand(ctx, attacker.clone());
            let opts: Vec<CardId> = hand_cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(&pos) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_TARGET)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = hand_cands.get(pos) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: attacker,
                hand_index,
                payment: Payment::FULL,
                requirements: crate::effect_evolution::catalog::bt12_090::RESPECT.mode(),
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT12-090",
    name: "本宮大輔",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
                "[Start of Your Main Phase] If you have a Digimon with the [Free] trait or a Tamer with [Ken Ichijoji] in its name in play, gain 1 memory.",
                "【自分のメインフェイズ開始時】特徴に「フリー」を持つ自分のデジモンか名称に「一乗寺賢」を含む自分のテイマーがいるとき、メモリー+1。",
                "【我方主要階段開始時】場上存在我方擁有「自由種」特徵的數碼寶貝或我方名稱包含「一乘寺賢」的馴獸師時，記憶體+1。",
                "【我方的主要阶段开始时】当我方场上存在拥有“自由”特征的数码宝贝或名称中包含“一乘寺贤”的驯兽师时，内存值+1。",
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
                "[Your Turn] When one of your 2-color blue and green Digimon attacks, by suspending this Tamer, that Digimon may digivolve into a Digimon card with [Imperialdramon] in its name in your hand for the cost.",
                "【自分のターン】青と緑2色の自分のデジモンがアタックしたとき、このテイマーをレストさせることで、そのデジモンを手札の名称に「インペリアルドラモン」を含むデジモンカードにコストを支払って進化できる。",
                "【我方回合】我方藍色和綠色的2色數碼寶貝攻擊時，使此馴獸師休息，該數碼寶貝即可耗費消耗值進化成手牌中名稱包含「帝皇龍甲獸」的數碼寶貝卡。",
                "【我方的回合】当我方的蓝绿2色数码宝贝进行攻击时，可将此驯兽师转换成休息状态，并可以支付费用将该数码宝贝进化成手牌中的名称中包含“帝皇龙甲兽”的数码宝贝卡牌。",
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
        // "When ONE OF YOUR … Digimon attacks …" is an OBSERVER on the Tamer (a different instance
        // from the attacker), so it must ride the `WhenYouAttack` same-side broadcast — `WhenAttacking`
        // is subject-keyed to the attacking instance's OWN box and never reaches this Tamer.
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &WHEN_ATTACK_DIGIVOLVE_IMPERIAL_STAGES,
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

    static FREE_DGM: CardDef = CardDef {
        number: "T-FREE",
        name: "Freemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        // the attribute cell, as on every real [Free] card — §2-3-2 makes it a trait, so `base_traits` sees it.
        attribute: Attribute::Free,
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 2-color blue+green Lv.5 attacker.
    static BG_DGM: CardDef = CardDef {
        number: "T-BG",
        name: "パイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // An [Imperialdramon] Lv.6 with a printed Lv.5 line (cost 4).
    static IMPERIAL: CardDef = CardDef {
        number: "T-IMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main]: a [Free] Digimon in play → gain 1 memory.
    #[test]
    fn start_main_gains_memory_with_free() {
        let reg = Registry::new(vec![&CARD, &FREE_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-090"]));
        g.players[0].battle.push(on_field(2, &["T-FREE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(crate::memory_from(e.committed(), 0), 2, "gained 1 memory");
    }

    // [Start of Your Main]: nothing qualifying → no memory gained.
    #[test]
    fn start_main_no_memory_without_qualifier() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-090"]));
        g.players[0].battle.push(on_field(2, &["T-PLN"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            1,
            "no [Free]/[Ken] → no memory"
        );
    }

    // [Your Turn] when a 2-color blue+green Digimon attacks → suspend Tamer, digivolve into Imperialdramon.
    #[test]
    fn attack_digivolves_into_imperialdramon() {
        let reg = Registry::new(vec![&CARD, &BG_DGM, &IMPERIAL, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-090"])); // the Tamer
        g.players[0].battle.push(on_field(2, &["T-BG"])); // the blue+green attacker
        g.players[0].hand = vec!["T-IMP".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3]; // §8-1-3 draw
        g.players[1].security = vec![SecCard {
            card: "T-PLN".into(),
            faceup: false,
        }];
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
            Some("T-IMP"),
            "digivolved into Imperialdramon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    // §15-7-5 (ruling 99): the suspend is offered with no [Imperialdramon] in hand — the digivolve
    // half then finds nothing. The Tamer really suspends and no §15-7-2 "not executed" line appears.
    #[test]
    fn the_suspend_gate_is_offered_with_no_imperialdramon_in_hand() {
        let reg = Registry::new(vec![&CARD, &BG_DGM, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-090"])); // the Tamer, unsuspended
        g.players[0].battle.push(on_field(2, &["T-BG"])); // the blue+green attacker
        g.players[0].hand = vec!["T-PLN".into()]; // no [Imperialdramon]
        g.players[1].security = vec![SecCard {
            card: "T-PLN".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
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
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-BG"),
            "the attacker did not digivolve"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-PLN"]));
        g.players[0].security = vec!["BT12-090".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-090")),
            "the Tamer played from security for free"
        );
    }
    #[test]
    fn paid_suspend_does_not_commit_the_optional_digivolution() {
        let reg = Registry::new(vec![&CARD, &BG_DGM, &IMPERIAL, &PLAIN]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(on_field(1, &[CARD.number]));
        g.players[0].battle.push(on_field(2, &[BG_DGM.number]));
        g.players[0].hand = vec![IMPERIAL.number.into()];
        g.players[0].deck = vec![PLAIN.number.into(); 3];
        g.players[1].security = vec![PLAIN.number.into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(e.game().players[0].battle[0].suspended);
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseCards { min: 0, .. }
        ));
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand, [IMPERIAL.number]);
        assert_eq!(e.committed().players[0].deck.len(), 3);
        assert_eq!(e.committed().players[0].battle[1].stack(), [BG_DGM.number]);
        assert_eq!(e.committed().memory, 8);
        assert_eq!(e.committed().players[1].security.len(), 1);
    }
}
