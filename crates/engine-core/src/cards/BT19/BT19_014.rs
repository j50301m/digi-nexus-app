//! BT19-014 Shoutmon EX6（シャウトモンEX6） — Digimon / Red,Yellow,Black / Lv.6 / DP 12000 / play cost 11 / Mega /
//!   Data / [Composite] [Xros Heart] [Blue Flare].
//! Digivolve: (none — a DigiXros card; no printed digivolve lines).
//! Effect: ＜Alliance＞ ＜Reboot＞ ＜Material Save 4＞
//!         [On Play] For each color in this Digimon's digivolution cards, all of your opponent's
//!           Digimon get -1000 DP for the turn. Then, you may play 1 [ShootingStarmon] from under your
//!           Tamers without paying the cost.
//!         [When Attacking] Delete 1 of your opponent's Digimon with as much or less DP as this
//!           Digimon.
//!         [Special Play Condition] DigiXros -2: [OmniShoutmon] × [ZeigGreymon] × [AtlurBallistamon] ×
//!           [JaegerDorulumon] × [RaptorSparrowmon]
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3061 — "as much or less DP as this Digimon" reads THIS Digimon's live DP (not a printed
//!        number), so it is NOT augmented by the X-Antibody "maximum" (N1) mechanic.
//!
//! - `[When Attacking]`: delete 1 opponent Digimon with effective DP ≤ THIS Digimon's effective DP
//!   (`ctx.dp(self)`); mandatory when a target exists. NO N1 cap-bonus (Q3061).
//!
//! References: Q2792, Q5293.

use crate::card_query::catalog::bt19_014 as query;
use crate::cards::prelude::*;

// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt19_014::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt19_014::MAT_SAVE_PROMPT;

use crate::decision::prompt::catalog::bt19_014::DELETE_PICK;
use crate::decision::prompt::catalog::bt19_014::PLAY_PICK;

fn material_save_4(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 4, &MAT_SAVE_GATE, &MAT_SAVE_PROMPT)
}

/// The count of DISTINCT colours among `iid`'s digivolution cards (the under-cards below the top).
fn distinct_under_colors(ctx: &Ctx, iid: Iid) -> i32 {
    let Some(inst) = ctx.game.instance(&iid) else {
        return 0;
    };
    let mut seen: Vec<Color> = Vec::new();
    for (_i, d) in inst.under_cards(ctx.registry) {
        for &col in d.printed_colors() {
            if !seen.contains(&col) {
                seen.push(col);
            }
        }
    }
    seen.len() as i32
}

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "For each color in this Digimon's digivolution cards, all of your opponent's Digimon get
    // -1000 DP for the turn." : an opponent-side timed AURA (Q5293/Q2792 family) — an
    // opponent Digimon entering later this turn is also covered; the colour count is snapshot
    // at resolution.
    let count = distinct_under_colors(ctx, me);
    if count == 0 {
        return then_may_play_shootingstarmon(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::AddTimedAura {
            suspended: None,
            recipient: None,
            controller: ctx.controller,
            dp: -1000 * count,
            keyword: None,
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Opponent,
            duration: Duration::ThisTurn,
            immunity: None,
        }],
        |ctx, _applied| then_may_play_shootingstarmon(ctx),
    ))
}

/// "Then, you may play 1 [ShootingStarmon] from under your Tamers without paying the cost." —
/// asked on the board the −DP left (§15-8-3-7).
fn then_may_play_shootingstarmon(ctx: &Ctx) -> RunResult {
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(ctx.controller) {
        let is_tamer =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !is_tamer {
            continue;
        }
        for (stack_idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            let ok = d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d);
            if ok {
                cands.push((inst.iid(), stack_idx, source_id.to_string()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Sequence(Vec::new()));
    }

    Ok(Outcome::Sequence(
        ctx.for_play(
            ctx.controller,
            CardZone::UnderTamer,
            ctx.choose_under_locations_prompt(
                &cands
                    .iter()
                    .map(|&(ref host, position, _)| (host.clone(), position))
                    .collect::<Vec<_>>(),
                (0, 1),
                &PLAY_PICK,
            ),
        )?
        .first()
        .map(|card| vec![Op::PlayUnderTamerCardAsDigimon { card: card.clone() }])
        .unwrap_or_default(),
    ))
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "with as much or less DP as this Digimon" — THIS Digimon's LIVE effective DP (Q3061: not a
    // printed cap → NOT augmented by the N1 DP-deletion-cap bonus).
    let cap = ctx.dp(&me);
    match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT19-014",
    name: "シャウトモンEX6",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    traits: &[
        crate::TypeTrait::COMPOSITE,
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::BLUE_FLARE,
    ],
    properties: &[
        Property::Alliance,
        Property::Reboot,
        Property::MaterialSave(4),
    ],
    // DigiXros -2: [OmniShoutmon] × [ZeigGreymon] × [AtlurBallistamon] × [JaegerDorulumon] ×
    // [RaptorSparrowmon].
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["オメガシャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ジークグレイモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["アトラーバリスタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["イェーガードルルモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ラプタースパロウモン"]),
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
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【アタック時】このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【攻击时】消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] For each color in this Digimon's digivolution cards, all of your opponent's Digimon get -1000 DP for the turn. Then, you may play 1 [ShootingStarmon] from under your Tamers without paying the cost.",
                "【登場時】このデジモンの進化元の色1色ごとに、ターン終了まで、相手のデジモン全てをDP-1000。その後、自分のテイマーの下から、「シューティングスターモン」1枚をコストを支払わずに登場できる。",
                "【登場時】此數碼寶貝的進化元每有1種顏色，在回合結束前，對方全數數碼寶貝的DP值-1000。之後，從我方馴獸師下面，1張「流星獸」不需耗費消耗值即可登場。",
                "【登场时】此数码宝贝的进化源中每有1种颜色，直到回合结束为止，对方所有数码宝贝的DP-1000。此后，可以从我方驯兽师的下方，不支付费用登场1张“流星兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 4＞",
                "≪マテリアルセーブ4≫",
                "《儲存資料4》",
                "《素材保存4》",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| material_save_4(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OMNI: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガシャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static ZEIG: CardDef = CardDef {
        number: "T-ZEIG",
        name: "ジークグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "工藤タイキ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // effect[0] WouldBeDeletedSelf (＜Material Save 4＞): save 4 matching DigiXros under-cards
    // under a Tamer when EX6 is deleted; the deletion still proceeds.
    #[test]
    fn material_save_4_saves_matching_under_cards() {
        let reg = Registry::new(vec![&CARD, &OMNI, &ZEIG, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 deletes p0's EX6
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-OMNI", "T-ZEIG", "BT19-014"]));
        g.players[0].battle.push(inst(2, &["T-TM"]));
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 3 });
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                // ＜Material Save＞ 4 → save both under-cards (offsets 0,1).
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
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
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "EX6 deleted"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-OMNI"),
            "OmniShoutmon saved under Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-ZEIG"),
            "ZeigGreymon saved under Tamer"
        );
    }

    #[test]
    fn prints_alliance_reboot_material_save() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT19-014"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "＜Alliance＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "＜Reboot＞"
        );
        assert!(
            CARD.properties
                .iter()
                .any(|p| matches!(p, Property::MaterialSave(4))),
            "＜Material Save 4＞ icon"
        );
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert_eq!(CARD.digixros[0].materials.len(), 5);
    }

    // [On Play] via DigiXros: EX6 over a RED + a YELLOW material = 2 distinct colours → opp -2000.
    #[test]
    fn on_play_reduces_opp_dp_per_distinct_under_colour() {
        let reg = Registry::new(vec![&CARD, &OMNI, &ZEIG, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 16;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-OMNI"])); // OmniShoutmon (red)
        g.players[0].battle.push(inst(2, &["T-ZEIG"])); // ZeigGreymon (yellow)
        g.players[0].hand = vec!["BT19-014".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"])); // opp DP 5000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // no ShootingStarmon under a Tamer → play gate skipped
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-014")),
            "EX6 DigiXrosed onto the field"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            3000,
            "opp -2000 for 2 distinct colours among EX6's digivolution cards (5000 → 3000)"
        );
        // Regression (Q5293/Q2792 family): the -2000 is an opponent-side AURA — an
        // opponent Digimon ENTERING LATER the same turn is also covered. Revert to the old
        // per-instance `Op::ModifyDp` snapshot loop → the later entrant escapes → this fails.
        let mut later = c.clone();
        later.players[1].battle.push(inst(30, &["T-OPP"])); // enters after the [On Play] resolved
        assert_eq!(
            crate::effective_dp(&later, &reg, 30),
            3000,
            "a later-entering opponent Digimon is covered by the turn aura (5000 − 2000)"
        );
    }

    // [When Attacking]: delete 1 opponent Digimon with DP ≤ EX6's DP (12000).
    #[test]
    fn when_attacking_deletes_le_self_dp() {
        let reg = Registry::new(vec![&CARD, &OPP, &FOE_SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-014"])); // EX6, no other friendly (Alliance auto-skips)
        g.players[1].battle.push(inst(20, &["T-OPP"])); // opp DP 5000 ≤ 12000 → eligible
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 20),
            "opp ≤ self-DP deleted on attack"
        );
    }

    // "Then, you may play 1 [ShootingStarmon]…" is asked on the board the −DP aura left.
    #[test]
    fn play_question_arrives_after_the_dp_aura() {
        static SSM: CardDef = CardDef {
            number: "T-SSM",
            name: "シューティングスターモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OMNI, &ZEIG, &OPP, &TAMER, &SSM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 16;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-OMNI"]));
        g.players[0].battle.push(inst(2, &["T-ZEIG"]));
        g.players[0].battle.push(inst(3, &["T-SSM", "T-TM"])); // ShootingStarmon under the Tamer
        g.players[0].hand = vec!["BT19-014".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut checked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. } if label.as_ref() == Some(&PLAY_PICK) => {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 20),
                        3000,
                        "the −2000 aura is on the board when the play question is asked"
                    );
                    checked = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(checked, "the play gate was asked");
        assert_eq!(r, StepResult::Idle);
    }
}
