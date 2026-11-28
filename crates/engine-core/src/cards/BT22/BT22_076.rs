//! BT22-076 ShinMonzaemon（しんもんざえモン） — Digimon / Purple·Yellow / Lv.6 / DP 13000 / play 13 / Mega / Vaccine /
//!   [Puppet][DM][Ver.1].
//! Digivolve: Purple Lv.5: Cost 5 / Yellow Lv.5: Cost 5 (the frame "Purple/Yellow Lv.5" = an OR —
//!   two single-colour lines, §4-24).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[DM] trait: Cost 5.
//! [Effect]
//!   When any of your [Ver.1] trait Digimon would digivolve into this card, reduce the digivolution
//!     cost by 2.
//!   ＜Security A. +1＞ ＜Armor Purge＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] By trashing this Digimon's bottom face-down
//!     digivolution card, place 1 Digimon with as much or less DP as this Digimon as the top security
//!     card.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4939 — the flat -2 reduction STACKS with other reductions (e.g. EX9-070 [Meat]). Q4940 — you
//!   may place EITHER your own OR your opponent's Digimon as the top security card.
//!
//! - digivolve frame `{colors:[purple,yellow],lv5,cost5}` = OR (Purple Lv.5 / Yellow Lv.5), PLUS the
//!   [DM]-trait Lv.5 special line (all cost 5).
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_076::SEC_GATE;
use crate::decision::prompt::catalog::bt22_076::SEC_PICK;

/// effect[0]: a [Ver.1] source digivolving into this card reduces the cost by a flat 2.
fn cost_reduce_flat2(ctx: &IncomingDigivolutionCtx) -> RunResult {
    let source_ver1 = ctx.digivolving_digimon_sources().iter().any(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| crate::card_query::catalog::bt22_076::TRAIT_EXACT_1.matches(&d))
    });

    if !source_ver1 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(2)))
}

/// Every Digimon (either side, Q4940) whose effective DP is at most `me`'s.
fn dp_capped_targets(ctx: &Ctx, me: Iid) -> Vec<Iid> {
    let cap = ctx.dp(&me);
    ctx.all_digimons(Filter::any_digimon())
        .into_iter()
        .filter(|iid| ctx.dp(iid) <= cap)
        .collect()
}

/// effect[3] `[When Digivolving][When Attacking][OPT]`: trash the bottom face-down dvc, place 1
/// Digimon (own or opponent) with DP ≤ this Digimon's as the top security card.
static TRASH_PLACE_SECURITY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SEC_GATE),
    payment: CostPlan::One(CostPart::TrashBottomFacedown {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        // §15-7-2 / §15-8-3-7: both the cap and the candidates are read on the post-cost board
        // (Q4085/Q4112 — "DP or less" reads the DP the earlier processing left).
        let cands = dp_capped_targets(ctx, me);
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SEC_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
            iid: target,
            top: true,
            face_up: false,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT22-076",
    name: "しんもんざえモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // Lv.5 w/[DM] trait: Cost 5.
        DigivolveReq {
            level: Some(5),
            cost: 5,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_1,
    ],
    properties: &[Property::SecurityAttack(1), Property::ArmorPurge],
    effect_texts: &[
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
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing this Digimon's bottom face-down digivolution card, place 1 Digimon with as much or less DP as this Digimon as the top security card.",
                "【進化時】【アタック時】[ターンに1回]このデジモンの裏向きの進化元を下から1枚破棄することで、このデジモンのDP以下のデジモン1体をセキュリティの上に置く。",
                "【進化時】【攻擊時】［每回合1次］從下面廢除此數碼寶貝背面朝上的進化元卡1張，並將1隻DP值低於等於此數碼寶貝的數碼寶貝放置在安全區上面。",
                "【进化时】【攻击时】[每回合1次]可丢弃此数码宝贝最下方的1张正面朝下的进化源，并将1只DP不高于此数码宝贝DP的数码宝贝置于安防区最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When any of your [Ver.1] trait Digimon would digivolve into this card, reduce the digivolution cost by 2.",
                "特徴に「Ver.1」を持つ自分のデジモンがこのカードに進化するとき、支払う進化コスト-2。",
                "我方擁有「Ver.1」特徵的數碼寶貝進化成這張卡片時，耗費進化消耗值-2。",
                "当我方拥有“Ver.1”特征的数码宝贝将要进化成此卡牌时，需支付的进化费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::incoming_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| cost_reduce_flat2(ctx),
        }),
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH_PLACE_SECURITY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [DM] source (NOT [Ver.1], so the flat-2 reducer stays out of the cost).
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[
            crate::TypeTrait::PUPPET,
            crate::TypeTrait::DM,
            crate::TypeTrait::VER_5,
        ],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    #[test]
    fn structure_security_attack_armor_purge_and_or_lines() {
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
        assert!(CARD.properties.contains(&Property::ArmorPurge));
        // OR digivolve lines (each single-colour) + the [DM] line.
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(CARD.digivolve.iter().any(|r| r.traits == ["DM"]));
    }

    // effect[0] `When::WouldDigivolve`: a [Ver.1] trait source digivolving into ShinMonzaemon
    // reduces the digivolve cost by a flat 2.
    #[test]
    fn would_digivolve_reduces_cost_flat_two() {
        static VER1_SRC: CardDef = CardDef {
            number: "T-V1",
            name: "Ver1mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::VER_1],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VER1_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 13;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-V1"], false));
        g.players[0].hand = vec!["BT22-076".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 13 - 3, "line cost 5 - flat 2 = paid 3");
    }

    // Place 2 face-down under a source, digivolve into ShinMonzaemon → [When Digivolving] trashes a
    // face-down and places the low-DP opponent Digimon as its (opponent's) top security card.
    #[test]
    fn digivolving_trashes_facedown_and_places_security() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &FILLER, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"], false));
        g.players[0].battle.push(inst(5, &["T-PLC"], false));
        g.players[0].hand = vec!["BT22-076".into()];
        g.players[0].trash = vec!["T-FIL".into(), "T-FIL".into()];
        g.players[0].deck = vec!["T-FIL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // DP 3000 ≤ 13000
        let opp_sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 5 }),
            StepResult::Idle
        );
        assert_eq!(common::facedown_digivolution_count(e.committed(), 1), 2);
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
        while r == StepResult::AwaitDecision && guard < 20 {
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
            "one face-down dvc trashed"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "opponent Digimon left the field"
        );
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before + 1,
            "placed as the opponent's top security card"
        );
    }
}
