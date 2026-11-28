//! BT23-089 Takumi Aiba.
//! tamer; white; play cost 4; level none; DP none.
//! Traits: CS.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.[All Turns] When any of your Digimon with the [CS] trait would leave the battle area, by suspending this Tamer and trashing 2 same-level cards from 1 of your [CS] trait Digimon's digivolution cards, they don't leave.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::card_query::catalog::bt23_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_089::HOST_PICK;
use crate::decision::prompt::catalog::bt23_089::LEVEL_PICK;
use crate::decision::prompt::catalog::bt23_089::PAIR_PICK;
use crate::decision::prompt::catalog::bt23_089::PREVENT_GATE;

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[All Turns]` (`When::WouldLeaveBoard`): when your [CS] Digimon would leave, by suspending this
/// Tamer + trashing 2 same-level digivolution cards from 1 of your [CS] Digimon, it doesn't leave.
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (true)
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && (d.is_digimon && d.matches_trait(&query::TRAIT_EXACT_CS))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::Prepared(IndependentCosts::new(
            CostStep::suspend_self(),
            CostStep::material(SuspendMaterial::TrashSameLevelPair {
                host: CostPlacementHost::Field {
                    candidates: |ctx| {
                        ctx.all_digimons(
                            Filter::your_digimon()
                                .with_trait(&crate::card_query::catalog::bt23_089::TRAIT_EXACT_CS),
                        )
                    },
                    prompt: &HOST_PICK,
                    auto_single: false,
                },
                level_prompt: &LEVEL_PICK,
                pair_prompt: &PAIR_PICK,
            }),
        )),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT23-089",
    name: "相羽タクミ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::CS],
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
                "[All Turns] When any of your Digimon with the [CS] trait would leave the battle area, by suspending this Tamer and trashing 2 same-level cards from 1 of your [CS] trait Digimon's digivolution cards, they don't leave.",
                "【お互いのターン】特徴に「CS」を持つ自分のデジモンがバトルエリアを離れるとき、このテイマーをレストさせ、特徴に「CS」を持つ自分のデジモン1体の進化元から、Lv.の同じカード2枚を破棄することで、離れない。",
                "【雙方回合】我方擁有「CS」特徵的數碼寶貝即將離開戰鬥區時，使此馴獸師休息、從我方1隻擁有「CS」特徵的數碼寶貝進化元中，廢除2張相同Lv.的卡片，即不會離開。",
                "【双方的回合】当我方拥有“CS”特征的数码宝贝将要离开战斗区时，可将此驯兽师转换为休息状态，然后从我方1只拥有“CS”特征的数码宝贝进化源中，丢弃2张Lv.数值相同的卡牌，并使该数码宝贝不会离开。",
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
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT_STAGES,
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

    // The [CS] top over its digivolution cards.
    static CS_TOP: CardDef = CardDef {
        number: "T-CS5",
        name: "CS5mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static LV4A: CardDef = CardDef {
        number: "T-4A",
        name: "FourAmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV4B: CardDef = CardDef {
        number: "T-4B",
        name: "FourBmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p1 Main driver deleting the fixed iid 2 (an opponent-effect leave — but ANY leave is
    // preventable here, the box has no "other than by your effects" clause).
    static DEL2: CardDef = CardDef {
        number: "T-DEL2",
        name: "Del2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn opp_turn_game() -> Game {
        let mut g = Game::new();
        g.turn = 1; // the opponent acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p0-view axis: p1 acts
        g.next_iid = 40;
        g
    }

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory (engine-driven).
    #[test]
    fn start_of_main_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-089"]));
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "gained 1 memory");
    }

    #[test]
    fn whole_source_payment_selects_one_host_and_pair_in_one_answer() {
        let reg = Registry::new(vec![&CARD, &CS_TOP, &LV4A, &LV4B, &LV3, &DEL2]);
        let mut g = opp_turn_game();
        g.players[0].battle = vec![
            inst(1, &["BT23-089"]),
            inst(2, &["T-3", "T-4A", "T-4B", "T-CS5"]),
            inst(3, &["T-3", "T-4A", "T-4B", "T-CS5"]),
        ];
        g.players[1].battle.push(inst(9, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 9 }),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap().clone();
        let DecisionKind::ChooseGrouped {
            options, locations, ..
        } = decision.kind.selection_kind()
        else {
            panic!("expected the complete source payment: {decision:?}");
        };
        assert_eq!(options.len(), 6);
        assert_eq!(locations[1].as_ref().unwrap().iid, 2);
        assert_eq!(locations[4].as_ref().unwrap().iid, 3);
        for invalid in [vec![1], vec![1, 4], vec![0, 1]] {
            assert_eq!(
                e.resume(Answer::Optional(Some(Box::new(Answer::Indices(invalid))))),
                StepResult::AwaitDecision
            );
            assert_eq!(e.decision(), Some(&decision));
        }
        let mut declined = Engine::restore(e.snapshot(), &reg);
        assert_eq!(declined.resume(Answer::Optional(None)), StepResult::Idle);
        assert!(
            !declined.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2)
        );
        assert!(!declined.committed().players[0].battle[0].suspended);
        assert_eq!(
            e.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![
                4, 5
            ]))))),
            StepResult::Idle
        );
        let battle = &e.committed().players[0].battle;
        assert!(battle[0].suspended);
        assert_eq!(battle[1].stack().len() - 1, 3);
        assert_eq!(battle[2].stack(), vec!["T-3", "T-CS5"]);
    }

    // [All Turns]: an opponent effect deletes your [CS] Digimon → suspend the Tamer + trash the two
    // Lv.4 digivolution cards (the same-level pair, chosen via the two-step pick) → it stays.
    #[test]
    fn prevents_leave_by_trashing_same_level_pair() {
        let reg = Registry::new(vec![&CARD, &CS_TOP, &LV4A, &LV4B, &LV3, &DEL2]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-089"]));
        // dv cards bottom→top: Lv.3, Lv.4A, Lv.4B — only the Lv.4 pair is same-level.
        g.players[0]
            .battle
            .push(inst(2, &["T-3", "T-4A", "T-4B", "T-CS5"]));
        g.players[1].battle.push(inst(9, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let cs = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [CS] Digimon stayed");
        assert_eq!(
            cs.stack(),
            vec!["T-3".to_string(), "T-CS5".to_string()],
            "the two Lv.4 digivolution cards were trashed; the Lv.3 stayed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-4A"),
            "1st Lv.4 in the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-4B"),
            "2nd Lv.4 in the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as part of the cost"
        );
    }

    // No same-level pair anywhere (Lv.3 + Lv.4 only) → the cost is unpayable, never offered.
    #[test]
    fn no_same_level_pair_not_offered() {
        let reg = Registry::new(vec![&CARD, &CS_TOP, &LV4A, &LV3, &DEL2]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-089"]));
        g.players[0].battle.push(inst(2, &["T-3", "T-4A", "T-CS5"]));
        g.players[1].battle.push(inst(9, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 9 }),
            StepResult::Idle,
            "unpayable → no offer"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [CS] Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "no cost paid"
        );
    }

    // The Tamer already suspended → the shared cost is unpayable (§15-7-2 fail-closed).
    #[test]
    fn suspended_tamer_cannot_offer() {
        let reg = Registry::new(vec![&CARD, &CS_TOP, &LV4A, &LV4B, &LV3, &DEL2]);
        let mut g = opp_turn_game();
        let mut tamer = inst(1, &["BT23-089"]);
        tamer.suspended = true;
        g.players[0].battle.push(tamer);
        g.players[0]
            .battle
            .push(inst(2, &["T-3", "T-4A", "T-4B", "T-CS5"]));
        g.players[1].battle.push(inst(9, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 9 }), StepResult::Idle);
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 2),
            "deleted — the suspended Tamer can't pay"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-OPP"]));
        g.players[0].security = vec!["BT23-089".into()];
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-089")),
            "Takumi Aiba played from security for free"
        );
    }

    // §15-7-2 / Q2006 + Q2002: the controller also has a BT10-084 Tactimon with NO
    // digivolution cards. On the opponent's turn it may take the trash instead, and a redirect onto a
    // bare stack "still resolves, trashing nothing" (Q2002) — so none of the cards the cost asked for
    // are removed, the "by trashing" condition is unmet, and the leave happens after all.
    #[test]
    fn a_tactimon_redirect_onto_a_bare_stack_leaves_the_cost_unmet() {
        let reg = Registry::new(vec![
            &CARD,
            &CS_TOP,
            &LV4A,
            &LV4B,
            &LV3,
            &DEL2,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-089"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-3", "T-4A", "T-4B", "T-CS5"]));
        g.players[0].battle.push(inst(3, &["BT10-084"])); // bare Tactimon
        g.players[1].battle.push(inst(9, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 25, "the decision loop terminated");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "§15-7-2: the redirect trashed 0 of 2 ⇒ the cost is unmet ⇒ the [CS] Digimon left"
        );
    }
}
