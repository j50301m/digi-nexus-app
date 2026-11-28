//! BT12-089 Takato Matsuki.
//! tamer; red; play cost 4; level none; DP none.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Turn] If you have 2 memory or less, set your memory to 3.[Main][Once Per Turn] By placing this Tamer and 1 [Growlmon] and 1 [WarGrowlmon] from your trash in any order as the bottom digivolution cards of one of your [Guilmon], that Digimon may digivolve into [Gallantmon] in your hand for the cost, ignoring its level. The Digimon digivolved by this effect gets +2000 DP for the turn.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::card_query::catalog::bt12_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_089::GUILMON_PICK;
use crate::decision::prompt::catalog::bt12_089::MAIN_GATE;

use crate::decision::prompt::catalog::bt12_089::GALLANTMON_PICK;

fn start_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// Your battle [Guilmon].
fn your_guilmon(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_GUILMON))
        .collect()
}

/// §2-3-1-2: the first trash index of a Digimon card NAMED `needle`. Both names this card places
/// are printed as bare brackets, so [BlackWarGrowlmon] is not a [WarGrowlmon].
fn trash_index_named(ctx: &Ctx, needle: &crate::NameRef) -> Option<usize> {
    ctx.game.trash(ctx.controller).iter().position(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| d.printed_card_type() == CardType::Digimon && needle.matches(&d))
    })
}

/// `[Main]` legality (Q2224 /): a [Guilmon] in play AND 1 [Growlmon] + 1 [WarGrowlmon] in
/// trash (the placement cost must be payable — an always-offered no-op [Main] is illegal).
fn can_combo(ctx: &Ctx) -> bool {
    if ctx.self_iid.clone().is_none() || your_guilmon(ctx).is_empty() {
        return false;
    }
    // Two distinct trash slots — one named [WarGrowlmon], one named [Growlmon].
    let Some(war) = trash_index_named(
        ctx,
        &crate::card_query::catalog::bt12_089::NAME_EXACT_WARGROWLMON,
    ) else {
        return false;
    };
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .any(|(i, c)| {
            i != war
                && ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_EXACT_GROWLMON.matches(&d)
                })
        })
}

static MAIN_COMBO_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
        first: CostTrashCard {
            accept: |d| {
                d.printed_card_type() == CardType::Digimon
                    && query::NAME_EXACT_WARGROWLMON.matches(&d)
            },
            prompt: &CARD_PLACEMENT_PICK,
            auto_single: false,
        },
        second: CostTrashCard {
            accept: |d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_GROWLMON.matches(&d)
            },
            prompt: &CARD_PLACEMENT_PICK,
            auto_single: false,
        },
        host: CostPlacementHost::Field {
            candidates: your_guilmon,
            prompt: &GUILMON_PICK,
            auto_single: true,
        },
        host_first: false,
        include_self: true,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        then_digivolve_into_gallantmon(ctx, host)
    }),
});

/// "…that Digimon may digivolve into [Gallantmon] in your hand for the cost, ignoring its level. The
/// Digimon digivolved by this effect gets +2000 DP for the turn." Q2223: the digivolve is "may" —
/// declining still leaves the placements paid. Q2224: the digivolve is a sub-step of this effect.
fn then_digivolve_into_gallantmon(ctx: &Ctx, host: Iid) -> RunResult {
    // The hand slots this host may reach once only the level is waived — the engine's own
    // enumeration, narrowed to the [Gallantmon] name this effect prints.
    let gallantmon: Vec<usize> = ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt12_089::IGNORE_LEVEL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_GALLANTMON.matches(&d),
    );
    if gallantmon.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = gallantmon
        .iter()
        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
        .collect();
    let Some(hand_index) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &GALLANTMON_PICK)?
        .first()
        .and_then(|&pos| gallantmon.get(pos))
        .copied()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host.clone(),
            hand_index,
            payment: Payment::PrintedCost { discount: 0 },
            // 「Lv.を無視して」: only the level clause counts as met; colour, name and traits stand.
            requirements: crate::effect_evolution::catalog::bt12_089::IGNORE_LEVEL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }],
        move |_, applied| {
            if !applied.took_effect(0) {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: host,
                delta: 2000,
                duration: Duration::ThisTurn,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-089",
    name: "松田啓人",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main][Once Per Turn]",
                "【メイン】[ターンに1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main][Once Per Turn] By placing this Tamer and 1 [Growlmon] and 1 [WarGrowlmon] from your trash in any order as the bottom digivolution cards of one of your [Guilmon], that Digimon may digivolve into [Gallantmon] in your hand for the cost, ignoring its level. The Digimon digivolved by this effect gets +2000 DP for the turn.",
                "【メイン】[ターンに1回]このテイマーと自分のトラッシュの「グラウモン」と「メガログラウモン」1枚ずつを好きな順番で自分の「ギルモン」の進化元の下に置くことで、そのデジモンを手札の「デュークモン」にLv.を無視してコストを支払って進化できる。このターンの間、この効果で進化したデジモンをDP+2000。",
                "【主要】［每回合1次］將此馴獸師和我方廢卡區中的「古拉獸」和「大古拉獸」各1張依任意順序放置在我方「基爾獸」的進化元下面，該數碼寶貝可無視Lv.耗費消耗值進化成手牌中的「紅蓮騎士獸」。此回合內，以此效果進化的數碼寶貝的DP值+2000。",
                "【主要】[每回合1次]可将此驯兽师，和我方废弃区中的1张“古拉兽”和1张“大古拉兽”自选顺序置于我方“基尔兽”的进化源最下方，并可以支付费用将该数码宝贝无视Lv.条件进化成手牌中的“公爵兽”。本回合中，通过此效果进化成的数码宝贝DP+2000。",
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
                run: |ctx| start_turn_set_memory(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(can_combo)),
                stages: &MAIN_COMBO_STAGES,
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

    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GROWLMON: CardDef = CardDef {
        number: "T-GROW",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WARGROWLMON: CardDef = CardDef {
        number: "T-WAR",
        name: "メガログラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // [Gallantmon] with a printed Lv.5 line (cost 4) — its level is ignored by the effect.
    static GALLANTMON: CardDef = CardDef {
        number: "T-GALL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: place Takato + Growlmon + WarGrowlmon under a Guilmon, then digivolve into Gallantmon.
    #[test]
    fn main_places_then_digivolves_into_gallantmon() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &GROWLMON, &WARGROWLMON, &GALLANTMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-089"])); // Takato (self)
        g.players[0].battle.push(on_field(2, &["T-GUIL"])); // the Guilmon host
        g.players[0].hand = vec!["T-GALL".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3]; // §8-1-3 draw
        g.players[0].trash = vec!["T-GROW".into(), "T-WAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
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
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Guilmon host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-GALL"),
            "digivolved into Gallantmon"
        );
        assert!(
            host.stack().iter().any(|x| x == "BT12-089"),
            "Takato placed under the host"
        );
        assert!(
            host.stack().iter().any(|x| x == "T-GROW"),
            "Growlmon placed under the host"
        );
        assert!(
            host.stack().iter().any(|x| x == "T-WAR"),
            "WarGrowlmon placed under the host"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            12000 + 2000,
            "the digivolved Digimon got +2000 DP"
        );
        assert_eq!(c.memory, 8 - 4, "paid Gallantmon's printed line cost (4)");
    }

    /// §2-3-5-3: "ignoring its level" waives the LEVEL and nothing else, so a cheaper printed line
    /// whose COLOUR condition the host cannot meet is not a line it may pay.
    #[test]
    fn a_cheaper_line_the_host_cannot_meet_is_not_the_price() {
        // Two printed lines: a red Lv.5 cost 4 (met once the level is waived) and a cheaper BLUE
        // Lv.5 cost 1 the red [Guilmon] can never satisfy.
        static GALLANTMON_TWO_LINE: CardDef = CardDef {
            number: "T-GALL2",
            name: "デュークモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            digivolve: &[
                DigivolveReq {
                    colors: &[Color::Red],
                    level: Some(5),
                    cost: 4,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Blue],
                    level: Some(5),
                    cost: 1,
                    ..DigivolveReq::EMPTY
                },
            ],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &GUILMON,
            &GROWLMON,
            &WARGROWLMON,
            &GALLANTMON_TWO_LINE,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-089"]));
        g.players[0].battle.push(on_field(2, &["T-GUIL"]));
        g.players[0].hand = vec!["T-GALL2".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3];
        g.players[0].trash = vec!["T-GROW".into(), "T-WAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-GALL2"),
            "digivolved into Gallantmon"
        );
        assert_eq!(
            c.memory,
            8 - 4,
            "paid the RED line (4) — the blue Lv.5 line the host cannot meet is not offered"
        );
    }

    /// §2-3-5-3: "ignoring its level" waives the LEVEL and nothing else, so a line the host fails
    /// on its NAME is not a line it may digivolve on — the placements still happen (Q2223).
    #[test]
    fn a_line_the_host_fails_on_its_name_does_not_digivolve() {
        static GALLANTMON_NAMED: CardDef = CardDef {
            number: "T-GALLN",
            name: "デュークモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(5),
                cost: 4,
                name_exact: Some("アグモン"),
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &GUILMON,
            &GROWLMON,
            &WARGROWLMON,
            &GALLANTMON_NAMED,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-089"]));
        g.players[0].battle.push(on_field(2, &["T-GUIL"]));
        g.players[0].hand = vec!["T-GALLN".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3];
        g.players[0].trash = vec!["T-GROW".into(), "T-WAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_digivolve_gate = false;
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                .cloned()
                .as_ref()
                == Some(&GALLANTMON_PICK)
            {
                saw_digivolve_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_digivolve_gate,
            "no line the host meets → the digivolve gate is not asked"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Guilmon host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-GUIL"),
            "the [Agumon]-only line refuses a [Guilmon] however its level reads"
        );
        assert_eq!(c.players[0].hand, ["T-GALLN"]);
        assert_eq!(c.memory, 8, "nothing was paid");
    }

    /// With two [Gallantmon]s in hand only the one whose line the host meets is offered — the
    /// [Agumon]-only line is not a line a [Guilmon] may digivolve on, however its level reads.
    #[test]
    fn the_target_pick_offers_only_the_line_the_host_meets() {
        static GALLANTMON_NAMED: CardDef = CardDef {
            number: "T-GALLN",
            name: "デュークモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(5),
                cost: 4,
                name_exact: Some("アグモン"),
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &GUILMON,
            &GROWLMON,
            &WARGROWLMON,
            &GALLANTMON,
            &GALLANTMON_NAMED,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-089"]));
        g.players[0].battle.push(on_field(2, &["T-GUIL"]));
        g.players[0].hand = vec!["T-GALLN".into(), "T-GALL".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3];
        g.players[0].trash = vec!["T-GROW".into(), "T-WAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut offered: Option<Vec<CardId>> = None;
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { options, .. } => {
                    offered = Some(options);
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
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
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            offered,
            Some(vec!["T-GALL".to_string()]),
            "the [Agumon]-only printing is not offered"
        );
        assert_eq!(
            c_top(e.committed(), 2),
            Some("T-GALL".to_string()),
            "the offered [Gallantmon] is what it digivolved into"
        );
    }

    /// The host's stack top, for the assertions above.
    fn c_top(g: &Game, iid: crate::Iid) -> Option<String> {
        g.players[0]
            .battle
            .iter()
            .find(|i| i.iid == iid)
            .and_then(|i| i.stack_top())
            .cloned()
    }

    /// The host meets NO printed line once only the level is waived, so there is nothing to
    /// digivolve into — the placements still happen (Q2223), the digivolution does not.
    #[test]
    fn no_meetable_line_means_no_digivolution() {
        static GALLANTMON_BLUE: CardDef = CardDef {
            number: "T-GALLB",
            name: "デュークモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            digivolve: &[DigivolveReq {
                colors: &[Color::Blue],
                level: Some(5),
                cost: 1,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &GUILMON,
            &GROWLMON,
            &WARGROWLMON,
            &GALLANTMON_BLUE,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-089"]));
        g.players[0].battle.push(on_field(2, &["T-GUIL"]));
        g.players[0].hand = vec!["T-GALLB".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3];
        g.players[0].trash = vec!["T-GROW".into(), "T-WAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_digivolve_gate = false;
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                .cloned()
                .as_ref()
                == Some(&GALLANTMON_PICK)
            {
                saw_digivolve_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_digivolve_gate,
            "nothing to digivolve into → the gate is not asked"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Guilmon host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-GUIL"),
            "the blue [Gallantmon] is not a legal destination for a red [Guilmon]"
        );
        assert!(
            host.stack().iter().any(|x| x == "T-WAR"),
            "the placements were still paid (Q2223)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GALLB"),
            "the hand card stayed put"
        );
    }

    // Q2223: place the cards but DECLINE the digivolve — the placed cards stay; no digivolve.
    #[test]
    fn main_places_then_declines_digivolve() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &GROWLMON, &WARGROWLMON, &GALLANTMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-089"]));
        g.players[0].battle.push(on_field(2, &["T-GUIL"]));
        g.players[0].hand = vec!["T-GALL".into()];
        g.players[0].trash = vec!["T-GROW".into(), "T-WAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        let mut yesno_count = 0;
        let mut yesno_intents: Vec<PickIntent> = Vec::new();
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            let kind = d.kind.selection_kind().clone();
            if matches!(&kind, DecisionKind::ChooseMaterials { .. }) {
                yesno_intents.push(d.prompt.intent);
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yesno_count += 1;
                    yesno_intents.push(d.prompt.intent);
                    // First gate (place) = yes; second gate (digivolve) = no.
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Bool(yesno_count == 1),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { min: 1, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    yesno_intents.push(d.prompt.intent);
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![]),
                    )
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
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Guilmon host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-GUIL"),
            "Guilmon still on top (no digivolve)"
        );
        assert!(
            host.stack().iter().any(|x| x == "BT12-089"),
            "Takato still placed under (Q2223)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GALL"),
            "Gallantmon stays in hand"
        );
        // §15-1-6: paying the cost selected the processing, so the effect ACTIVATED — and
        // §15-4-1-1/-1-2 (Q2620) keep it activated through the rest of its resolution. The second
        // question therefore decides one optional processing, not whether the effect happens, and
        // must not be titled "activate this effect?".
        assert_eq!(
            yesno_intents,
            vec![PickIntent::MayActivate, PickIntent::Choose],
            "the run's first question is the activation decision; the second is not"
        );
    }

    // effect[0] [Start of Your Turn]: ≤2 memory → set memory to 3.
    #[test]
    fn start_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &GUILMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-089"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "memory set to 3 at start of your turn"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &GUILMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-GUIL"]));
        g.players[0].security = vec!["BT12-089".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-089")),
            "the Tamer played from security for free"
        );
    }
    #[test]
    fn a_failed_digivolution_keeps_the_paid_cards_but_gives_no_dp() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &GROWLMON, &WARGROWLMON, &GALLANTMON]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 20;
        let mut host = on_field(2, &["T-GUIL"]);
        host.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Digivolve),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle = vec![on_field(1, &["BT12-089"]), host];
        g.players[0].hand = vec!["T-GALL".into()];
        g.players[0].trash = vec!["T-GROW".into(), "T-WAR".into()];
        let action = Action::ActivateMain { iid: 1 };
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut e = Engine::new(g, &reg);
        let mut step = crate::cards::common::act_with_placement_order(&mut e, action);
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                break;
            }
            step = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert_eq!(e.committed().players[0].battle[0].stack().len(), 4);
        assert_eq!(e.committed().players[0].hand, ["T-GALL"]);
        assert_eq!(e.committed().memory, 8);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 2), 3000);
    }

    /// §2-3-1-2: 「「グラウモン」と「メガログラウモン」1枚ずつ」 — both bare, so a card merely
    /// HOLDING the name does not pay. [BlackWarGrowlmon] is not a [WarGrowlmon].
    #[test]
    fn a_lookalike_in_the_trash_does_not_make_the_main_legal() {
        static BLACK_WARGROWLMON: CardDef = CardDef {
            number: "T-BWAR",
            name: "ブラックメガログラウモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &GUILMON,
            &GROWLMON,
            &WARGROWLMON,
            &BLACK_WARGROWLMON,
            &GALLANTMON,
        ]);
        let board = |war: &str| {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 8;
            g.next_iid = 100;
            g.players[0].battle.push(on_field(1, &["BT12-089"]));
            g.players[0].battle.push(on_field(2, &["T-GUIL"]));
            g.players[0].hand = vec!["T-GALL".into()];
            g.players[0].trash = vec!["T-GROW".into(), war.into()];
            g
        };
        let action = Action::ActivateMain { iid: 1 };
        assert!(
            !crate::legal_actions(&board("T-BWAR"), &reg)
                .expect("board query settles")
                .contains(&action),
            "[BlackWarGrowlmon] holds the name but is not [WarGrowlmon], so the cost cannot be paid"
        );
        assert!(
            crate::legal_actions(&board("T-WAR"), &reg)
                .expect("board query settles")
                .contains(&action),
            "a real [WarGrowlmon] pays it"
        );
    }
}
