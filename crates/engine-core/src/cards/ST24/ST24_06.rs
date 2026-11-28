//! ST24-06 RizeGreymon（ライズグレイモン） — Yellow/Red Digimon, Lv.5, DP 8000, play cost 7, Ultimate,
//! [Cyborg]/[DATA SQUAD], Vaccine, rarity R.
//! Digivolve: Yellow Lv.4: Cost 4 / Red Lv.4: Cost 4
//!            [Special Digivolution Condition] [Digivolve] [GeoGreymon]/Lv.4 w/[DATA SQUAD]
//!            trait: Cost 3
//! Effect: [On Play] [When Digivolving] [When Attacking] [Once Per Turn] 1 of your opponent's
//!         Digimon gets -5000 DP for the turn. Then, by trashing 2 bottom face-down cards
//!         from under any of your Tamers, you may play or use 1 [DATA SQUAD] trait card with
//!         a play or use cost of 5 or less from your hand without paying the cost.
//! Inherited: [All Turns] [Once Per Turn] When this Digimon with [ShineGreymon] in its name
//!            or the [DATA SQUAD] trait would leave the battle area, by trashing the bottom
//!            face-down card from under any of your Tamers, it doesn't leave.
//! Security: (none)
//! (ja) [特殊進化] 〔進化〕「ジオグレイモン」/特徴「セイバーズ」を持つLv.4:コスト3
//!      【登場時】【進化時】【アタック時】[ターン1回]ターン終了まで、相手のデジモン1体をDP-5000。
//!      その後、自分のテイマーの下にある裏向きのカードを下から2枚破棄することで、自分の手札から、
//!      特徴「セイバーズ」を持つ登場/使用コスト5以下のカード1枚をコストを支払わず登場/使用できる。
//!      【お互いのターン】[ターン1回]名称に「シャイングレイモン」を含むか特徴「セイバーズ」を持つ
//!      このデジモンがバトルエリアを離れるとき、自分のテイマーの下にある裏向きのカードを下から
//!      1枚破棄することで、離れない。
//!
//! References: §15-14-1, §15-7, §15-7-3, §15-7-5.

use crate::card_query::catalog::st24_06 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_06::DEBUFF_PICK;
use crate::decision::prompt::catalog::st24_06::LEAVE_GATE;
use crate::decision::prompt::catalog::st24_06::PLAY_PICK;
use crate::decision::prompt::catalog::st24_06::TRASH_GATE;

/// "1 [DATA SQUAD] trait card with a play or use cost of 5 or less" — the cost read is
/// per-mode: `play_cost` covers the play (Digimon/Tamer) AND a pure Option's use (the one
/// `option_use_cost` derivation); a DUAL also qualifies via its Option side's `use_cost`.
fn data_squad_le5(ctx: &Ctx, d: LiveCard<'_>) -> bool {
    data_squad(&d, &crate::card_query::catalog::st24_06::TRAIT_EXACT_1)
        && match PlayUsePermission::PlayOrUse.action_for(d) {
            Some(PlayUseAction::Play) => d.is_play_cost_at_most(5),
            Some(PlayUseAction::Use) => ctx
                .option_use_cost(ctx.controller, CardZone::Hand, &d)
                .at_most(5),
            None => false,
        }
}

// [On Play] [When Digivolving] [When Attacking] [Once Per Turn]: mandatory −5000, then the
// ×2 under-Tamer trash cost opening the free [DATA SQUAD] ≤5 play-or-use.
static DEBUFF_THEN_FREE_PLAY_OR_USE_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops = Vec::new();
        // "1 of your opponent's Digimon gets -5000 DP for the turn." — mandatory; none → skipped.
        if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            ops.push(Op::ModifyDp {
                iid: t,
                delta: -5000,
                duration: Duration::ThisTurn,
            });
        }
        Ok(ops)
    },
    next: &PAY_FOR_FREE_PLAY_OR_USE_STAGES,
};

static PAY_FOR_FREE_PLAY_OR_USE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 2 }),
    benefit: &EffectStage::Process(|ctx, _| {
        let mut benefit = Vec::new();
        play_or_use_free(
            ctx,
            &mut benefit,
            PlayUsePermission::PlayOrUse,
            |d| data_squad_le5(ctx, d),
            &PLAY_PICK,
        )?;
        Ok(ops_or_nothing(benefit))
    }),
});

// Inherited [All Turns] [Once Per Turn]: when this Digimon (host) with [ShineGreymon] in
// its name or the [DATA SQUAD] trait would leave, by trashing 1 stored card, it doesn't.
static WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };

        if iid != host {
            return false;
        }

        if !top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| {
            d.matches_name(&query::NAME_CONTAINS_SHINEGREYMON)
                || data_squad(&d, &crate::card_query::catalog::st24_06::TRAIT_EXACT_1)
        }) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST24-06",
    name: "ライズグレイモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // "[GeoGreymon]: Cost 3" — §2-3-1-2: a bare [X] is the EXACT name (alias-aware).
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("ジオグレイモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // "Lv.4 w/[DATA SQUAD] trait: Cost 3" — the OR alternative as its own line.
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &["セイバーズ"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::DATA_SQUAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -5000 DP for the turn. Then, by trashing 2 bottom face-down cards from under any of your Tamers, you may play or use 1 [DATA SQUAD] trait card with a play or use cost of 5 or less from your hand without paying the cost.",
                "【登場時】【進化時】【アタック時】[ターン1回]ターン終了まで、相手のデジモン1体をDP-5000。その後、自分のテイマーの下にある裏向きのカードを下から2枚破棄することで、自分の手札から、特徴「セイバーズ」を持つ登場/使用コスト5以下のカード1枚をコストを支払わず登場/使用できる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-5000。之後，從最下面廢除2張我方馴獸師下面背面朝上的卡片，從我方手牌中，1張擁有「拯救隊」特徵登場/使用消耗值5以下的卡片不需耗費消耗值即可登場/使用。",
                "【登场时】【进化时】【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-5000。此后，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的2张，并可以从我方的手牌中，不支付费用登场/使用1张拥有“拯救队”特征且登场费用/费用不高于5的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [ShineGreymon] in its name or the [DATA SQUAD] trait would leave the battle area, by trashing the bottom face-down card from under any of your Tamers, it doesn't leave.",
                "【お互いのターン】[ターン1回]名称に「シャイングレイモン」を含むか特徴「セイバーズ」を持つこのデジモンがバトルエリアを離れるとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］名稱包含「閃光暴龍獸」或擁有「拯救隊」特徵的此數碼寶貝即將離開戰鬥區時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，即不會離開。",
                "【双方的回合】[每回合1次]当名称中包含“闪光暴龙兽”或拥有“拯救队”特征的此数码宝贝将要离开战斗区时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &DEBUFF_THEN_FREE_PLAY_OR_USE_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The exact-name digivolve source — a GREEN Lv.4 named "GeoGreymon" matches ONLY the
    // name_exact line (neither standard colour line, no trait).
    static GEO: CardDef = CardDef {
        number: "T-GEO",
        name: "ジオグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A green Lv.4 with the trait — the trait-line source AND a near-miss for name_exact.
    static DS4: CardDef = CardDef {
        number: "T-DS4",
        name: "ジオグレイモン X",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A [DATA SQUAD] Digimon, play cost 3 — INSIDE the ≤5 play-or-use filter.
    static DS3: CardDef = CardDef {
        number: "T-DS3",
        name: "Squadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A [DATA SQUAD] Digimon, play cost 6 — OUTSIDE the filter (never offered).
    static DS6: CardDef = CardDef {
        number: "T-DS6",
        name: "Bigsquadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A non-trait cost-3 Digimon — never a candidate.
    static PLAIN3: CardDef = CardDef {
        number: "T-PL3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A colourless [DATA SQUAD] Option, use cost 4, [Main] draws 1 — the USE route probe
    // (colourless → no §4-22 requirement to satisfy).
    static DSOPT: CardDef = CardDef {
        number: "T-DSOPT",
        name: "Squad Option",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A storage Tamer that ALSO declares the A2 `UnderTamerTrashed` self-reactor (draw 1) —
    // proves the W6 cost trash runs through the op handler's event chain.
    static CANARY_TAMER: CardDef = CardDef {
        number: "T-CANT",
        name: "Canarytamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::UnderTamerTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A plain storage Tamer (no effects).
    static STORE: CardDef = CardDef {
        number: "T-STORE",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A generic Lv.6 host (no name match, no trait) for the inherited negative.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A "ShineGreymon"-NAMED Lv.6 host without the trait — the name branch of the guard.
    static SHINE_HOST: CardDef = CardDef {
        number: "T-SHN",
        name: "シャイングレイモン Alter",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An opponent Option that bounces 1 of the OTHER side's Digimon to hand (a leave by the
    // OPPONENT's effect — the inherited box has no "other than by your effects" carve-out,
    // but an opponent cause is the cleanest probe).
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(t),
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    static TFILL: CardDef = CardDef {
        number: "T-TFL",
        name: "Tamerfill",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn store_inst(iid: crate::Iid, card: &str, stored: usize) -> Instance {
        let mut t = inst(iid, &[card]);
        t.set_stored_facedown(vec!["T-FILL".into(); stored]);
        t
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &GEO,
            &DS4,
            &DS3,
            &DS6,
            &PLAIN3,
            &DSOPT,
            &CANARY_TAMER,
            &STORE,
            &HOST,
            &SHINE_HOST,
            &FOE,
            &BOUNCER,
            &TFILL,
            &FILL,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    fn dp(g: &Game, reg: &Registry, iid: crate::Iid) -> i32 {
        crate::effective_dp(g, reg, iid)
    }

    // The [GeoGreymon] name_exact line digivolves for 3 (the GREEN source matches no other
    // line); the box debuffs −5000, the ×2 trash pays across the store, and the picked
    // [DATA SQUAD] ≤5 Digimon is played FREE (the cost-6 / non-trait cards are not offered).
    #[test]
    fn geogreymon_line_costs_3_then_debuff_and_free_play() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GEO"]));
        g.players[0].battle.push(store_inst(2, "T-STORE", 2));
        g.players[0].hand = vec![
            "ST24-06".into(),
            "T-DS3".into(),
            "T-DS6".into(),
            "T-PL3".into(),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // The mandatory debuff pick (the lone opponent Digimon is a forced confirm).
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(DEBUFF_PICK.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        // The ×2 trash gate (the single stocked Tamer needs no pick), then STRAIGHT to the
        // play pick — : no redundant second "play a card?" gate.
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(TRASH_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2, 2])),
            StepResult::AwaitDecision
        );
        // Only the ≤5 [DATA SQUAD] card is a candidate.
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(options, &vec!["T-DS3".to_string()], "cost/trait filtered");
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the [GeoGreymon] exact-name line costs 3");
        assert_eq!(dp(c, &reg, 5), 9000 - 5000, "the −5000 landed");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "both stored cards were trashed"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.stack() == ["T-DS3"]),
            "the picked card was played without paying the cost"
        );
    }

    #[test]
    fn paid_cost_does_not_force_the_optional_play() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GEO"]));
        g.players[0].battle.push(store_inst(2, "T-STORE", 2));
        g.players[0].hand = vec!["ST24-06".into(), "T-DS3".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2, 2])),
            StepResult::AwaitDecision
        );
        assert_eq!(dp(e.game(), &reg, 5), 4000);
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stored_facedown()
                .is_empty()
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        assert!(e.committed().players[0].hand.iter().any(|c| c == "T-DS3"));
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == ["T-DS3"])
        );
        assert_eq!(
            e.committed().players[0]
                .trash
                .iter()
                .filter(|c| c.as_str() == "T-FILL")
                .count(),
            2
        );
        assert_eq!(dp(e.committed(), &reg, 5), 4000);
    }

    // The trait line: "GeoGreymon X" (name-CONTAINS but not exact) with the [DATA SQUAD]
    // trait digivolves for 3 via the Lv.4-trait line, NOT the name_exact line.
    #[test]
    fn trait_line_costs_3_for_a_non_exact_name() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DS4"]));
        g.players[0].hand = vec!["ST24-06".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        // No opponent Digimon (debuff skipped) and no stored cards (cost unpayable) → Idle.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 10 - 3, "the trait line costs 3");
    }

    // §15-14-1 — one OPT key across the three timings: the digivolve fires the box; the
    // SAME-turn attack must not fire it again.
    #[test]
    fn opt_spans_digivolve_and_attack() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GEO"]));
        g.players[0].hand = vec!["ST24-06".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        g.players[1].security = vec![SecCard::down("T-TFL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "no second debuff pick — the OPT key burned at the digivolve"
        );
        let c = e.committed();
        assert_eq!(dp(c, &reg, 5), 9000 - 5000, "debuffed once, not twice");
    }

    // §15-7-3 (M-B): the stores total only 1 < 2 → the trash gate is never offered even
    // with a playable candidate in hand.
    #[test]
    fn trash_gate_not_offered_below_two_stored() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GEO"]));
        g.players[0].battle.push(store_inst(2, "T-STORE", 1));
        g.players[0].hand = vec!["ST24-06".into(), "T-DS3".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::Idle,
            "debuff only — no gate with a 1-card store"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stored_facedown().len()),
            Some(1),
            "untouched"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DS3".to_string())
        );
    }

    // §15-7-5 (ruling 99): with 2 stored cards the trash gate is offered even when nothing in
    // hand can be played or used. Opting in really trashes both stored cards, the play/use half
    // finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_trash_gate_is_offered_without_a_play_or_use_candidate() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GEO"]));
        g.players[0].battle.push(store_inst(2, "T-STORE", 2));
        g.players[0].hand = vec!["ST24-06".into(), "T-DS6".into(), "T-PL3".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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
                    == Some(&TRASH_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::OptionalStep);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimonMulti { .. } => {
                    e.answer_choice(Answer::Iids(vec![2, 2]))
                }
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&TRASH_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::OptionalStep);
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stored_facedown().len()),
            Some(0),
            "the cost really was paid — both stored cards went"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DS6".to_string())
                && c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &"T-PL3".to_string()),
            "nothing was played or used"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // The USE route: a picked [DATA SQUAD] Option (use cost 4 ≤ 5) is USED for free — its
    // own [Main] runs (draw 1) and §9-1-5 trashes it; no memory is paid for the use.
    #[test]
    fn option_candidate_routes_to_a_free_use() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GEO"]));
        g.players[0].battle.push(store_inst(2, "T-STORE", 2));
        g.players[0].hand = vec!["ST24-06".into(), "T-DSOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2, 2])),
            StepResult::AwaitDecision
        ); // trash gate → play pick
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // the Option
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "only the digivolve line was paid");
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-DSOPT".to_string()),
            "§9-1-5: the used Option was trashed"
        );
        // §8-1-3 digivolve draw + the Option's own draw.
        assert_eq!(c.players[0].hand.len(), 2);
    }

    // the ×2 under-Tamer trash is ONE window (`ChooseDigimonMulti`) — every
    // stored-holding Tamer is an option (a board INSTANCE, so the player sees its stack /
    // location), selectable UP TO its stored count, so the SAME Tamer may pay both trashes.
    // Here both come from Tamer #2 (repeat the same Tamer).
    #[test]
    fn multi_tamer_trash_is_one_repeatable_window() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GEO"]));
        g.players[0].battle.push(store_inst(2, "T-STORE", 2));
        g.players[0].battle.push(store_inst(3, "T-TFL", 2));
        g.players[0].hand = vec!["ST24-06".into(), "T-DS3".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        ); // debuff
        // trash gate
        // ONE window listing both stored-holding Tamers, cap = each Tamer's stored count.
        match e.decision().expect("multiset pick").kind.selection_kind() {
            DecisionKind::ChooseDigimonMulti {
                options,
                count,
                caps,
            } => {
                assert_eq!(options, &vec![2, 3]);
                assert_eq!(*count, 2);
                assert_eq!(caps, &vec![2, 2]);
            }
            other => panic!("expected ChooseDigimonMulti, got {other:?}"),
        }
        // Both trashes from Tamer #2 (the same Tamer twice).
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2, 2])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // the un-gated play pick
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stored_facedown().len()),
            Some(0),
            "Tamer #2 paid BOTH trashes"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .map(|i| i.stored_facedown().len()),
            Some(2),
            "Tamer #3 untouched"
        );
    }

    // The FORCED distribution (2 Tamers × 1 stored each, ×2 trash) is the only legal multiset, so
    // it auto-resolves WITHOUT a pick — straight from the trash gate to the play pick.
    #[test]
    fn forced_two_tamer_trash_auto_resolves() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GEO"]));
        g.players[0].battle.push(store_inst(2, "T-STORE", 1));
        g.players[0].battle.push(store_inst(3, "T-TFL", 1));
        g.players[0].hand = vec!["ST24-06".into(), "T-DS3".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        ); // debuff
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2, 3])),
            StepResult::AwaitDecision
        ); // trash gate
        // No tamer pick (forced) — the next decision is already the un-gated play pick.
        assert!(
            matches!(
                e.decision().map(|d| d.kind.selection_kind()),
                Some(DecisionKind::ChooseCards { .. })
            ),
            "forced multiset skips the pick, straight to the play card"
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.iid == 2 || i.iid == 3)
                .all(|i| i.stored_facedown().is_empty()),
            "1 trashed from each Tamer"
        );
    }

    // W6: the inherited box prevents the host's leave by trashing 1 stored card — and the
    // cost runs through the op handler, so the paying Tamer's own `UnderTamerTrashed`
    // reactor fires (the canary draw). The host top carries the [DATA SQUAD] trait branch.
    #[test]
    fn inherited_prevents_leave_and_cost_feeds_the_reactor() {
        let reg = registry();
        let mut g = base_game();
        g.turn = 1; // p1's turn — p1's bounce effect
        g.memory = -3; // on p1's side (memory is +toward-p0), so p1's turn doesn't auto-end
        // Host stack: [RizeGreymon (digivolution card), DS4 top (has the trait)].
        g.players[0].battle.push(inst(1, &["ST24-06", "T-DS4"]));
        g.players[0].battle.push(store_inst(2, "T-CANT", 1));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options.len(), 1);
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host didn't leave (W6 paid)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "the stored card paid the cost"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string())
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the cost trash fired the Tamer's UnderTamerTrashed reactor (op-handler route)"
        );
    }

    // The guard's NAME branch: a [ShineGreymon]-named top without the trait still qualifies.
    #[test]
    fn inherited_guard_accepts_the_name_branch() {
        let reg = registry();
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["ST24-06", "T-SHN"]));
        g.players[0].battle.push(store_inst(2, "T-STORE", 1));
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options.len(), 1);
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1), "prevented");
    }

    // The guard negative: a host top with neither the name nor the trait → no offer, the
    // host IS bounced (even with a stored card available).
    #[test]
    fn inherited_guard_rejects_a_plain_host() {
        let reg = registry();
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["ST24-06", "T-HOST"]));
        g.players[0].battle.push(store_inst(2, "T-STORE", 1));
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options.len(), 1);
                    e.answer_choice(Answer::Iids(options))
                }
                other => panic!("no W6 prompt expected, got {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host left — the guard failed closed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stored_facedown().len()),
            Some(1),
            "nothing was paid"
        );
    }
}
