//! BT20-087 Kota Domoto & Yuji Musya（堂本コータ＆武者ユージ） — Tamer / Black·Red / play cost 5 / [Chronicle].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Your Turn] When one of your [Chronicle] trait Digimon attacks, by suspending this Tamer, 1 of
//!     your Digimon on the field may digivolve into a level 6 or lower [Chronicle] trait Digimon card
//!     in the hand with the digivolution cost reduced by 1.
//!   (Rule) Name: Also treated as [Kota Domoto]/[Yuji Musya].
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q4428 — "1 of your Digimon on the field" includes the BREEDING area as well as the battle area.
//!   Q4429 — digivolving a BREEDING-area Digimon this way does NOT trigger that Digimon's
//!     [When Digivolving].
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7, §15-7-5, §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_087::SOURCE_PICK;
use crate::decision::prompt::catalog::bt20_087::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt20_087::TARGET_PICK;

/// "a level 6 or lower [Chronicle] trait Digimon card in the hand" (the digivolve target).
fn chronicle_le6(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|lv| lv <= 6)
        && crate::card_query::catalog::bt20_087::TRAIT_EXACT_1.matches(&d)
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

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return false;
    };
    let attacker = attacker.clone();
    crate::find_instance(ctx.game, &attacker).is_some_and(|(o, _)| o == ctx.controller)
        && top_card_def(ctx.game, ctx.registry, attacker)
            .is_some_and(|d| crate::card_query::catalog::bt20_087::TRAIT_EXACT_1.matches(&d))
}

const ON_CHRONICLE_ATTACKS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-4 "by suspending this Tamer" (optional; fail-closed when suspended / restricted).
        // §15-7-5: whether any source could line-accept a hand candidate is the benefit's business and is
        // read in the continuation.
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
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the sources and the hand candidates are read, and chosen, on the
            // post-cost board. The suspend is already paid, so every dead end here is `Nothing`.
            let sources = chronicle_sources(ctx);
            if sources.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // The may benefit can be declined after its Suspend cost is paid.
            let Some(source) = ctx
                .pick_from_iids_prompt(sources, 0, 1, &SOURCE_PICK)?
                .into_iter()
                .next()
            else {
                return Ok(Outcome::Nothing);
            };
            // The hand candidates whose line accepts THIS source.
            let cands: Vec<(usize, CardId)> = hand_chronicle_slots(ctx)
                .into_iter()
                .filter(|(index, _)| {
                    ctx.hand_digivolution_payment_allows(
                        &source,
                        *index,
                        &Payment::PrintedCost { discount: 1 },
                    )
                })
                .collect();
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(hand_index, _)) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: source,
                hand_index,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: crate::effect_evolution::catalog::bt20_087::RESPECT.mode(),
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            }]))
        }),
    }),
};

/// `(hand index, card)` for every ≤Lv.6 [Chronicle] Digimon card in the controller's hand.
fn hand_chronicle_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(chronicle_le6))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// Own field Digimon, including breeding, with a payable hand [Chronicle] route (Q4428).
fn chronicle_sources(ctx: &Ctx) -> Vec<Iid> {
    let hand = hand_chronicle_slots(ctx);
    if hand.is_empty() {
        return Vec::new();
    }
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .chain(
            ctx.game
                .breeding(ctx.controller)
                .map(|instance| instance.iid()),
        )
        .filter(|src| {
            hand.iter().any(|(index, _)| {
                ctx.hand_digivolution_payment_allows(
                    src,
                    *index,
                    &Payment::PrintedCost { discount: 1 },
                )
            })
        })
        .collect()
}

pub static CARD: CardDef = CardDef {
    number: "BT20-087",
    name: "堂本コータ＆武者ユージ",
    card_type: CardType::Tamer,
    colors: &[Color::Black, Color::Red],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::CHRONICLE],
    also_named: &["堂本コータ", "武者ユージ"],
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your [Chronicle] trait Digimon attacks, by suspending this Tamer, 1 of your Digimon on the field may digivolve into a level 6 or lower [Chronicle] trait Digimon card in the hand with the digivolution cost reduced by 1.",
                "【自分のターン】特徴に「クロニクル」を持つ自分のデジモンがアタックしたとき、このテイマーをレストさせることで、エリアの自分のデジモン1体を手札の特徴に「クロニクル」を持つLv.6以下のデジモンカードに支払う進化コスト-1で進化できる。",
                "【我方回合】我方擁有「編年史」特徵的數碼寶貝攻擊時，使此馴獸師休息，我方1隻區域的數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「編年史」特徵Lv.6以下的數碼寶貝卡。",
                "【我方的回合】当我方拥有“Chronicle”特征的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并可以将我方区域中1只数码宝贝以需支付的进化费用-1进化成手牌中拥有“Chronicle”特征且等级不高于Lv.6的数码宝贝卡牌。",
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
                stages: &ON_CHRONICLE_ATTACKS_STAGES,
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

    // A [Chronicle] Lv.4 attacker (red) with a red Lv.3 digivolve line — it can also be a source.
    static CHRONICLE4: CardDef = CardDef {
        number: "T-CHR4",
        name: "Chronmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CHRONICLE],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A ≤Lv.6 [Chronicle] Lv.5 hand target with a red Lv.4 line (cost 4) — the digivolve destination.
    static CHRONICLE5: CardDef = CardDef {
        number: "T-CHR5",
        name: "Chron5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::CHRONICLE],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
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

    #[test]
    fn dual_colour_card_is_black_and_red() {
        assert!(CARD.colors.contains(&Color::Black) && CARD.colors.contains(&Color::Red));
    }

    #[test]
    fn also_named_kota_and_yuji() {
        assert!(crate::test_name_is(&CARD, "堂本コータ"));
        assert!(crate::test_name_is(&CARD, "武者ユージ"));
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-087"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "≤2 memory set to 3");
    }

    // [Your Turn]: a [Chronicle] attacker → suspend the Tamer, a field source digivolves into a hand
    // ≤Lv.6 [Chronicle] with the cost reduced by 1 (line cost 4 − 1 = 3 paid).
    #[test]
    fn chronicle_attack_digivolves_source_into_hand_chronicle_discounted() {
        let reg = Registry::new(vec![&CARD, &CHRONICLE4, &CHRONICLE5, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT20-087"], false)); // the Tamer
        let mut atk = inst(2, &["T-CHR4"], false); // a [Chronicle] attacker / source
        atk.entered_turn = 0; // not summoning-sick → can attack
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-CHR5".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3]; // §8-1-3 draw
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend gate yes
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // single line → forced
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let source = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source");
        assert_eq!(
            source.stack_top().map(String::as_str),
            Some("T-CHR5"),
            "the source digivolved into the hand ≤Lv.6 [Chronicle]"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        // The forced player attack already resolved (security removed) and the digivolve paid 4 − 1 = 3.
        assert_eq!(c.memory, 8 - 3, "line cost 4 reduced by 1 → 3 paid");
    }

    #[test]
    fn chronicle_attack_evolves_real_breeding_source_draws_once_without_when_digivolving() {
        let reg = Registry::new(vec![
            &CARD,
            &CHRONICLE4,
            &CHRONICLE5,
            &PLAIN,
            &crate::cards::card_bt20_054::CARD,
            &crate::cards::card_bt20_056::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT20-087"], false)); // the Tamer
        let mut atk = inst(2, &["T-CHR4"], false); // a [Chronicle] attacker / source
        atk.entered_turn = 0; // not summoning-sick → can attack
        g.players[0].battle.push(atk);
        g.players[0].breeding.push(inst(9, &["BT20-054"], false));
        g.players[0].hand = vec!["BT20-056".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3]; // §8-1-3 draw
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend gate yes
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // single line → forced
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            c.players[0].breeding[0].stack_top().map(String::as_str),
            Some("BT20-056")
        );
        assert_eq!(c.players[0].deck.len(), 2, "one digivolution draw");
        assert_eq!(c.players[0].hand, vec!["T-PLAIN".to_string()]);
        assert!(
            c.players[0].security.is_empty(),
            "breeding Alphamon does not activate Recovery +1"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        // The forced player attack already resolved (security removed) and the digivolve paid 4 − 1 = 3.
        assert_eq!(c.memory, 8 - 2, "Alphamon cost 3 reduced by 1");
    }

    // REVERT-PROOF: declining the suspend gate → no suspend, no digivolve.
    #[test]
    fn declining_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &CHRONICLE4, &CHRONICLE5, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT20-087"], false));
        let mut atk = inst(2, &["T-CHR4"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-CHR5".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let source = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source");
        assert_eq!(
            source.stack_top().map(String::as_str),
            Some("T-CHR4"),
            "no digivolve on decline"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the Tamer not suspended on decline"
        );
    }

    // §15-7-5: with no ≤Lv.6 [Chronicle] in hand the suspend gate is still offered, and saying yes
    // really suspends the Tamer — the digivolve simply has nowhere to go.
    #[test]
    fn the_suspend_gate_is_offered_with_no_chronicle_in_hand() {
        let reg = Registry::new(vec![&CARD, &CHRONICLE4, &CHRONICLE5, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT20-087"], false));
        let mut atk = inst(2, &["T-CHR4"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-PLAIN".into()]; // no ≤Lv.6 [Chronicle] to digivolve into
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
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
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-CHR4"),
            "nothing digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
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
        g.players[0].security = vec!["BT20-087".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-087")),
            "Kota & Yuji played from security for free"
        );
    }

    #[test]
    fn paid_suspend_candidates_cannot_reuse_prefix_cost_but_can_pay_another_helper() {
        static COST_GATE: PromptRef = PromptRef::new(
            "Suspend the helper?",
            "補助をレストさせる？",
            "使輔助數碼寶貝休息？",
            "使辅助数码宝贝休息？",
        );
        static SOURCE: CardDef = CardDef {
            number: "T-BT20-087-REDUCER",
            name: "Chronicle source",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            traits: &[crate::TypeTrait::CHRONICLE],
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: Some(EffectCondition::AtActivation(|ctx| {
                        ctx.event.subject() == ctx.self_iid.clone()
                    })),
                    run: |ctx| {
                        Ok(if ctx.pick_yesno_prompt(&COST_GATE)? {
                            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![crate::OpData::Suspend {
                                    iid: ctx.game.test_reference(3),
                                }],
                                replace: crate::ReplaceData::ReduceDigivolveCost(2),
                            })
                        } else {
                            crate::OutcomeData::Nothing
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-BT20-087-COST13",
            name: "Chronicle result",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            traits: &[crate::TypeTrait::CHRONICLE],
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(4),
                cost: 13,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOURCE, &INTO, &PLAIN]);
        for another_helper in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 0;
            g.next_iid = 10;
            let tamer = if another_helper { 1 } else { 3 };
            let mut attacker = inst(2, &[SOURCE.number], false);
            attacker.entered_turn = 0;
            g.players[0].battle = vec![inst(tamer, &[CARD.number], false), attacker];
            if another_helper {
                g.players[0].battle.push(inst(3, &[PLAIN.number], false));
            }
            g.players[0].hand = vec![INTO.number.into()];
            g.players[0].deck = vec![PLAIN.number.into(); 2];
            g.players[1].security = vec![SecCard::down(PLAIN.number.into())];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(SUSPEND_GATE.text())
            );
            assert_eq!(e.decision().unwrap().prompt.unavailable_bool_answer, None);
            let mut declined = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                declined.answer_choice(Answer::Bool(false)),
                StepResult::Idle
            );
            assert!(!declined.committed().players[0].battle[0].suspended);
            let step = e.answer_choice(Answer::Bool(true));
            if !another_helper {
                assert_eq!(step, StepResult::Idle);
                assert!(e.committed().players[0].battle[0].suspended);
                assert_eq!(e.committed().players[0].hand, [INTO.number]);
                assert_eq!(e.committed().players[0].battle[1].stack(), &[SOURCE.number]);
                assert_eq!(e.committed().memory, 0);
                continue;
            }
            assert_eq!(step, StepResult::AwaitDecision);
            assert!(e.game().players[0].battle[0].suspended);
            assert!(!e.game().players[0].battle[2].suspended);
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(SOURCE_PICK.text())
            );
            let DecisionKind::ChooseDigimon { options, .. } = &e.decision().unwrap().kind else {
                panic!("expected payable source pick");
            };
            assert_eq!(options, &vec![2]);
            let mut no_benefit = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                no_benefit.answer_choice(Answer::Iids(vec![])),
                StepResult::Idle
            );
            assert!(no_benefit.committed().players[0].battle[0].suspended);
            assert!(!no_benefit.committed().players[0].battle[2].suspended);
            assert_eq!(
                no_benefit.committed().players[0].battle[1].stack(),
                &[SOURCE.number]
            );
            assert_eq!(no_benefit.committed().players[0].hand, [INTO.number]);
            assert_eq!(no_benefit.committed().memory, 0);
            assert_eq!(no_benefit.committed().next_digivolve_discount, 0);
            let mut restored = Engine::restore(e.snapshot(), &reg);
            for engine in [&mut e, &mut restored] {
                assert_eq!(
                    engine.answer_choice(Answer::Iids(vec![2])),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    engine.decision().unwrap().prompt.label.as_ref(),
                    Some(TARGET_PICK.text())
                );
                assert_eq!(
                    engine.answer_choice(Answer::Indices(vec![0])),
                    StepResult::Idle
                );
                assert!(engine.committed().players[0].battle[0].suspended);
                assert!(engine.committed().players[0].battle[2].suspended);
                assert_eq!(
                    engine.committed().players[0].battle[1]
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some(INTO.number)
                );
                assert_eq!(engine.committed().memory, -10);
                assert_eq!(engine.committed().next_digivolve_discount, 0);
            }
            assert_eq!(
                serde_json::to_value(e.committed()).unwrap(),
                serde_json::to_value(restored.committed()).unwrap()
            );
        }
    }
}
