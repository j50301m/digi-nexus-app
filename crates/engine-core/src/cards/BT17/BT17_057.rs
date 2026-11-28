//! BT17-057 Chaosdramon（カオスドラモン） — Digimon / Black / Lv.6 / DP 12000 / play 12 / Mega / Virus / [Machine]·[SoC].
//! Digivolve: Black Lv.5: Cost 4.
//! [Effect] [Special Digivolution Condition] [Digivolve] Lv.5 w/[SoC] trait: Cost 3
//!   While you have a black Tamer, cards from your trash may also be placed for this card's DigiXros.
//!   [On Play] [When Digivolving] By placing 1 [Cyborg] or [SoC] trait card from your trash as this
//!     Digimon's bottom digivolution card, delete up to 7 play cost's total worth of your opponent's
//!     Digimon.
//!   [All Turns] When this Digimon would leave the battle area by an opponent's effect, by trashing 2
//!     [Cyborg], [Machine] or [SoC] trait cards in its digivolution cards, prevent it from leaving.
//! [Special Play Condition] DigiXros -2: [Machinedramon]×1 Lv.5 Digimon card w/[Cyborg] trait
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2810 — DigiXros places only 1 [Machinedramon] (unless specified, one of each named slot).
//!   Q2811 — "cards from your trash may also be placed for this card's DigiXros" lets you place hand,
//!   battle-area, AND trash cards as materials. Q2812 — "would leave the battle area" = trashed,
//!   returned to hand/deck, placed in security, moved to breeding, or placed under another card.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_057::DELETE_SUM;
use crate::decision::prompt::catalog::bt17_057::PLACE_GATE;
use crate::decision::prompt::catalog::bt17_057::PLACE_PICK;
use crate::decision::prompt::catalog::bt17_057::PREVENT_GATE;
use crate::decision::prompt::catalog::bt17_057::PREVENT_PICK;

/// A [Cyborg] or [SoC] trait card (the trash-placement cost candidate).
fn cyborg_or_soc(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt17_057::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt17_057::TRAIT_EXACT_2.matches(&d)
}
/// A [Cyborg], [Machine] or [SoC] trait card (the prevent-cost under-card candidate).
fn cyborg_machine_or_soc(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt17_057::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt17_057::TRAIT_EXACT_3.matches(&d)
        || crate::card_query::catalog::bt17_057::TRAIT_EXACT_2.matches(&d)
}

const ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7 cost: a [Cyborg]/[SoC] trait card in trash. Payable only if one exists.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::This,
            accept: cyborg_or_soc,
            count: CostCardCount::Exact(1),
            auto_all: true,
            prompt: &PLACE_PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let mut ops: Vec<Op> = Vec::new();
            // "delete up to 7 play cost's total worth of your opponent's Digimon." ADR-0012 operation 2:
            // a total-cost BUDGET, so each member counts its PRINTED play cost (BT8-105 Q1785, ㊹).
            let picked =
                ctx.pick_sum_capped_play_cost_prompt(Filter::opponent_digimon(), 7, &DELETE_SUM)?;
            ops.extend(Simultaneous::Delete { targets: picked }.into_ops());
            Ok(ops_or_nothing(ops))
        }),
    }),
};

static LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // "this Digimon"
        }
        // "by an opponent's effect" — only when the leave is caused by the controller's opponent.
        if by_player != Some(1 - ctx.controller) {
            return false;
        }
        // §15-7 cost: 2 [Cyborg]/[Machine]/[SoC] cards among THIS Digimon's digivolution cards (below top).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
            hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
            accept: Some(cyborg_machine_or_soc),
            count: CostCardCount::Exact(2),
            prompt: &PREVENT_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

fn trash_materials_allowed(ctx: &PersistentCtx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Black))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT17-057",
    name: "カオスドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[SoC] trait: Cost 3.
        DigivolveReq {
            traits: &["SoC"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::SOC],
    xros_trash_condition: Some(trash_materials_allowed),
    digixros: &[XrosReq {
        materials: &[
            // [Machinedramon] ×1.
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ムゲンドラモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            // a Lv.5 Digimon card with the [Cyborg] trait ×1.
            XrosMaterialSpec {
                card_type: Some(CardType::Digimon),
                traits: &["サイボーグ型"],
                level: Some(5),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 [Cyborg] or [SoC] trait card from your trash as this Digimon's bottom digivolution card, delete up to 7 play cost's total worth of your opponent's Digimon.",
                "【登場時】【進化時】自分のトラッシュから、特徴に「サイボーグ型」/「SoC」を持つカード1枚をこのデジモンの進化元の下に置くことで、登場コスト合計7まで、相手のデジモンを消滅させる。",
                "【登場時】【進化時】從我方廢卡區中，將1張擁有「生化型」/「SoC」特徵的卡片放置在此數碼寶貝的進化元下面，並消滅對方合計在登場消耗值7以內的數碼寶貝。",
                "【登场时】【进化时】可从我方的废弃区中，将1张拥有“改造型”/“SoC”特征的卡牌置于此数码宝贝进化源最下方，并消灭对方登场费用合计最多为7的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area by an opponent's effect, by trashing 2 [Cyborg], [Machine] or [SoC] trait cards in its digivolution cards, prevent it from leaving.",
                "【お互いのターン】このデジモンが相手の効果でバトルエリアを離れるとき、このデジモンの進化元から、特徴に「サイボーグ型」/「マシーン型」/「SoC」を持つカード2枚を破棄することで、離れない。",
                "【雙方回合】此數碼寶貝因對方的效果即將離開戰鬥區時，從此數碼寶貝的進化元中，廢除2張擁有「生化型」/「機械型」/「SoC」特徵的卡片，即不會離開。",
                "【双方的回合】当此数码宝贝因对方的效果将要离开战斗区时，可丢弃此数码宝贝进化源中2张拥有“改造型”/“机械型”/“SoC”特征的卡牌，并使此数码宝贝不会离开。",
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
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CYBORG: CardDef = CardDef {
        number: "T-CYB",
        name: "Cyborgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP_CHEAP: CardDef = CardDef {
        number: "T-OPPC",
        name: "OppCheap",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place a [Cyborg] trash card as the bottom, then delete up to 7 play-cost of opponent.
    #[test]
    fn on_play_places_trash_and_deletes() {
        let reg = Registry::new(vec![&CARD, &CYBORG, &SRC5, &OPP_CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT17-057".into()];
        g.players[0].trash = vec!["T-CYB".into()]; // the [Cyborg] cost material
        // A cost-4 opponent Digimon (≤7 → deletable).
        g.players[1].battle.push(inst(10, &["T-OPPC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The sum-capped delete is answered with iids (the cost-4 opponent Digimon).
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT17-057"))
            .expect("Chaosdramon on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-CYB"),
            "the [Cyborg] trash card was placed as the bottom digivolution card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-4 opponent Digimon was deleted (≤7 play-cost cap)"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play], but via a real digivolve): place a
    // [Cyborg] trash card as the bottom, then delete up to 7 play-cost of opponent.
    #[test]
    fn when_digivolving_places_trash_and_deletes() {
        let reg = Registry::new(vec![&CARD, &CYBORG, &SRC5, &OPP_CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"])); // Black Lv.5 source
        g.players[0].hand = vec!["BT17-057".into()];
        g.players[0].trash = vec!["T-CYB".into()];
        g.players[0].deck = vec!["T-S5".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPPC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-CYB"),
            "the [Cyborg] trash card was placed as the bottom digivolution card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-4 opponent Digimon was deleted (≤7 play-cost cap)"
        );
    }

    // A p1 actor whose [Main] deletes iid 9 (an opponent's effect deletion of Chaosdramon).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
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
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: _ctx.game.test_reference(9),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [All Turns] would-leave-by-opp-effect: trash 2 [Cyborg]/[Machine]/[SoC] under-cards to prevent.
    #[test]
    fn would_leave_by_opp_effect_prevented_by_trashing_two() {
        let reg = Registry::new(vec![&CARD, &CYBORG, &SRC5, &DELETER]);
        let mut g2 = Game::new();
        g2.turn = 1; // opponent's turn
        g2.phase = Phase::Main;
        g2.turn_count = 5;
        g2.memory = 8;
        g2.next_iid = 50;
        // Chaosdramon with 2 [Cyborg] digivolution cards under it.
        g2.players[0]
            .battle
            .push(inst(9, &["T-CYB", "T-CYB", "BT17-057"]));
        g2.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g2, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 9),
            "Chaosdramon survived (the opponent-effect leave was prevented by trashing 2 under-cards)"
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
            &CYBORG,
            &SRC5,
            &DELETER,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.turn_count = 5;
        g2.memory = 8;
        g2.next_iid = 50;
        g2.players[0]
            .battle
            .push(inst(9, &["T-CYB", "T-CYB", "BT17-057"]));
        g2.players[0].battle.push(inst(8, &["BT10-084"])); // bare Tactimon
        g2.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g2, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 30, "the decision loop terminated");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 9),
            "§15-7-2: the redirect trashed 0 of 2 ⇒ the cost is unmet ⇒ Chaosdramon left"
        );
    }
    #[test]
    fn printed_trash_permission_needs_a_black_tamer_without_suspending_it() {
        static BLACK_TAMER: CardDef = CardDef {
            number: "T-BLACK-TAMER",
            name: "Black Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            ..CardDef::EMPTY
        };
        static RED_TAMER: CardDef = CardDef {
            number: "T-RED-TAMER",
            name: "Red Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CYBORG, &BLACK_TAMER, &RED_TAMER]);
        for tamer in [None, Some("T-RED-TAMER"), Some("T-BLACK-TAMER")] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 10;
            game.next_iid = 10;
            game.players[0].hand = vec!["BT17-057".into()];
            game.players[0].trash = vec!["T-CYB".into()];
            if let Some(card) = tamer {
                game.players[0].battle.push(inst(1, &[card]));
            }
            let mut engine = Engine::new(game, &reg);
            let step = engine.act(Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: Vec::new(),
            });
            if tamer == Some("T-BLACK-TAMER") {
                assert_eq!(step, StepResult::AwaitDecision);
                assert!(matches!(&engine.decision().unwrap().kind,
                    DecisionKind::ChooseMaterials { options, zones, .. }
                        if options == &["T-CYB"] && zones == &[CardZone::Trash]));
                assert_eq!(
                    engine.answer_choice(Answer::Indices(vec![0])),
                    StepResult::Idle
                );
                let game = engine.committed();
                assert_eq!(game.memory, 0, "12 minus the one actual material's 2");
                assert_eq!(
                    game.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 10)
                        .unwrap()
                        .stack(),
                    &["T-CYB", "BT17-057"]
                );
                assert!(
                    !game.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .suspended,
                    "the printed condition does not impose a Suspend cost"
                );
            } else {
                assert_eq!(step, StepResult::Idle);
                assert_eq!(engine.committed().memory, 10);
                assert_eq!(engine.committed().players[0].hand, ["BT17-057"]);
                assert_eq!(engine.committed().players[0].trash, ["T-CYB"]);
            }
        }
    }
}
