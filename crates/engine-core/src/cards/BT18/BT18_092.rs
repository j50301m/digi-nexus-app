//! BT18-092 Zenith.
//! tamer; black; play cost 4; level none; DP none.
//! Traits: LIBERATOR.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Main Phase] By trashing 1 [Vemmon] in your hand, ＜Draw 1＞ and gain 1 memory.[Your Turn] When any of your Digimon attack, by suspending this Tamer and returning 2 [Vemmon] from those Digimon's digivolution cards to the bottom of the deck, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::card_query::catalog::bt18_092 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_092::ATTACK_GATE;
use crate::decision::prompt::catalog::bt18_092::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt18_092::TRASH_GATE;
use crate::decision::prompt::catalog::bt18_092::TRASH_PICK;

/// A [Vemmon] is any card named "Vemmon".
fn is_vemmon(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// effect[0] `[Start of Your Main Phase]`: trash 1 [Vemmon] from hand → ＜Draw 1＞ + gain 1 memory.
static START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| is_vemmon(d),
        count: CostCardCount::Exact(1),
        auto_single: true,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        {
            Ok(Outcome::Sequence(vec![
                Op::Draw { player: p, n: 1 },
                Op::GainMemory {
                    player: p,
                    delta: 1,
                },
            ]))
        }
    }),
});

/// effect[1] `[Your Turn]` (`When::WhenYouAttack`): when one of your Digimon attacks, by suspending
/// this Tamer + returning 2 [Vemmon] from the attacker's digivolution cards to the deck bottom,
/// ＜De-Digivolve 1＞ 1 opponent Digimon.
static ON_YOUR_DIGIMON_ATTACKS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATTACK_GATE),
        payment: CostPlan::Prepared(IndependentCosts::new(
            CostStep::suspend_self(),
            CostStep::material(SuspendMaterial::ReturnDigivolutionToDeck {
                host: CostPlacementHost::Field {
                    candidates: |ctx| match ctx.event.clone() {
                        Event::Attacking { iid, .. } => vec![iid],
                        _ => vec![],
                    },
                    prompt: &UNDER_RETURN_PICK,
                    auto_single: true,
                },
                accept: is_vemmon,
                count: CostCardCount::Exact(2),
                distinct_names: false,
                auto_all: true,
                prompt: &UNDER_RETURN_PICK,
            }),
        )),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::DeDigivolve {
                iid: target,
                max: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT18-092",
    name: "ゼニス",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 [Vemmon] in your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、「ベムモン」1枚を破棄することで、≪1ドロー≫し、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張「異眼獸」，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中丢弃1张“贝姆兽”，并《抽1张卡》，且内存值+1。",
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
                "[Your Turn] When any of your Digimon attack, by suspending this Tamer and returning 2 [Vemmon] from those Digimon's digivolution cards to the bottom of the deck, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【自分のターン】自分のデジモンがアタックしたとき、このテイマーをレストさせ、そのデジモンの進化元の「ベムモン」2枚をデッキの下に戻すことで、相手のデジモン1体を≪退化1≫。",
                "【我方回合】我方數碼寶貝攻擊時，使此馴獸師休息、將該數碼寶貝的進化元中的2張「異眼獸」放回卡組下面，並將對方1隻數碼寶貝《退化1》。",
                "【我方的回合】当我方的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，然后将该数码宝贝进化源中的2张“贝姆兽”放回到卡组最下方，并将对方的1只数码宝贝《退化1》。",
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
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_YOUR_DIGIMON_ATTACKS_STAGES,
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

    static VEMMON: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 Digimon with an under-card so ＜De-Digivolve 1＞ peels its top.
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "OppUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn whole_source_payment_skips_redundant_attacker_question() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &ATTACKER, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle = vec![
            inst(1, &["BT18-092"], false),
            inst(2, &["T-VEM", "T-VEM", "T-VEM", "T-ATK"], false),
        ];
        g.players[0].deck = vec!["T-VEM".into()];
        g.players[1].security = vec!["T-OU".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap().clone();
        assert!(
            matches!(
                decision.kind.selection_kind(),
                DecisionKind::ChooseCards { min: 2, max: 2, .. }
            ),
            "{decision:?}"
        );
        assert_eq!(
            e.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision(), Some(&decision));
        assert_eq!(decision.prompt.selection_order, vec![0, 1, 2]);
        assert_eq!(
            e.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 2
            ]))))),
            StepResult::Idle
        );

        assert!(e.committed().players[0].battle[0].suspended);
        assert_eq!(e.committed().players[0].battle[1].stack().len() - 1, 1);
        assert_eq!(e.committed().players[0].deck.len(), 3);
    }

    // [Your Turn] when your Digimon attacks: suspend Zenith + return 2 [Vemmon] from the attacker's
    // digivolution cards to the deck bottom → ＜De-Digivolve 1＞ an opponent Digimon.
    #[test]
    fn on_attack_returns_two_vemmon_and_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &ATTACKER, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        // Zenith (the Tamer) + an attacker carrying 2 [Vemmon] as under-cards.
        g.players[0].battle.push(inst(1, &["BT18-092"], false));
        let mut attacker = inst(2, &["T-VEM", "T-VEM", "T-ATK"], false);
        attacker.entered_turn = 0;
        g.players[0].battle.push(attacker);
        g.players[0].deck = vec!["T-VEM".into()];
        // Opponent Digimon with 2 cards in its stack (so ＜De-Digivolve 1＞ can peel its top).
        g.players[1].battle.push(inst(20, &["T-OU", "T-OT"], true));
        // Attack the PLAYER (absorbed by a security card) so the [When Attacking] ＜De-Digivolve＞ fires
        // without combat deleting the opponent's iid 20 (which the assertions inspect afterwards).
        g.players[1].security = vec!["T-OT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                } // pay the cost
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![20]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        let c = e.committed();
        // Zenith suspended (part of the cost).
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Zenith suspended as the cost"
        );
        // The attacker's 2 [Vemmon] under-cards returned → only the top (Attackmon) remains.
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("attacker");
        assert_eq!(
            atk.stack(),
            vec!["T-ATK".to_string()],
            "2 [Vemmon] returned to deck bottom"
        );
        // The opponent Digimon ＜De-Digivolve 1＞d → its top peeled (Lv.3 under-card now top).
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OU"),
            "opponent ＜De-Digivolve 1＞d"
        );
    }

    // §15-7-5: with no opponent Digimon to ＜De-Digivolve＞, the benefit is empty — the cost's gate is
    // still offered, both cost ops really happen, and no "processing condition unmet" is reported.
    #[test]
    fn the_attack_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &ATTACKER, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT18-092"], false));
        let mut attacker = inst(2, &["T-VEM", "T-VEM", "T-ATK"], false);
        attacker.entered_turn = 0;
        g.players[0].battle.push(attacker);
        g.players[0].deck = vec!["T-VEM".into()];
        // p1 has no Digimon at all; the attack is absorbed by a security card.
        g.players[1].security = vec!["T-OT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            saw_gate |= d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(ATTACK_GATE.text())
                && d.prompt.intent == PickIntent::MayActivate;
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&ATTACK_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    {
                        let answer = crate::card_test_choices::first_complete_selection(
                            &e.decision().unwrap().kind,
                        );
                        crate::cards::common::resume_with_placement_order(&mut e, answer)
                    }
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        assert!(saw_gate, "the attack gate was still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid (Zenith suspended)"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-ATK".to_string()]),
            "the cost was really paid (2 [Vemmon] returned)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // The attack effect can't be paid without 2 [Vemmon] under the attacker (no-op).
    #[test]
    fn attack_effect_needs_two_vemmon() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &ATTACKER, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT18-092"], false));
        // Only 1 [Vemmon] under the attacker → below the 2-card cost.
        let mut attacker = inst(2, &["T-VEM", "T-ATK"], false);
        attacker.entered_turn = 0;
        g.players[0].battle.push(attacker);
        g.players[1].battle.push(inst(20, &["T-OU", "T-OT"], true));
        // Attack the PLAYER (absorbed by a security card) so combat doesn't delete the opponent's iid
        // 20 — the test verifies the unpayable cost leaves the opponent UN-de-digivolved.
        g.players[1].security = vec!["T-OT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = e.answer_choice(match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                _ => Answer::Bool(true),
            });
        }
        let c = e.committed();
        // Zenith NOT suspended (couldn't pay), opponent NOT de-digivolved.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Zenith not suspended (cost unpayable)"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OT"),
            "opponent untouched"
        );
    }

    // effect[2] [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"], false));
        g.players[0].security = vec!["BT18-092".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-092")),
            "the Tamer played from security for free"
        );
    }

    // [Start of Your Main Phase]: trash 1 [Vemmon] → draw 1 + gain 1 memory.
    #[test]
    fn start_of_main_trashes_vemmon_draws_and_gains() {
        let reg = Registry::new(vec![&CARD, &VEMMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT18-092"], false));
        g.players[0].hand = vec!["T-VEM".into()];
        g.players[0].deck = vec!["T-VEM".into(), "T-VEM".into()];
        let hand_before = g.players[0].hand.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // pay the trash cost
        }
        let c = e.committed();
        // Trashed 1 [Vemmon], drew 1 → net hand size unchanged but the trashed card is in trash.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "trashed 1, drew 1 → same hand count"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-VEM"),
            "[Vemmon] trashed (the cost)"
        );
        assert_eq!(c.memory, mem_before + 1, "gained 1 memory");
    }
    #[test]
    fn hand_cost_lets_the_player_choose_between_vemmon_printings() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt11_061::CARD,
            &crate::cards::card_bt21_056::CARD,
        ]);
        let mut g = Game::new();
        g.phase = Phase::Breeding;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["BT18-092"], false));
        g.players[0].hand = vec!["BT18-092".into(), "BT11-061".into(), "BT21-056".into()];
        g.players[0].deck = vec!["BT18-092".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);

        let DecisionKind::ChooseCards {
            options, min, max, ..
        } = e.decision().expect("hand cost").kind.selection_kind()
        else {
            panic!("expected card choice")
        };
        assert_eq!(options, &["BT11-061", "BT21-056"]);
        assert_eq!((*min, *max), (1, 1));
        e.answer_choice(Answer::Indices(vec![1]));
        assert!(e.decision().is_none());
        assert_eq!(e.committed().players[0].trash, ["BT21-056"]);
        assert_eq!(
            e.committed().players[0].hand,
            ["BT18-092", "BT11-061", "BT18-092"]
        );
        assert_eq!(e.committed().memory, 4);
    }
}
