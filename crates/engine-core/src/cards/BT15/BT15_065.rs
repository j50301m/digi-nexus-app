//! BT15-065 WaruMonzaemon（ワルもんざえモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / digivolve Black 4 from Lv.4 /
//!   Ultimate / Virus / [Puppet].
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[Numemon] in name: Cost 3
//! [Effect]
//!   [On Play] [When Digivolving] By trashing 1 card with [Numemon] in its name in your hand or this
//!     Digimon's digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//!   [On Play] By placing 1 card with [Numemon] in its name from your trash as this Digimon's bottom
//!     digivolution card, until the end of your opponent's turn, none of their Digimon with play costs
//!     of 5 or less can attack players.
//! [Inherited]
//!   [Your Turn] While this Digimon has [Monzaemon] or [Numemon] in its name, it gains
//!     ＜Security A. +1＞.
//! [Security] (none)

use crate::card_query::catalog::bt15_065 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_065::DEDIGIV_GATE;
use crate::decision::prompt::catalog::bt15_065::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt15_065::PLACE_GATE;
use crate::decision::prompt::catalog::bt15_065::PLACE_PICK;
use crate::decision::prompt::catalog::bt15_065::TRASH_SOURCE_PICK;

/// "[Numemon] in its name" — name-contains, alias-aware.
fn numemon_name(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// effect 0/1: trash a [Numemon] card (hand OR own digivolution cards) → ＜De-Digivolve 1＞ an opp.
static DEDIGIVOLVE_BOX_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DEDIGIV_GATE),
        payment: CostPlan::One(CostPart::TrashOwnCard {
            sources: CostTrashSources::HandOrThisDigivolution,
            accept: numemon_name,
            prompt: &TRASH_SOURCE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // The benefit: ＜De-Digivolve 1＞ 1 opponent Digimon (mandatory once paid).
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

/// effect 2: place a [Numemon] from trash under self → opp ≤5-cost Digimon can't attack players.
const PLACE_RESTRICT_BOX_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::This,
            accept: numemon_name,
            count: CostCardCount::Exact(1),
            auto_all: true,
            prompt: &PLACE_PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            Ok(Outcome::Sequence(vec![Op::AddTimedPlayCostRestriction {
                controller: ctx.controller,
                max_play_cost: 5,
                restriction: Restriction::AttackPlayers,
                side: AuraSide::Opponent,
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

/// Inherited `[Your Turn]` persistent: while the carrier's top has [Monzaemon]/[Numemon] in its name,
/// grant ＜Security A. +1＞.
fn inherited_sec_atk_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_2) || d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-065",
    name: "ワルもんざえモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Numemon] in name: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("ヌメモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing 1 card with [Numemon] in its name in your hand or this Digimon's digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】【進化時】自分の手札かこのデジモンの進化元から、名称に「ヌメモン」を含むカード1枚を破棄することで、相手のデジモン1体を≪退化1≫。",
                "【登場時】【進化時】從我方手牌或此數碼寶貝的進化元中，廢除1張名稱包含「鼻涕獸」的卡片，並將對方1隻數碼寶貝《退化1》。",
                "【登场时】【进化时】可从我方手牌中或此数码宝贝的进化源中，丢弃1张名称中包含“鼻涕兽”的卡牌，并将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By placing 1 card with [Numemon] in its name from your trash as this Digimon's bottom digivolution card, until the end of your opponent's turn, none of their Digimon with play costs of 5 or less can attack players.",
                "【登場時】自分のトラッシュから、名称に「ヌメモン」を含むカード1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、登場コスト5以下の相手のデジモン全てはプレイヤーにアタックできない。",
                "【登場時】從我方廢卡區中，將1張名稱包含「鼻涕獸」的卡片放置在此數碼寶貝的進化元下面，並在對方回合結束前，對方登場消耗值5以下的數碼寶貝全體無法攻擊玩家。",
                "【登场时】可从我方的废弃区中，将1张名称中包含“鼻涕兽”的卡牌置于此数码宝贝的进化源最下方，直到对方的回合结束为止，对方所有登场费用不高于5的数码宝贝无法攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DEDIGIVOLVE_BOX_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DEDIGIVOLVE_BOX_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_RESTRICT_BOX_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_sec_atk_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NUMEMON: CardDef = CardDef {
        number: "T-NUM",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    static COST_EDITOR: CardDef = CardDef {
        number: "T-COST-EDITOR",
        name: "Cost editor",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let delta = if ctx
                        .game
                        .effective_play_cost(ctx.registry, &ctx.game.test_reference(10))
                        .matches(|cost| cost > 5)
                    {
                        -1
                    } else {
                        1
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyPlayCost {
                            iid: ctx.game.test_reference(10),
                            delta,
                            duration: crate::DurationData::ThisTurn,
                        },
                        crate::OpData::ModifyPlayCost {
                            iid: ctx.game.test_reference(11),
                            delta: -7,
                            duration: crate::DurationData::ThisTurn,
                        },
                        crate::OpData::Delete {
                            iid: ctx.game.test_reference(30),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static NO_COST: CardDef = CardDef {
        number: "T-COSTLESS",
        name: "Costless",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static IMMUNE: CardDef = CardDef {
        number: "T-COST-IMMUNE",
        name: "Immune",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] box1: trash a [Numemon] from hand → ＜De-Digivolve 1＞ the opponent's Lv.5.
    // box2: no [Numemon] in trash → its gate is skipped.
    #[test]
    fn on_play_trashes_numemon_and_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-065".into(), "T-NUM".into()];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"])); // Lv.5 over Lv.3 base
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            let kind = d.kind.selection_kind().clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (e
                    .decision()
                    .unwrap()
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(label.as_ref())
                    == Some(&PLACE_GATE))
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                // box1's cost put T-NUM into the trash, so box2's place-from-trash gate now CAN fire —
                // decline it so the trashed [Numemon] stays in the trash (this test exercises box1 only).
                DecisionKind::YesNo if label.as_ref() == Some(&PLACE_GATE) => {
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash the Numemon
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-NUM".to_string()),
            "the [Numemon] was trashed (cost)"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp on field");
        assert_eq!(opp.stack().len(), 1, "opponent De-Digivolved (top peeled)");
    }

    // [On Play] box2: place a [Numemon] from trash under self → ≤5-cost opponents can't attack players.
    #[test]
    fn on_play_places_numemon_and_restricts() {
        let reg = Registry::new(vec![
            &CARD,
            &NUMEMON,
            &OPP_TOP,
            &OPP_BIG,
            &OPP_BASE,
            &COST_EDITOR,
            &NO_COST,
            &IMMUNE,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-065".into()];
        g.players[0].trash = vec!["T-NUM".into()];
        g.players[1].battle.push(inst(10, &["T-OT"])); // cost 5 → restricted
        g.players[1].battle.push(inst(11, &["T-BIG"])); // cost 12 → not restricted
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // box1 has no [Numemon] source → its gate isn't offered; only box2's gate + pick appear.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // place the Numemon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT15-065"))
            .expect("ワルもんざえモン");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-NUM"),
            "[Numemon] placed at the bottom"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "the cost-5 opponent can't attack players"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "the cost-12 opponent is unaffected"
        );
        assert_eq!(r, StepResult::Idle);
        let mut g = c.clone();
        g.turn = 1;
        g.memory = -10;
        g.phase = Phase::Main;
        g.players[1].battle.push(inst(20, &[COST_EDITOR.number]));
        g.players[1].battle.push(inst(21, &[NO_COST.number]));
        g.players[1].battle.push(inst(22, &[IMMUNE.number]));
        g.players[1].hand = vec![OPP_BASE.number.into()];
        let attack = |iid| Action::Attack {
            attacker: iid,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&attack(10))
        );
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&attack(11))
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 21)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers))
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 22)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers))
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.is_empty(),
            "the granter really left"
        );
        assert!(
            crate::legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&attack(10)),
            "cost 6 is outside"
        );
        assert!(
            !crate::legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&attack(11)),
            "current cost 5 is inside"
        );
        assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
        assert!(
            !crate::legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&attack(10)),
            "back to 5 restores the restriction"
        );
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::Idle
        );
        let later = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some(OPP_BASE.number))
            .unwrap()
            .iid;
        assert!(
            crate::collect_modifiers(e.committed(), &reg, later)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers))
        );
    }

    // inherited [Your Turn] ＜Security A. +1＞ while the carrier's top is [Monzaemon]/[Numemon].
    #[test]
    fn inherited_security_attack_when_named() {
        static MONZ_TOP: CardDef = CardDef {
            number: "T-MZ",
            name: "もんざえモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MONZ_TOP]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 50;
        // WaruMonzaemon buried under a [Monzaemon] top → inherited grant active.
        g.players[0].battle.push(inst(1, &["BT15-065", "T-MZ"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "carrier with [Monzaemon] in its name gains ＜Security A. +1＞"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: trash a [Numemon] from hand → ＜De-Digivolve 1＞ the opponent's Lv.5.
    #[test]
    fn when_digivolving_trashes_numemon_and_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &OPP_BASE, &OPP_TOP, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT15-065".into(), "T-NUM".into()];
        g.players[0].deck = vec!["T-NUM".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"])); // Lv.5 over Lv.3 base
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo if label.as_ref() == Some(&PLACE_GATE) => {
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-NUM".to_string()),
            "the [Numemon] was trashed (cost)"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp on field");
        assert_eq!(opp.stack().len(), 1, "opponent De-Digivolved (top peeled)");
    }

    #[test]
    fn digivolve_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.digivolve[1].name, Some("ヌメモン"));
        assert_eq!(CARD.digivolve[1].cost, 3);
    }
}
