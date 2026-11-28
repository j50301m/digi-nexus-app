//! EX3-065 Hina Kurihara（栗原ヒナ） — White Tamer, play cost 3, rarity R.
//! Effect: [Start of Your Turn] If your opponent has a Digimon in play, gain 1 memory.
//!         [Your Turn] When one of your Digimon digivolves into a Digimon with [Rock Dragon],
//!         [Earth Dragon], [Machine Dragon], or [Sky Dragon] in its traits, by suspending this
//!         Digimon, activate 1 of that Digimon's [On Play] effects.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//!
//! References: Q3430, Q3431, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_065::SUSPEND_GATE;

/// The four dragon traits that arm box1.
const DRAGON_TRAITS: &[&crate::TraitRef] = &[
    &crate::card_query::catalog::ex3_065::TRAIT_EXACT_1,
    &crate::card_query::catalog::ex3_065::TRAIT_EXACT_2,
    &crate::card_query::catalog::ex3_065::TRAIT_EXACT_3,
    &crate::card_query::catalog::ex3_065::TRAIT_EXACT_4,
];

/// `[Start of Your Turn]`: on your turn, if the opponent has a Digimon in play → +1 memory.
fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "[Start of YOUR Turn]"
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing); // "If your opponent has a Digimon in play"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[Your Turn]` `When::WhenYouDigivolve`: when one of your Digimon digivolves into a Digimon with
/// one of the four dragon traits, by suspending this Tamer, activate that Digimon's [On Play] box.
const ON_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // "[Your Turn]"
        }
        let Event::Digivolved { iid: target, .. } = ctx.event.clone() else {
            return false;
        };
        // "into a Digimon with [Rock Dragon]/[Earth Dragon]/[Machine Dragon]/[Sky Dragon] in its traits".
        if !top_card_def(ctx.game, ctx.registry, target)
            .is_some_and(|d| DRAGON_TRAITS.iter().any(|query| query.matches(&d)))
        {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: the "by suspending this Digimon" cost is unpayable if already suspended /
        // restricted. §15-7-5: whether the digivolved Digimon still has an invocable [On Play] box is
        // read after the cost is paid.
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
            let Event::Digivolved { iid: target, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
                target_iid: target,
                invocation: EffectInvocation {
                    as_this_effect: None,

                    all_boxes: false,
                    under_card: None,
                    optional: false,
                },
                when: When::OnPlay,
                include_under: false,
                only_bottom: false,
                only_top_under: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX3-065",
    name: "栗原ヒナ",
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
                "[Start of Your Turn] If your opponent has a Digimon in play, gain 1 memory.",
                "【自分のターン開始時】相手のデジモンがいるとき、メモリー+1。",
                "【我方回合開始時】場上存在對方的數碼寶貝時，記憶體+1。",
                "【我方的回合开始时】当对方的场上存在数码宝贝时，内存值+1。",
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
                "[Your Turn] When one of your Digimon digivolves into a Digimon with [Rock Dragon], [Earth Dragon], [Machine Dragon], or [Sky Dragon] in its traits, by suspending this Digimon, activate 1 of that Digimon's [On Play] effects.",
                "【自分のターン】自分のデジモンが特徴に「岩竜型」か「地竜型」か「機竜型」か「天竜型」を持つデジモンに進化したとき、このテイマーをレストさせることで、そのデジモンの【登場時】効果1つを発揮させる。",
                "【我方回合】我方數碼寶貝進化成擁有「岩龍型」或「地龍型」或「機龍型」或「天龍型」特徵的數碼寶貝時，使此馴獸師休息，即可發揮該數碼寶貝1項【登場時】的效果。",
                "【我方的回合】当我方的数码宝贝进化成拥有“岩龙型”或“地龙型”或“机龙型”或“天龙型”特征的数码宝贝时，可将此驯兽师转换为休息状态，并发动该数码宝贝的1个【登场时】效果。",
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
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_YOU_DIGIVOLVE_STAGES,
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

    // A Rookie source and a Champion that has [Machine Dragon] AND an [On Play] that draws 1.
    static ROOKIE: CardDef = CardDef {
        number: "T-RK",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRAGON4: CardDef = CardDef {
        number: "T-DR4",
        name: "ドラモン4",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MACHINE_DRAGON],
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A non-dragon Champion (no dragon trait) — box1 must NOT arm.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: opponent has a Digimon → +1 memory.
    #[test]
    fn start_of_turn_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX3-065"]));
        g.players[1].battle.push(inst(9, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "+1 memory: opponent has a Digimon in play"
        );
    }

    // No opponent Digimon → no memory.
    #[test]
    fn start_of_turn_no_memory_without_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX3-065"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0, "no opponent Digimon → no memory");
    }

    // [Your Turn]: digivolve a Rookie into a [Machine Dragon] Champion → suspend Hina → activate the
    // Champion's [On Play] (draws 1).
    #[test]
    fn digivolve_into_dragon_suspends_and_activates_on_play() {
        let reg = Registry::new(vec![&CARD, &ROOKIE, &DRAGON4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX3-065"])); // Hina
        g.players[0].battle.push(inst(2, &["T-RK"])); // the digivolve source
        g.players[0].hand = vec!["T-DR4".into()];
        g.players[0].deck = vec!["T-RK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let hina = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Hina present");
        assert!(hina.suspended, "Hina suspended as the cost");
        // hand: started 1 (T-DR4), digivolve consumes the hand card, digivolve's own §8-1-3 draw +1,
        // then the invoked [On Play] draws +1 → 2 in hand.
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "the digivolved Digimon's [On Play] activated (drew 1)"
        );
    }

    // §15-7-5 (裁決 99): "activate 1 of that Digimon's [On Play] effects" is the BENEFIT, so a
    // dragon with no [On Play] box does not close the gate — the suspend is still offered and paid.
    #[test]
    fn the_gate_is_offered_for_a_dragon_without_an_on_play_box() {
        // A dragon-trait Champion with NO [On Play] box at all.
        static DRAGON4_BARE: CardDef = CardDef {
            number: "T-DR4B",
            name: "ドラモン4Bare",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::MACHINE_DRAGON],
            digivolve: &[DigivolveReq {
                colors: &[Color::White],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ROOKIE, &DRAGON4_BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX3-065"])); // Hina
        g.players[0].battle.push(inst(2, &["T-RK"]));
        g.players[0].hand = vec!["T-DR4B".into()];
        g.players[0].deck = vec!["T-RK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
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
            "Hina suspended — the cost really was paid"
        );
    }

    // [Your Turn]: digivolving into a NON-dragon Champion does not arm the box (no suspend, no
    // On Play re-activation) — only the digivolve's own §8-1-3 draw happens.
    #[test]
    fn non_dragon_digivolve_does_not_arm() {
        let reg = Registry::new(vec![&CARD, &ROOKIE, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX3-065"]));
        g.players[0].battle.push(inst(2, &["T-RK"]));
        g.players[0].hand = vec!["T-PL4".into()];
        g.players[0].deck = vec!["T-RK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !saw_gate,
            "no dragon trait → Hina's suspend gate is never offered"
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Hina not suspended"
        );
    }

    // [Security]: the revealed Tamer plays to the defender's field for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FOE"])); // p0 attacker
        g.players[1].security = vec!["EX3-065".into()];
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
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX3-065")),
            "the [Security] effect played Hina for free"
        );
    }
}
