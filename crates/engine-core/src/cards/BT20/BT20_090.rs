//! BT20-090 Yuuki（ユウキ） — Tamer / Purple / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [End of Your Turn] If you have 4 or fewer cards in your hand, by suspending this Tamer, 1 of your
//!     [Dark Dragon] or [Evil Dragon] trait Digimon may attack a player.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q4431 — with two copies, both [End of Your Turn] effects trigger simultaneously; you attack with
//!     the first, and the second can't declare a new attack DURING an attack.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7, §15-7-5, §16-16.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_090::ATTACK_PICK;
use crate::decision::prompt::catalog::bt20_090::SUSPEND_GATE;

/// "a [Dark Dragon] or [Evil Dragon] trait Digimon" (the attacker candidate).
fn dark_or_evil_dragon(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt20_090::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt20_090::TRAIT_EXACT_2.matches(&d)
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

const END_OF_TURN_DRAGON_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [End of YOUR Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "If you have 4 or fewer cards in your hand."
        let hand_le4 = ctx.game.hand_len(ctx.controller) <= 4;
        if !hand_le4 {
            return false;
        }
        // §15-7-5: whether you field a [Dark Dragon]/[Evil Dragon] to attack with is the benefit's
        // business and is read in the continuation.
        // §15-7-4 "by suspending this Tamer" (optional cost; fail-closed when suspended / restricted).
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
            // §15-8-3-7: the attacker candidates are read on the post-cost board. "1 of your … may
            // attack" — the optional choice of WHICH Digimon (0/1 labeled pick); the suspend is
            // already paid, so declining is `Nothing`.
            let cands = dragon_attackers(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(attacker) = ctx
                .pick_from_iids_prompt(cands, 0, 1, &ATTACK_PICK)?
                .into_iter()
                .next()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                attacker,
                scope: OptionalAttackScope::Player,
                end_of_turn: true,
            }]))
        }),
    }),
};

/// The controller's [Dark Dragon]/[Evil Dragon] field Digimon (the attacker candidates).
fn dragon_attackers(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| dark_or_evil_dragon(&d))
        })
        .collect()
}

pub static CARD: CardDef = CardDef {
    number: "BT20-090",
    name: "ユウキ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] If you have 4 or fewer cards in your hand, by suspending this Tamer, 1 of your [Dark Dragon] or [Evil Dragon] trait Digimon may attack a player.",
                "【自分のターン終了時】自分の手札が4枚以下なら、このテイマーをレストさせることで、特徴に「魔竜型」/「邪竜型」を持つ自分のデジモン1体でプレイヤーにアタックできる。",
                "【我方回合結束時】若我方手牌在4張卡片以下，使此馴獸師休息，可以使用我方1隻擁有「魔龍型」/「邪龍型」特徵的數碼寶貝攻擊玩家。",
                "【我方的回合结束时】若我方持有的手牌不多于4张，则可将此驯兽师转换为休息状态，并可以用我方1只拥有“魔龙型”/“邪龙型”特征的数码宝贝攻击玩家。",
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
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_DRAGON_ATTACK_STAGES,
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

    // A [Dark Dragon] Digimon (the attacker candidate).
    static DRAGON: CardDef = CardDef {
        number: "T-DRG",
        name: "Dragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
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
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-090"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "≤2 memory set to 3");
    }

    // [End of Your Turn]: ≤4 hand + a [Dark Dragon] Digimon → suspend the Tamer, the dragon attacks the
    // player (checks away security).
    #[test]
    fn end_of_turn_dragon_attacks_player() {
        let reg = Registry::new(vec![&CARD, &DRAGON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-090"], false)); // the Tamer (unsuspended)
        let mut drg = inst(2, &["T-DRG"], false); // the [Dark Dragon] (not summoning-sick)
        drg.entered_turn = 0;
        g.players[0].battle.push(drg);
        g.players[0].hand = vec!["T-PLAIN".into()]; // 1 ≤ 4 cards
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if !options.is_empty() => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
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
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the dragon's player attack checked away the security"
        );
    }

    // §15-7-5: with no [Dark Dragon]/[Evil Dragon] to attack with, the gate is still offered and
    // saying yes really suspends the Tamer.
    #[test]
    fn the_suspend_gate_is_offered_with_no_dragon_to_attack() {
        let reg = Registry::new(vec![&CARD, &DRAGON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-090"], false));
        let mut plain = inst(2, &["T-PLAIN"], false); // not a [Dark Dragon]/[Evil Dragon]
        plain.entered_turn = 0;
        g.players[0].battle.push(plain);
        g.players[0].hand = vec!["T-PLAIN".into()]; // 1 ≤ 4
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the suspend gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "nobody attacked (no eligible dragon)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // REVERT-PROOF: with MORE than 4 cards in hand, the effect does nothing.
    #[test]
    fn more_than_four_cards_does_nothing() {
        let reg = Registry::new(vec![&CARD, &DRAGON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-090"], false));
        let mut drg = inst(2, &["T-DRG"], false);
        drg.entered_turn = 0;
        g.players[0].battle.push(drg);
        g.players[0].hand = vec!["T-PLAIN".into(); 5]; // 5 > 4
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the Tamer not suspended (>4 cards in hand)"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no attack (>4 cards in hand)"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["BT20-090".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-090")),
            "Yuuki played from security for free"
        );
    }
}
