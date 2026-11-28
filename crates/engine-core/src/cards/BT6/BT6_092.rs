//! BT6-092 Menoa Bellucci（メノア・ベルッチ） — White Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!         [Your Turn] When you play an [Eosmon], you may suspend this Tamer to reveal the top 3
//!           cards of your deck. Add 1 Tamer card or 1 Digimon card with [Eosmon] in its name among
//!           them to your hand. Place the remaining cards at the bottom of your deck in any order.
//!         [Opponent's Turn] While you have an [Eosmon] in play, your opponent's Tamers don't
//!           unsuspend during their unsuspend phase.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.

use crate::card_query::catalog::bt6_092 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_092::ADD_PICK;
use crate::decision::prompt::catalog::bt6_092::SUSPEND_GATE;

/// A revealed card eligible to add: a Tamer, OR a Digimon whose name contains [Eosmon].
fn add_eligible(def: &impl CardFacts) -> bool {
    def.is_tamer_card() || (def.is_digimon_card() && def.matches_name(&query::NAME_CONTAINS_EOSMON))
}

fn is_tamer(def: &FieldCard<'_>, _inst: crate::CardInstanceRead<'_>) -> bool {
    def.is_tamer()
}

/// §2-3-1-2 "While you have an [Eosmon] in play" — any battle-area card (Digimon or Tamer) on
/// the controller's side named exactly [Eosmon].
fn controls_eosmon(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.matches_name(&query::NAME_EXACT_EOSMON)
    })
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

fn on_eosmon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts {
            facts: Some(facts), ..
        } = play.receipt()
        else {
            return false;
        };
        ctx.game.turn() == ctx.controller
            && facts.owner == ctx.controller
            && facts.is_digimon
            && facts.matches_name(&query::NAME_EXACT_EOSMON)
    })
}

const ON_EOSMON_PLAYED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an already-suspended Tamer (or one under a "can't suspend" lock) can't pay.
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
            let p = ctx.controller;

            // offset 0 = the very top = the last `Vec` element; the eligible revealed cards →
            // candidates. Mandatory pick (forced when exactly one) when a candidate exists.
            // §15-7-2: reveal and pick only once the suspend really happened.
            Ok(Outcome::reveal(
                p,
                3,
                RevealRemainder::DeckBottom,
                move |ctx, batch| {
                    let reveal = ctx.revealed(&batch);
                    let to_hand_offsets = pick_cards_from_revealed_where(
                        ctx,
                        &reveal,
                        add_eligible,
                        1,
                        1,
                        &ADD_PICK,
                    )?;
                    Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                        batch,
                        routes: vec![RevealRoute::Hand(to_hand_offsets)],
                        rest: RevealRemainder::DeckBottom,
                    }]))
                },
            ))
        }),
    }),
};

fn opponent_tamer_cant_unsuspend_condition(pctx: &PersistentCtx) -> bool {
    // "While you have an [Eosmon] in play" — gate the board-static restriction on the controller's
    // own board (the recipient is the opponent's Tamer, scoped by `OpponentInstanceMatching`).
    controls_eosmon(pctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT6-092",
    name: "メノア・ベルッチ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(is_tamer),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: opponent_tamer_cant_unsuspend_condition,
            grants: &[Modifier::Restrict(Restriction::Unsuspend)],
        },
    }],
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
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play an [Eosmon], you may suspend this Tamer to reveal the top 3 cards of your deck. Add 1 Tamer card or 1 Digimon card with [Eosmon] in its name among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【自分のターン】自分の「エオスモン」が登場したとき、このテイマーをレストさせることで、自分のデッキの上から3枚オープンする。その中のテイマーカードか、名称に「エオスモン」を含むデジモンカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【我方回合】我方的「厄俄斯獸」登場時，使此馴獸師休息，並從我方卡組最上面翻開3張卡片。將其中1張馴獸師卡或名稱包含「厄俄斯獸」的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【我方的回合】当我方的“厄俄斯兽”登场时，可将此驯兽师转换为休息状态，并翻开我方卡组最上方的3张卡牌。将其中1张驯兽师卡牌或名称中包含“厄俄斯兽”的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(on_eosmon_played_trigger)),
                stages: &ON_EOSMON_PLAYED_STAGES,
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

    static EOSMON: CardDef = CardDef {
        number: "T-EOS",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTM",
        name: "Opptamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: memory 1 (≤2) → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.players[0].battle.push(stack_of(1, &["BT6-092"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
    }

    // [Your Turn]: playing an Eosmon from hand triggers the reveal-add (suspend the Tamer, add the
    // revealed Tamer to hand, rest to deck bottom).
    #[test]
    fn playing_eosmon_reveals_and_adds() {
        let reg = Registry::new(vec![&CARD, &EOSMON, &OTHER_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["BT6-092"], false)); // Menoa
        g.players[0].hand = vec!["T-EOS".into()]; // the Eosmon to play
        // top 3 (tail = top): a Tamer, a filler, an Eosmon Digimon — eligible = Tamer + Eosmon.
        g.players[0].deck = vec!["T-EOS".into(), "T-FILL".into(), "T-TAM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            let d = e.decision().expect("decision");
            r = if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                saw_gate = true;
                e.answer_choice(Answer::Bool(true))
            } else if d.prompt.label.as_ref() == Some(&ADD_PICK) {
                // candidates = [the Tamer (offset 0), the Eosmon (offset 2)] → add the Tamer (index 0).
                e.answer_choice(Answer::Indices(vec![0]))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        assert!(saw_gate, "the suspend gate fired on playing an Eosmon");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TAM"),
            "added the Tamer"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-FILL"),
            "filler to deck bottom"
        );
    }

    // [Opponent's Turn] persistent: while you have an Eosmon, the opponent's Tamers can't unsuspend.
    #[test]
    fn opponent_tamers_cant_unsuspend_with_eosmon() {
        let reg = Registry::new(vec![&CARD, &EOSMON, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.players[0].battle.push(stack_of(1, &["BT6-092"], false)); // Menoa (yours)
        g.players[0].battle.push(stack_of(2, &["T-EOS"], false)); // an Eosmon (yours) → condition met
        g.players[1].battle.push(stack_of(10, &["T-OTM"], true)); // opp Tamer
        crate::persistent_test_support::assert_unsuspend_allowed(&g, &reg, 10, false);
        assert!(
            crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "opp Tamer is locked while you control an Eosmon"
        );
    }

    // Without an Eosmon, the opponent's Tamers are NOT locked.
    #[test]
    fn opponent_tamers_unaffected_without_eosmon() {
        let reg = Registry::new(vec![&CARD, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 1;
        g.players[0].battle.push(stack_of(1, &["BT6-092"], false)); // Menoa, no Eosmon
        g.players[1].battle.push(stack_of(10, &["T-OTM"], true));
        assert!(
            !crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "no Eosmon → no lock"
        );
    }

    // The persistent is [Opponent's Turn] only — on YOUR turn it is inactive.
    #[test]
    fn lock_inactive_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &EOSMON, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.players[0].battle.push(stack_of(1, &["BT6-092"], false));
        g.players[0].battle.push(stack_of(2, &["T-EOS"], false));
        g.players[1].battle.push(stack_of(10, &["T-OTM"], true));
        assert!(
            !crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the lock is [Opponent's Turn] only"
        );
    }

    // [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(stack_of(1, &["T-FILL"], false));
        g.players[0].security = vec!["BT6-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT6-092".to_string()])
        );
    }
    fn resolve_after_restore(engine: &mut Engine<'_>, mut result: StepResult) {
        for _ in 0..60 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => Answer::Indices(constraints.complete_order(selected, selected).unwrap()),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                    options
                        .iter()
                        .take(usize::from((*min).max(1)))
                        .copied()
                        .collect(),
                ),
                DecisionKind::ChooseCards { min, .. } => {
                    Answer::Indices((0..usize::from((*min).max(1))).collect())
                }
                DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
                kind => panic!("unexpected decision: {kind:?}"),
            };
            let wire = serde_json::to_string(&engine.snapshot()).unwrap();
            *engine = Engine::restore(serde_json::from_str(&wire).unwrap(), engine.registry());
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
    }

    #[test]
    fn zero_dp_eosmon_play_still_pays_to_search() {
        let reg = card_registry();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn = 1;
        game.turn_count = 2;
        game.memory = -1;
        game.next_iid = 100;
        game.players[1]
            .battle
            .push(Instance::new(9, vec!["BT2-111".into()]));
        game.players[1].hand = vec!["EX4-074".into()];
        game.players[1].deck = vec!["BT16-051".into(); 6];
        game.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        game.players[0].hand = vec!["BT6-083".into()];
        // The initial draw takes the final Dorumon; the later top three contain exactly one
        // searchable card, a distinct Tamer whose movement can be checked independently.
        game.players[0].deck = vec![
            "BT16-051".into(),
            "BT16-051".into(),
            "BT16-051".into(),
            "BT16-051".into(),
            "BT6-091".into(),
            "BT16-051".into(),
        ];
        let mut engine = Engine::new(game, &reg);
        let step = engine.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 9,
        });
        resolve_after_restore(&mut engine, step);
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(engine.committed().memory, 4);
        let hand_before = engine.committed().players[0].hand.len();
        assert!(
            !engine.committed().players[0]
                .hand
                .iter()
                .any(|card| card == "BT6-091")
        );
        let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        resolve_after_restore(&mut engine, step);
        let played_iid = engine
            .events()
            .iter()
            .find_map(|event| match event {
                ClientEvent::Played { card, .. } if card.card.as_deref() == Some("BT6-083") => {
                    card.iid
                }
                _ => None,
            })
            .expect("the triggering Digimon was played");
        let deleted_at = engine.events().iter().position(|event| matches!(event,
            ClientEvent::Deleted { card, cause: Cause::DpZero, .. } if card.iid == Some(played_iid)
        )).expect("the triggering Digimon was deleted by the DP rule check");
        let activated_at = engine.events().iter().position(|event| matches!(event,
            ClientEvent::EffectActivated { source, .. } if source.iid == Some(1) && source.card.as_deref() == Some(CARD.number)
        )).expect("the observer's effect activated");
        assert!(
            deleted_at < activated_at,
            "the triggering Digimon must leave before the observer's effect activates"
        );
        assert!(
            !engine.events().iter().any(|event| matches!(event,
                ClientEvent::EffectActivated { source, timing: Some(EffectTiming::OnPlay), .. }
                    if source.iid == Some(played_iid) && source.card.as_deref() == Some("BT6-083")
            )),
            "the deleted Eosmon cannot activate its own On Play effect"
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card == "BT6-083")
        );
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .find(|card| card.iid == 1)
                .unwrap()
                .suspended,
            "Menoa still pays the suspend cost"
        );
        assert!(
            engine.committed().players[0]
                .hand
                .iter()
                .any(|card| card == "BT6-091"),
            "the search actually adds the distinct Tamer"
        );
        assert!(
            engine.events().iter().any(|event| matches!(event,
                ClientEvent::Moved { from: Zone::DeckTop, to: Zone::Hand, cards, .. }
                    if cards.iter().any(|card| card.as_deref() == Some("BT6-091"))
            )),
            "the search reports the revealed Tamer moving to hand"
        );
        assert_eq!(
            engine.committed().players[0].hand.len(),
            hand_before,
            "played Eosmon leaves hand and one searched Tamer replaces it"
        );
        assert_eq!(
            engine.committed().players[0].deck.len(),
            4,
            "one start-of-turn draw and one search from six cards"
        );
    }
}
