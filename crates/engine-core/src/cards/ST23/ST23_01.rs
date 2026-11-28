//! ST23-01 Kekkomon（ケッコモン） — Green Digi-Egg, Lv.2, In-Training, [Lesser][Glowing Dawn][BEATBREAK].
//! Digivolve: (none — a Digi-Egg).
//! Effect: (none)
//! Inherited: [When Attacking] [Once Per Turn] By trashing the bottom face-down card from under
//!            any of your Tamers, this Digimon may digivolve into a [Glowing Dawn] trait Digimon
//!            card in the hand with the cost reduced by 2.
//! Security: (none)
//! JA inherited: 【アタック時】[ターン1回]自分のテイマーの下にある裏向きのカードを下から1枚破棄
//!               することで、このデジモンを手札の特徴「グローイングドーン」を持つデジモンカードに
//!               支払うコスト-2で進化できる。
//!
//! References: §1-3-9, §15-7, §15-7-2, §15-7-4, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st23_01::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::st23_01::TRASH_DIGIVOLVE_GATE;

// Inherited [When Attacking] [Once Per Turn]: by trashing the bottom stored face-down card
// under one of your Tamers, this Digimon may digivolve into a hand [Glowing Dawn] Digimon
// card with the cost reduced by 2.
/// The hand [Glowing Dawn] Digimon cards `host` may digivolve into. The −2 waives nothing but
/// memory: a "can't digivolve" restriction on the host leaves this set empty, and the hand card's
/// own printed line must accept the host's CURRENT top.
fn digivolve_targets(ctx: &Ctx, host: Iid) -> Vec<usize> {
    ctx.blast_digivolve_candidates(&host, CardZone::Hand, &|d| {
        d.printed_card_type() == CardType::Digimon
            && glowing_dawn(&d, &crate::card_query::catalog::st23_01::TRAIT_EXACT_1)
    })
}

static INHERITED_ATTACK_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_host) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(host) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            // §15-8-3-7: the digivolve targets are read on the post-payment board.
            let cands = digivolve_targets(ctx, host.clone());
            let Some(&pick) = ctx
                .pick_from_cards_prompt(
                    cands
                        .iter()
                        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                        .collect(),
                    0,
                    1,
                    &DIGIVOLVE_PICK,
                )?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(into) = cands.get(pick).cloned() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
                target: host,
                hand_index: into,
                payment: Payment::PrintedCost { discount: 2 },
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST23-01",
    name: "ケッコモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターン1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] By trashing the bottom face-down card from under any of your Tamers, this Digimon may digivolve into a [Glowing Dawn] trait Digimon card in the hand with the cost reduced by 2.",
            "【アタック時】[ターン1回]自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、このデジモンを手札の特徴「グローイングドーン」を持つデジモンカードに支払うコスト-2で進化できる。",
            "【攻擊時】［每回合1次］從最下面廢除1張我方馴獸師下面背面朝上的卡片，此數碼寶貝可以耗費消耗值-2進化成手牌中擁有「灼熱黎明」特徵的數碼寶貝卡。",
            "【攻击时】[每回合1次]可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以将此数码宝贝以需支付的费用-2进化成手牌中拥有“光辉黎明”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &INHERITED_ATTACK_DIGIVOLVE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The green Lv.3 carrier top — the [Glowing Dawn] lines below accept it.
    static G3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] Lv.4 with line "green Lv.3: cost 3" — pays 3 − 2 = 1.
    static GD4: CardDef = CardDef {
        number: "T-GD4",
        name: "GDFourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] Lv.4 with line cost 1 — the §1-3-9 floor: pays max(1 − 2, 0) = 0.
    static GDCHEAP: CardDef = CardDef {
        number: "T-GDCHEAP",
        name: "GDCheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] Lv.5 whose trait line accepts a Lv.4 GD top — the would-be SECOND
    // digivolve in the OPT test.
    static GD5: CardDef = CardDef {
        number: "T-GD5",
        name: "GDFivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &["グローイングドーン"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A line-accepting Lv.4 WITHOUT the trait — must never be offered.
    static NGD4: CardDef = CardDef {
        number: "T-NGD4",
        name: "Plainfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // The storing Tamer paying the trash cost.
    static TAM: CardDef = CardDef {
        number: "T-TAM",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A weak enemy security Digimon for the OPT test's security checks (no decisions).
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &G3, &GD4, &GDCHEAP, &GD5, &NGD4, &TAM, &FOE, &FILLER,
        ])
    }

    /// p0 main phase, memory 10: the Kekkomon-carrying attacker (iid 1) + a Tamer (iid 5)
    /// storing `stored` face-down cards, with `hand` in hand.
    fn game(hand: &[&str], stored: usize) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST23-01", "T-G3"])];
        let mut t = inst(5, &["T-TAM"]);
        t.set_stored_facedown(vec!["T-FILL".into(); stored]);
        g.players[0].battle.push(t);
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g
    }

    // Attacking offers the trash-gate; paying it makes the pick mandatory (only the
    // [Glowing Dawn] card is offered — the traitless line-accepting card is not) and the
    // digivolve pays the printed line (3) − 2 = 1. The stored card lands in the trash.
    #[test]
    fn attack_offers_trash_gate_then_digivolves_at_minus_two() {
        let reg = registry();
        let g = game(&["T-GD4", "T-NGD4"], 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // Gate first (labeled), then the mandatory pick (labeled) — order.
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(TRASH_DIGIVOLVE_GATE.text().clone())
        );
        r = e.answer_choice(Answer::Iids(vec![5]));
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-GD4".to_string()],
                    "only the [Glowing Dawn] Digimon qualifies"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["ST23-01", "T-G3", "T-GD4"],
            "digivolved onto the attacker"
        );
        assert_eq!(c.memory, 10 - 1, "paid line 3 − 2 = 1");
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the stored card was paid"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string())
        );
        assert_eq!(c.players[0].deck.len(), 1, "§8-1-3 digivolve draw");
    }

    // §1-3-9 floor: a printed line of 1 with the −2 reduction pays 0.
    #[test]
    fn discount_floors_at_zero() {
        let reg = registry();
        let g = game(&["T-GDCHEAP"], 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-GDCHEAP")
        );
        assert_eq!(c.memory, 10, "max(1 − 2, 0) = 0 paid");
    }

    // No stocked Tamer ⇒ the helper has nothing to pay with: no gate, no pick, no digivolve.
    #[test]
    fn no_stocked_tamer_asks_nothing() {
        let reg = registry();
        let g = game(&["T-GD4"], 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "no decision at all"
        );
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack().len(), 2, "no digivolve");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GD4".to_string())
        );
        assert_eq!(c.memory, 10, "nothing paid");
    }

    // §15-7-5 (ruling 99): with a stocked Tamer the trash gate is offered even when no hand card
    // qualifies as a digivolve target. Opting in really trashes the stored card, the digivolve half
    // finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_trash_gate_is_offered_with_no_digivolve_candidate() {
        let reg = registry();
        let g = game(&["T-NGD4"], 1); // a traitless hand card — never a [Glowing Dawn] target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&TRASH_DIGIVOLVE_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&TRASH_DIGIVOLVE_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the cost really was paid — the stored card left"
        );
        assert_eq!(c.players[0].battle[0].stack().len(), 2, "no digivolve");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // [Once Per Turn]: the §15-14-1 key lives in `Game::used_once` and survives the clone
    // (ST21-03 idiom) — unsuspending and attacking again the same turn offers nothing, even
    // though a hand card (T-GD5) now accepts the new Lv.4 [Glowing Dawn] top.
    #[test]
    fn once_per_turn_blocks_a_second_attack() {
        let reg = registry();
        let mut g = game(&["T-GD4", "T-GD5"], 2);
        // Real security so the won checks don't end the game between the two attacks.
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some("T-GD4"),
            "the first attack digivolved"
        );
        let mut g2 = e.committed().clone();
        if let Some(host) = g2.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            host.suspended = false;
        }
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "[Once Per Turn] already used — no gate"
        );
        let c = e2.committed();
        assert!(c.players[1].security.is_empty(), "attack #2 did run");
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-GD4"),
            "no second digivolve"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GD5".to_string())
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert_eq!(
            tamer.stored_facedown().len(),
            1,
            "only the first cost was paid"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = registry();
            let mut g = game(&["T-GD4"], 1);
            g.players[1].security = vec![SecCard::down("T-TAM".into())];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, DIGIVOLVE_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert_eq!(
                c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("carrier")
                    .stack_top()
                    .map(String::as_str),
                Some("T-G3")
            );
            assert!(c.players[seat].trash.iter().any(|v| v == "T-FILL"));
            assert!(c.players[seat].hand.iter().any(|v| v == "T-GD4"));
            assert_eq!(c.memory, if seat == 0 { 10 } else { -10 });
        }
    }
}
