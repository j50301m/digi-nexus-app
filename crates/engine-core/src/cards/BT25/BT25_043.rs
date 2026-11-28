//! BT25-043 Habakirimon（ハバキリモン） — Digimon (DUAL) / Yellow / Lv.6 / DP 12000 / play — (none) / Mega /
//!   Virus / [Shaman]/[Glowing Dawn]/[BEATBREAK] / DUAL Color: Yellow / DUAL Cost: 6.
//! Digivolve: Yellow Lv.5: Cost 4.
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Glowing Dawn] trait: Cost 3.
//! [Effect]
//!   [When Digivolving] [When Attacking] [Once Per Turn] ＜Recovery +1＞. Then, by trashing the
//!     top security card of 1 player with the most security cards, this Digimon unsuspends.
//!   [All Turns] [Once Per Turn] When any of your [Glowing Dawn] trait Digimon would leave the
//!     battle area, by trashing your top security card, they don't leave.
//! [DUAL Effect] ＜Use Req. ([Glowing Dawn] trait)＞ (Specified cards let you ignore color
//!   requirements.) [Main] 1 of your opponent's Digimon gets -8000 DP for the turn. Then, by
//!   trashing your top security card, all of your opponent's Digimon get -5000 DP for the turn.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into
//!   this card without paying the cost.)
//! [Inherited] / [Security] (none)
//! JA: 【進化時】【アタック時】[ターン1回]≪リカバリー+1≫。その後、最もセキュリティ枚数が多い
//!     プレイヤー1人のセキュリティを上から1枚破棄することで、このデジモンをアクティブにする。
//!     【お互いのターン】[ターン1回]特徴「グローイングドーン」を持つ自分のデジモンがバトルエリアを
//!     離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。
//!     [デュアル効果] ≪使用条件《特徴「グローイングドーン」》≫【メイン】ターン終了まで、相手の
//!     デジモン1体をDP-8000。その後、自分のセキュリティを上から1枚破棄することで、ターン終了
//!     まで、相手のデジモン全てをDP-5000。
//! Q&A: Q6312, Q6313, Q6314.

use crate::card_query::catalog::bt25_043 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_043::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt25_043::KEEP_GATE;
use crate::decision::prompt::catalog::bt25_043::MASS_GATE;
use crate::decision::prompt::catalog::bt25_043::MODE_OPPONENT_SECURITY;
use crate::decision::prompt::catalog::bt25_043::MODE_YOUR_SECURITY;
use crate::decision::prompt::catalog::bt25_043::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt25_043::UNSUSPEND_WHO;

// Box 1 — `[When Digivolving] [When Attacking] [Once Per Turn]`: ＜Recovery +1＞ (mandatory),
// then by trashing the most-security player's top card, this Digimon unsuspends.
static RECOVERY_THEN_PAID_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::Then {
        run: |ctx, _| {
            Ok(vec![Op::ToSecurityFromDeck {
                player: ctx.controller,
                n: 1,
            }])
        },
        next: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&UNSUSPEND_GATE),
            payment: CostPlan::One(CostPart::TrashMostSecurityTop {
                may_decline: false,
                prompt: &UNSUSPEND_WHO,
                own_label: &MODE_YOUR_SECURITY,
                opponent_label: &MODE_OPPONENT_SECURITY,
            }),
            benefit: &EffectStage::Process(|ctx, _| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![
                    // §15-7-5: the unsuspend lands even if already unsuspended (a no-op transition).
                    Op::Unsuspend { iid: me },
                ]))
            }),
        }),
    },
};

// Box 2 — `[All Turns] [Once Per Turn]` board-wide leave prevent (A5, the ST23-05 box): when
// one of the controller's [Glowing Dawn] Digimon would leave (ANY cause), by trashing the
// controller's top security card, it doesn't leave. D4 (Q6314): batch — one payment protects
// every simultaneously-leaving qualifier (the covered re-run below).
static GD_LEAVE_PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                true && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && d.is_digimon
                        && d.matches_trait(&query::TRAIT_EXACT_GLOWING_DAWN)
                })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static GD_LEAVE_PREVENT_STAGES: EffectStage = GD_LEAVE_PREVENT_TARGETS.stage();

// DUAL Option side `[Main]` — mandatory −8000 to 1 opponent Digimon for the turn, then by
// trashing your top security card, −5000 to ALL opponent Digimon for the turn.
static DEBUFF_ONE_THEN_PAID_MASS_DEBUFF_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops = Vec::new();
        // Step 1 — mandatory: "1 of your opponent's Digimon gets -8000 DP for the turn."
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        if let Some(target) = ctx
            .pick_from_iids_prompt(opps.clone(), 1, 1, &DEBUFF_PICK)?
            .first()
            .cloned()
        {
            ops.push(Op::ModifyDp {
                iid: target,
                delta: -8000,
                duration: Duration::ThisTurn,
            });
        }

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MASS_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(ops_or_nothing(vec![Op::AddTimedDigimonAura {
                controller: ctx.controller,
                dp: -5000,
                restriction: None,
                max_digivolution_cards: None,
                max_level: None,
                suspended: None,
                side: AuraSide::Opponent,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

fn use_requirement(card: &FieldCard<'_>) -> bool {
    glowing_dawn(
        card,
        &crate::card_query::catalog::bt25_043::TRAIT_EXACT_GLOWING_DAWN,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-043",
    name: "ハバキリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Glowing Dawn] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            traits: &["グローイングドーン"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    properties: &[Property::ArtsDigivolve],
    dual: Some(DualSide {
        name: "羽々斬",
        colors: &[Color::Yellow],
        use_cost: CardNumber::new(6),
        option_effect: &[Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &DEBUFF_ONE_THEN_PAID_MASS_DEBUFF_STAGES,
        })],
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] ＜Recovery +1＞. Then, by trashing the top security card of 1 player with the most security cards, this Digimon unsuspends.",
                "【進化時】【アタック時】[ターン1回]≪リカバリー+1≫。その後、最もセキュリティ枚数が多いプレイヤー1人のセキュリティを上から1枚破棄することで、このデジモンをアクティブにする。",
                "【進化時】【攻擊時】［每回合1次］《復活+1》。之後，從其中一位安全區卡片張數較多的玩家的安全區最上面廢除1張卡片，並將此數碼寶貝置為活動狀態。",
                "【进化时】【攻击时】[每回合1次]《恢复+1》。此后，可丢弃安防卡牌张数最多的1名玩家安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-5",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your opponent's Digimon gets -8000 DP for the turn. Then, by trashing your top security card, all of your opponent's Digimon get -5000 DP for the turn.",
                "【メイン】ターン終了まで、相手のデジモン1体をDP-8000。その後、自分のセキュリティを上から1枚破棄することで、ターン終了まで、相手のデジモン全てをDP-5000。",
                "【主要】在回合結束前，對方1隻數碼寶貝的DP值-8000。之後，從我方安全區最上面廢除1張卡片，在回合結束前，對方全數數碼寶貝的DP值-5000。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除）",
                "【主要】直到回合结束为止，对方1只数码宝贝的DP-8000。此后，可丢弃我方安防区最上方的1张卡牌，直到回合结束为止，对方所有数码宝贝的DP-5000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Glowing Dawn] trait Digimon would leave the battle area, by trashing your top security card, they don't leave.",
                "【お互いのターン】[ターン1回]特徴「グローイングドーン」を持つ自分のデジモンがバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］我方擁有「灼熱黎明」特徵的數碼寶貝即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当我方拥有“光辉黎明”特征的数码宝贝将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使其不会离开。\n选项：羽羽斩\n\n《使用条件《特征“光辉黎明”》》（我方存在指定的卡牌也可以无视颜色条件）",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &RECOVERY_THEN_PAID_UNSUSPEND_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &GD_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    use_requirement: Some(use_requirement),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.5 with [Glowing Dawn]: the trait-line digivolve source AND the waiver source.
    static GD5: CardDef = CardDef {
        number: "T-GD5",
        name: "Dawnfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] TAMER — a waiver source that can never Arts-Digivolve (keeps the DUAL-use
    // test pause-free after the [Main]).
    static GD_TAMER: CardDef = CardDef {
        number: "T-GDT",
        name: "Dawntamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] Digimon with no protection of its own — the leave-prevent victim.
    static GDV: CardDef = CardDef {
        number: "T-GDV",
        name: "Dawnvictimmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static FOE9: CardDef = CardDef {
        number: "T-FE9",
        name: "Foemon 9000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-FE6",
        name: "Foemon 6000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A colourless opponent Option deleting the GD victim (iid 6) — the effect-deletion vehicle.
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleteroption",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(6),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // [Main]: deletes the Digimon iids 6 AND 7 in ONE effect (the D4 simultaneous batch).
    static MASSDEL: CardDef = CardDef {
        number: "T-MASSDEL",
        name: "Massdeloption",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(
                    crate::SimultaneousData::Delete {
                        targets: vec![ctx.game.test_reference(6), ctx.game.test_reference(7)],
                    }
                    .into_ops(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn sec(n: usize) -> Vec<SecCard> {
        (0..n).map(|_| SecCard::down("T-FILL".into())).collect()
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &GD5, &GD_TAMER, &GDV, &FOE9, &FOE6, &DEL, &MASSDEL, &FILL,
        ])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // §4-6-2: the printed card reads `Can't play to the field.` above its cost circle (verified on
    // its own image), and the two ways to use a DUAL card are digivolving with the Digimon
    // information or using the Option information. The engine used to hard-play it for the printed
    // cost, and this test asserted that it did.
    #[test]
    fn the_dual_digimon_side_cannot_be_played_to_the_field() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-043".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::PlayFromHand { player: 0, idx: 0 })),
            "no play is offered for the DUAL card"
        );
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["BT25-043".to_string()]);
        assert_eq!(c.memory, before, "and nothing was paid");
        assert!(c.players[0].battle.is_empty());
    }

    // [When Digivolving] via the [Glowing Dawn] trait line (cost 3, onto a SUSPENDED source):
    // ＜Recovery +1＞ first, then — with the opponent the actual unique most (own 1+1=2 vs
    // their 3) — the gate pays THEIR top and Habakirimon unsuspends.
    #[test]
    fn digivolving_recovers_then_paid_unsuspend() {
        let reg = registry();
        let mut g = base();
        // Digivolve onto a SUSPENDED source (suspension carries over, §8-1) so the unsuspend shows.
        g.players[0].battle.push(inst(1, &["T-GD5"], true));
        g.players[0].hand = vec!["BT25-043".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].security = sec(1);
        g.players[1].security = sec(3);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // T-GD5 satisfies both the GD trait line (cost 3) and the standard yellow line — the
        // engine asks which line first; pick the cost-3 line.
        if matches!(
            e.decision().map(|d| d.kind.selection_kind().clone()),
            Some(DecisionKind::ChooseMode { .. })
        ) {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(
            matches!(
                e.decision().expect("gate").kind,
                DecisionKind::YesNo | DecisionKind::Optional { .. }
            ),
            "actual 2 vs 3 — a unique most, no security mode pick before the gate"
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the [Glowing Dawn] trait line costs 3");
        assert_eq!(c.players[0].security.len(), 2, "own 1 + ＜Recovery +1＞");
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the most-security player's top trashed"
        );
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).expect("me");
        assert!(!me.suspended, "the paid unsuspend fired");
        assert_eq!(
            c.players[0].deck.len(),
            4 - 1 - 1,
            "digivolve draw + the recovery card"
        );
    }

    // Q6312 + C-2: actual own 2+1=3 vs their 3 is a TIE — the mode pick appears and the
    // activating player chooses (here: their stack).
    #[test]
    fn most_security_tie_offers_the_choice() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-GD5"], false));
        g.players[0].hand = vec!["BT25-043".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].security = sec(2);
        g.players[1].security = sec(3);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Digivolve-line mode pick first (two matching lines) — take the cost-3 GD line.
        if matches!(
            e.decision().map(|d| d.kind.selection_kind().clone()),
            Some(DecisionKind::ChooseMode { .. })
        ) {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::AwaitDecision);

        match e.decision().expect("mode pick").kind.selection_kind() {
            DecisionKind::ChooseMode { labels, .. } => {
                assert_eq!(labels.len(), 2, "an actual 3-vs-3 tie offers BOTH players")
            }
            other => panic!("expected ChooseMode, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "own 2 + recovery, untouched"
        );
        assert_eq!(c.players[1].security.len(), 2, "their top trashed");
    }

    // Box 2: an effect deletion of ANOTHER of your [Glowing Dawn] Digimon is prevented by
    // trashing your top security card; the decline variant lets it die.
    #[test]
    fn would_leave_prevent_saves_gd_digimon_when_paid() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["T-DEL".into()];
        g.players[1].battle = vec![inst(5, &["BT25-043"], false), inst(6, &["T-GDV"], false)];
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "the [Glowing Dawn] Digimon's leave was prevented"
        );
        assert_eq!(c.players[1].security.len(), 1, "the cost was paid");

        // Decline: the deletion goes through.
        let mut g = base();
        g.players[0].hand = vec!["T-DEL".into()];
        g.players[1].battle = vec![inst(5, &["BT25-043"], false), inst(6, &["T-GDV"], false)];
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 6),
            "declined → the deletion went through"
        );
        assert_eq!(c.players[1].security.len(), 2, "nothing paid");
    }

    // D4 (Q6314): ONE opponent effect deletes BOTH [Glowing Dawn] Digimon at the same time —
    // the one activation (one security trash, one OPT) protects them ALL. Revert-proof:
    // without the batch shield the second qualifier dies (the OPT is already spent).
    #[test]
    fn one_activation_saves_all_simultaneous_gd_digimon() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["T-MASSDEL".into()];
        g.players[1].battle = vec![
            inst(5, &["BT25-043"], false),
            inst(6, &["T-GDV"], false),
            inst(7, &["T-GDV"], false),
        ];
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(KEEP_GATE.text().clone()),
            "the ONE keep gate"
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::Idle,
            "no second gate for the second simultaneous leaver (Q6314)"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "leaver #1 stayed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 7),
            "leaver #2 covered by the SAME activation"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "exactly ONE security card paid for the whole batch"
        );
    }

    // The DUAL Option side: use cost 6 (＜Use Req.＞ waived by the [Glowing Dawn] Tamer), −8000
    // to the 9000, then the paid mass −5000 — the step-1 target drops to ≤0 and dies at the
    // §17 rule check (Q6313), the 6000 survives at 1000.
    #[test]
    fn dual_use_debuffs_and_paid_mass_debuff() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-GDT"], false)); // waiver, never an arts source
        g.players[0].hand = vec!["BT25-043".into()];
        g.players[0].security = sec(1);
        g.players[1].battle = vec![inst(5, &["T-FE9"], false), inst(6, &["T-FE6"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![5, 6],
                        "both opponent Digimon are −8000 targets"
                    );
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 5),
                        1000,
                        "the first debuff lands before choosing the security cost"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 6, "the Option side pays use_cost 6");
        assert_eq!(
            c.players[0].security.len(),
            0,
            "the mass-debuff cost was paid"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "9000 − 8000 − 5000 ≤ 0 → deleted at the rule check (Q6313)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 6),
            1000,
            "6000 − 5000 = 1000 for the turn"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "BT25-043"),
            "no arts source → the used card was trashed (§9-1-5)"
        );
    }
}
