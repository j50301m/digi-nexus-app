//! EX7-063 Arisa Kinosaki（城之崎有紗） — Yellow Tamer, play cost 3, [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [All Turns] When any of your Tokens or [Puppet] trait Digimon are deleted, by suspending this
//!     Tamer, you may play 1 level 3 Digimon card with the [Puppet] trait from your hand without
//!     paying the cost.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//!
//! References: §15-7.

use crate::card_query::catalog::ex7_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_063::PLAY_GATE;
use crate::decision::prompt::catalog::ex7_063::PLAY_PICK;

/// The [All Turns] play payoff: a level-3 Digimon with the [Puppet] trait.
fn level3_puppet(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && crate::card_query::catalog::ex7_063::TRAIT_EXACT_PUPPET.matches(&d)
}

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if !controls_field_digimon(ctx.game, ctx.registry, opp, |d| d.is_digimon()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// "1 level 3 [Puppet]" — the free-play candidates in hand, with their hand indices.
fn puppet_hand_cards(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(level3_puppet))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[All Turns]`: when a YOUR Token or YOUR [Puppet] Digimon is deleted, by suspending this Tamer,
/// you may play a level-3 [Puppet] Digimon from hand for free.
const ON_PUPPET_OR_TOKEN_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && (ctx.registry.get(&m.top).is_some_and(|d| d.is_token())
                    || m.facts.as_ref().is_some_and(|f| {
                        f.is_digimon && f.matches_trait(&query::TRAIT_EXACT_PUPPET)
                    }))
        }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: the offer stands whenever the suspend cost is payable — the hand pool is read after it.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, on the post-cost board.
            let cands = puppet_hand_cards(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((index, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: ctx.controller,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX7-063",
    name: "城之崎有紗",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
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
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Tokens or [Puppet] trait Digimon are deleted, by suspending this Tamer, you may play 1 level 3 Digimon card with the [Puppet] trait from your hand without paying the cost.",
                "【お互いのターン】自分のトークンか特徴に「パペット型」を持つ自分のデジモンが消滅したとき、このテイマーをレストさせることで、自分の手札から、特徴に「パペット型」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】我方的指示物或我方擁有「玩偶型」特徵的數碼寶貝消滅時，使此馴獸師休息，從我方手牌中，1張擁有「玩偶型」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当我方替代卡或我方拥有“玩偶型”特征的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并可以从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征的Lv.3数码宝贝卡牌。",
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
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PUPPET_OR_TOKEN_DELETED_STAGES,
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

    // A level-3 [Puppet] Digimon — the [All Turns] play payoff / the deleted trigger source.
    static PUPPET3: CardDef = CardDef {
        number: "T-PUP3",
        name: "Puppet3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A non-Puppet, non-token Digimon — must NOT trigger the [All Turns].
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase]: opponent has a Digimon → +1 memory; without one → no gain.
    #[test]
    fn start_of_main_gains_memory_only_when_opponent_has_a_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 1;
        g.players[0].battle.push(inst(1, &["EX7-063"], false));
        g.players[1].battle.push(inst(2, &["T-PLAIN"], false)); // opponent Digimon present
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            2,
            "gained 1 memory (opponent has a Digimon)"
        );
    }

    #[test]
    fn start_of_main_no_gain_without_opponent_digimon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 1;
        g.players[0].battle.push(inst(1, &["EX7-063"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 1, "no opponent Digimon → no gain");
    }

    // [All Turns]: your [Puppet] Digimon is deleted → suspend the Tamer, play a level-3 [Puppet] from
    // hand for free. Driven through a real opponent [Main] deleter (by_player = opponent).
    #[test]
    fn puppet_deleted_suspends_and_plays_level3_puppet() {
        static OPP_DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PUPPET3, &OPP_DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — [All Turns], so the reactor is live for p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-063"], false)); // Arisa
        g.players[0].battle.push(inst(2, &["T-PUP3"], false)); // your [Puppet] Digimon (deleted)
        g.players[0].hand = vec!["T-PUP3".into()]; // a level-3 [Puppet] to play
        g.players[1].battle.push(inst(9, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the suspend cost was paid"
        );
        // Two Puppet3mon now in the battle area (the played one + none survived) — the played copy.
        assert!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-PUP3"))
                .count()
                >= 1,
            "a level-3 [Puppet] Digimon was played from hand"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "the played card left the hand"
        );
    }

    // §15-7-5: an empty hand pool does not hide the gate — the suspend cost is payable, so the offer
    // stands, and accepting it really suspends the Tamer with nothing to play.
    #[test]
    fn the_gate_is_offered_with_no_level3_puppet_in_hand() {
        static OPP_DELETER: CardDef = CardDef {
            number: "T-DEL3",
            name: "Delmon3",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN, &PUPPET3, &OPP_DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-063"], false)); // the Tamer (unsuspended)
        g.players[0].battle.push(inst(2, &["T-PUP3"], false)); // a [Puppet] Digimon (deleted)
        g.players[0].hand = vec!["T-PLAIN".into()]; // no level-3 [Puppet] to play
        g.players[1].battle.push(inst(9, &["T-DEL3"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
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
                    == Some(&PLAY_GATE)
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
                        == Some(&PLAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate is offered with nothing to play");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid (the Tamer suspended)"
        );
        assert_eq!(c.players[0].hand.len(), 1, "nothing was played");
    }

    // The post-cost "may play" picker may be declined; the already-paid suspend remains.
    #[test]
    fn declining_the_paid_play_picker_keeps_arisa_suspended() {
        static OPP_DELETER: CardDef = CardDef {
            number: "T-DEL-DECLINE",
            name: "DeclineDelmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PUPPET3, &OPP_DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-063"], false));
        g.players[0].battle.push(inst(2, &["T-PUP3"], false));
        g.players[0].hand = vec!["T-PUP3".into()];
        g.players[1].battle.push(inst(9, &["T-DEL-DECLINE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut saw_paid_picker = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } if d.prompt.label.as_ref() == Some(&PLAY_PICK) => {
                    saw_paid_picker = true;
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .is_some_and(|i| i.suspended),
                        "the suspend cost is paid before the optional play picker"
                    );
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle, "decision loop must settle");
        assert!(
            saw_paid_picker,
            "a real Engine run reached the optional play picker"
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|c| c == "T-PUP3"));
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended)
        );
    }

    // [All Turns] negative: a deleted NON-Puppet, non-token Digimon does NOT trigger (no suspend).
    #[test]
    fn plain_deleted_does_not_trigger() {
        static OPP_DELETER: CardDef = CardDef {
            number: "T-DEL2",
            name: "Delmon2",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN, &PUPPET3, &OPP_DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-063"], false));
        g.players[0].battle.push(inst(2, &["T-PLAIN"], false)); // a non-Puppet Digimon (deleted)
        g.players[0].hand = vec!["T-PUP3".into()];
        g.players[1].battle.push(inst(9, &["T-DEL2"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("a non-Puppet non-token deletion must not offer the play")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "no suspend on a non-Puppet deletion"
        );
        assert_eq!(c.players[0].hand.len(), 1, "nothing played from hand");
    }

    // [Security]: a checked Arisa is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false)); // attacker
        g.players[0].security = vec!["EX7-063".into()];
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
                .any(|i| i.stack() == vec!["EX7-063".to_string()]),
            "Arisa entered the field as a Tamer from security"
        );
        assert!(c.players[0].security.is_empty());
    }
}
