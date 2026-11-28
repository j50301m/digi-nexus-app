//! BT19-082 Yao Qinglan（姚青嵐） — Tamer / Blue / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Your Turn] When any of your Digimon with [Aqua] or [Sea Animal] in any of their traits attack, by
//!     suspending this Tamer, you may place 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal]
//!     in any of its traits from your hand as any of their bottom digivolution card.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_082::PLACE_PICK;
use crate::decision::prompt::catalog::bt19_082::SUSPEND_GATE;

/// "[Aqua] or [Sea Animal] in any of its traits" (the attacker-trait gate).
fn aqua_or_sea_animal(d: &impl CardTraits) -> bool {
    has_aqua_trait(d, &crate::card_query::catalog::bt19_082::TRAIT_CONTAINS_1)
}

/// A level 5 or lower Digimon card with the [Aqua] or [Sea Animal] trait (the hand-place candidate).
fn le5_aqua_or_sea_animal_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|lv| lv <= 5)
        && aqua_or_sea_animal(&d)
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
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    top_card_def(ctx.game, ctx.registry, attacker).is_some_and(|d| aqua_or_sea_animal(&d))
}

const WHEN_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Attacking { iid: _attacker, .. } = ctx.event.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer. §15-7-5: the card to place is the BENEFIT's candidate, so an
        // empty hand does not withhold the offer. Single optional gate.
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
            let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            // §15-7-2 / §15-8-3-7: the card to place is chosen from the hand the cost left behind.
            let cands = place_candidates(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(hand_index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::PlaceHandCardUnderAsDigivolution {
                    host: attacker,
                    hand_index,
                    bottom: true,
                },
            ]))
        }),
    }),
};

/// `(hand index, card)` for every ≤Lv.5 [Aqua]/[Sea Animal] Digimon card in the controller's hand.
fn place_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(le5_aqua_or_sea_animal_digimon)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

pub static CARD: CardDef = CardDef {
    number: "BT19-082",
    name: "姚青嵐",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon with [Aqua] or [Sea Animal] in any of their traits attack, by suspending this Tamer, you may place 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as any of their bottom digivolution card.",
                "【自分のターン】特徴に「水棲」を含む自分のデジモンがアタックしたとき、このテイマーをレストさせることで、自分の手札から、特徴に「水棲」を含むLv.5以下のデジモンカード1枚をそのデジモンの進化元の下に置ける。",
                "【我方回合】我方含有「水棲」特徵的數碼寶貝攻擊時，使此馴獸師休息，從我方手牌中，可將1張含有「水棲」特徵Lv.5以下的數碼寶貝卡放置在該數碼寶貝的進化元下面。",
                "【我方的回合】当我方特征中包含“水栖”的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并可以从我方的手牌中，将1张特征中包含“水栖”且等级不高于Lv.5的数码宝贝卡牌置于该数码宝贝的进化源最下方。",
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
                stages: &WHEN_YOU_ATTACK_STAGES,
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

    // A blue [Aqua] Digimon attacker (not summoning-sick).
    static AQUA_ATTACKER: CardDef = CardDef {
        number: "T-AQA",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    // A ≤Lv.5 [Sea Animal] Digimon in hand to place under the attacker.
    static SEA_HAND: CardDef = CardDef {
        number: "T-SEA",
        name: "Seamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    // A non-[Aqua]/[Sea Animal] attacker (the trigger must NOT fire for it).
    static PLAIN_ATTACKER: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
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

    #[test]
    fn start_of_turn_sets_memory_to_3() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = game();
        g.phase = Phase::Unsuspend;
        g.memory = 2;
        g.players[0].battle.push(on_field(1, "BT19-082"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3 (≤2)");
    }

    // [Your Turn]: attacking with an [Aqua] Digimon → suspend Tamer + place a [Sea Animal] from hand
    // under the attacker as its bottom digivolution card.
    #[test]
    fn attack_aqua_places_sea_animal_under_attacker() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &AQUA_ATTACKER, &SEA_HAND, &FILLER]);
            let mut g = game();
            g.players[0].battle.push(on_field(1, "BT19-082")); // Tamer
            let mut atk = on_field(2, "T-AQA"); // [Aqua] attacker, not sick
            atk.entered_turn = 0;
            g.players[0].battle.push(atk);
            g.players[0].hand = vec!["T-SEA".into()];
            g.players[1].security = vec!["T-FILL".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    } // suspend + place
                    DecisionKind::ChooseCards { min, .. } => {
                        assert_eq!(min, 0, "the paid benefit remains optional");
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    // Default picker: default queue order (ask each gate).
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
                "Tamer suspended as the cost"
            );
            let atk = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("attacker");
            // Placed at the BOTTOM (index 0) under the attacker's top.
            assert_eq!(
                atk.stack_bottom().map(String::as_str),
                Some(if accept { "T-SEA" } else { "T-AQA" }),
                "[Sea Animal] placed at the bottom"
            );
            assert_eq!(
                atk.stack_top().map(String::as_str),
                Some("T-AQA"),
                "attacker still the top"
            );
            assert_eq!(
                !c.players[0].hand.iter().any(|x| x == "T-SEA"),
                accept,
                "the placed card left the hand"
            );
        }
    }

    // §15-7-5: no eligible hand card is the benefit being empty — the cost's gate is still offered,
    // the Tamer really suspends, and no "processing condition unmet" is reported.
    #[test]
    fn the_suspend_gate_is_offered_with_nothing_to_place() {
        let reg = Registry::new(vec![&CARD, &AQUA_ATTACKER, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT19-082"));
        let mut atk = on_field(2, "T-AQA");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-FILL".into()]; // no [Aqua]/[Sea Animal] Digimon to place
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the suspend gate was still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // A non-[Aqua]/[Sea Animal] attacker → the trigger does NOT fire (no gate).
    #[test]
    fn non_aqua_attacker_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &PLAIN_ATTACKER, &SEA_HAND, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT19-082"));
        let mut atk = on_field(2, "T-PLAIN");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-SEA".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut saw_yesno = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_yesno = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !saw_yesno,
            "no suspend gate for a non-[Aqua]/[Sea Animal] attacker"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer not suspended"
        );
    }

    #[test]
    fn security_plays_yao_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT19-082".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-082")),
            "Yao played from security for free"
        );
    }
}
