//! BT22-038 Monzaemon（もんざえモン） — Digimon / Yellow / Lv.5 / DP 8000 / play 8 / Ultimate / Vaccine /
//!   [Puppet][DM][Ver.1].
//! Digivolve: Yellow Lv.4: Cost 4.
//!   [Special Digivolution Condition] [Digivolve] [Numemon]: Cost 3 / Lv.4 w/[DM] trait: Cost 4.
//! [Effect]
//!   When any of your Digimon with the [Ver.1] trait would digivolve into this card, for each of its
//!     face-down digivolution cards, reduce the digivolution cost by 1.
//!   ＜Armor Purge＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] By trashing this Digimon's bottom face-down
//!     digivolution card, until your opponent's turn ends, 1 of their Digimon can't activate [When
//!     Digivolving] effects and gets -4000 DP.
//! [Inherited] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! [Security] (none)
//! Q&A: Q4884 — the face-down reduction STACKS with other reductions (e.g. EX9-070 [Meat]). Q4885-Q4889
//!   — "can't activate [When Digivolving] effects" blocks triggering AND effects that would activate a
//!   `[When Digivolving]`; a `[When Digivolving][When Attacking]` box may still activate on the
//!   [When Attacking] timing (Q4886), and a suppressed digivolve activation does not count for the
//!   [X Per Turn] limit (Q4889).
//!
//! - inherited `[When Attacking][OPT]`: 1 opponent Digimon -4000 DP for the turn (mandatory pick).
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_038::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt22_038::INH_PICK;
use crate::decision::prompt::catalog::bt22_038::TRASH_GATE;

/// effect[0]: when a [Ver.1] source digivolves into this card, reduce the cost by its face-down count.
fn cost_reduce_per_facedown(ctx: &IncomingDigivolutionCtx) -> RunResult {
    common::cost_reduce_per_facedown_by_trait(
        ctx,
        &crate::card_query::catalog::bt22_038::TRAIT_EXACT_1,
    )
}

/// effect[1] `[When Digivolving][When Attacking][OPT]`: trash the bottom face-down dvc, then lock 1
/// opponent's [When Digivolving] and give it -4000 DP until their turn ends.
static TRASH_FACEDOWN_DEBUFF_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashBottomFacedown {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let dur = until_their_turn_end(ctx);

        // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        if opps.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(opps, 1, 1, &DEBUFF_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::Restrict {
                iid: target.clone(),
                restriction: Restriction::WhenDigivolvingEffects,
                duration: dur.clone(),
            },
            Op::ModifyDp {
                iid: target,
                delta: -4000,
                duration: dur,
            },
        ]))
    }),
});

/// Inherited `[When Attacking][OPT]`: 1 opponent Digimon gets -4000 DP for the turn.
fn inherited_debuff(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if opps.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(opps, 1, 1, &INH_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -4000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-038",
    name: "もんざえモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Numemon]: Cost 3 — a BARE bracket (§2-3-1-2 EXACT name,): [PlatinumNumemon],
        // [GoldNumemon], [BlackKingNumemon] and Numemon (X Antibody) only CONTAIN it.
        DigivolveReq {
            name_exact: Some("ヌメモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Lv.4 w/[DM] trait: Cost 4.
        DigivolveReq {
            level: Some(4),
            cost: 4,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_1,
    ],
    properties: &[Property::ArmorPurge],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-4000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing this Digimon's bottom face-down digivolution card, until your opponent's turn ends, 1 of their Digimon can't activate [When Digivolving] effects and gets -4000 DP.",
                "【進化時】【アタック時】[ターンに1回]このデジモンの裏向きの進化元を下から1枚破棄することで、相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、DP-4000。",
                "【進化時】【攻擊時】［每回合1次］從下面廢除此數碼寶貝背面朝上的進化元卡1張，在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果、DP值-4000。",
                "【进化时】【攻击时】[每回合1次]可丢弃此数码宝贝最下方的1张正面朝下的进化源，直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果，且其DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When any of your Digimon with the [Ver.1] trait would digivolve into this card, for each of its face-down digivolution cards, reduce the digivolution cost by 1.",
                "特徴に「Ver.1」を持つ自分のデジモンがこのカードに進化するとき、そのデジモンの裏向きの進化元1枚ごとに、支払う進化コスト-1。",
                "我方擁有「Ver.1」特徵的數碼寶貝進化成這張卡片時，該數碼寶貝每有1張背面朝上的進化元卡，耗費進化消耗值-1。",
                "当我方拥有“Ver.1”特征的数码宝贝将要进化成此卡牌时，该数码宝贝每持有1张正面朝下的进化源，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::incoming_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| cost_reduce_per_facedown(ctx),
        }),
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH_FACEDOWN_DEBUFF_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Ver.1] source (used both as the digivolve source and to hold face-down dvc).
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[
            crate::TypeTrait::PUPPET,
            crate::TypeTrait::DM,
            crate::TypeTrait::VER_1,
        ],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "フィルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A test-local placer: on [Main] place 2 trash cards face-down under iid 1.
    fn place_fd(_ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::PlaceFacedownAsDigivolution {
                player: 0,
                host: _ctx.game.test_reference(1),
                source: FacedownSource::Trash {
                    order: PlacementOrder::Choose,
                    indices: vec![0, 1],
                },
            },
        ]))
    }
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
                run: |ctx| place_fd(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // Inherited [When Attacking][Once Per Turn] (effect index 2, distinct from the [Top]-scoped
    // effect index 1): buried Monzaemon, attacking gives 1 opponent Digimon -4000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 60;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-038", "T-FIL"], false)); // buried under a top card
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000, "5000 - 4000");
    }

    #[test]
    fn structure_reducer_armor_purge_and_lines() {
        assert!(CARD.properties.contains(&Property::ArmorPurge));
        assert!(CARD.effects.iter().any(|e| e.when == When::WouldDigivolve));
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::WhenDigivolvingOrAttacking)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ヌメモン") && r.cost == 3)
        );
    }

    // Place 2 face-down dvc under a Lv.4 source, digivolve into Monzaemon → [When Digivolving]
    // trashes the bottom face-down and debuffs an opponent.
    #[test]
    fn when_digivolving_trashes_facedown_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &FILLER, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"], false)); // Lv.4 [DM] source
        g.players[0].battle.push(inst(5, &["T-PLC"], false)); // placer
        g.players[0].hand = vec!["BT22-038".into()];
        g.players[0].deck = vec!["T-FIL".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-FIL".into(), "T-FIL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        // 1) place 2 face-down dvc under the source.
        assert_eq!(
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 5 }),
            StepResult::Idle
        );
        assert_eq!(common::facedown_digivolution_count(e.committed(), 1), 2);
        // 2) digivolve the source into Monzaemon (Lv.4 [DM] line, cost 4) → [When Digivolving].
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Yellow") && labels[1].en.contains("DM"))
        );
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(1));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![options.into_iter().find(|&x| x == 10).unwrap_or(0)]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            common::facedown_digivolution_count(c, 1),
            1,
            "one face-down dvc trashed as the cost"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent still on field"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "opponent can't activate [When Digivolving]"
        );
    }

    // §15-7-5: an empty opponent board does not withhold the offer — a player may want that
    // face-down digivolution card in the trash whatever the opponent fields.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &FILLER, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"], false));
        g.players[0].battle.push(inst(5, &["T-PLC"], false));
        g.players[0].hand = vec!["BT22-038".into()];
        g.players[0].deck = vec!["T-FIL".into()];
        g.players[0].trash = vec!["T-FIL".into(), "T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 5 }),
            StepResult::Idle
        );
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Yellow") && labels[1].en.contains("DM"))
        );
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(1));
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        assert!(saw_gate, "the gate was offered with no opponent to lock");
        let c = e.committed();
        assert_eq!(
            common::facedown_digivolution_count(c, 1),
            1,
            "the cost was really paid — one face-down digivolution card was trashed"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }
    /// The `[Special Digivolution Condition]` bracket is BARE, so it is a §2-3-1-2 EXACT
    /// name (`name_exact`), never the §2-3-1-3 "in its name" contains field. BT14-063 / BT14-066 / BT22-031 / BT22-065 and Numemon (X Antibody) all merely CONTAIN it.
    ///
    /// Both fixtures are off-colour and off-level for the printed line, so the special line is the
    /// only one that can accept them — which is what makes the second assertion mean "the name
    /// criterion rejected it" and not "some other line happened not to match".
    #[test]
    fn special_line_reads_an_exact_name_not_a_contains() {
        static EXACT_SRC: CardDef = CardDef {
            number: "T-EX",
            name: "ヌメモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static CONTAINS_SRC: CardDef = CardDef {
            number: "T-CT",
            name: "プラチナヌメモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EXACT_SRC, &CONTAINS_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-EX"], false));
        g.players[0].battle.push(inst(2, &["T-CT"], false));
        g.players[0].hand = vec!["BT22-038".into()];
        g.players[0].deck = vec!["T-EX".into(), "T-EX".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an exact [Numemon] satisfies the bare bracket"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "[PlatinumNumemon] only CONTAINS the bracketed name, so no line accepts it"
        );
    }
}
