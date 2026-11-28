//! BT21-044 RizeGreymon（ライズグレイモン） — Digimon / Yellow·Red / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Cyborg].
//! Digivolve: Yellow·Red Lv.4: Cost 4. [Special Digivolution Condition] [Digivolve] [GeoGreymon]: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] For the turn, 1 of your [Marcus Damon]s is also treated as a 3000 DP
//!     Digimon, can't digivolve, and gains ＜Rush＞ and ＜Alliance＞. Then, 1 of your Digimon may attack.
//!   [All Turns] [Once Per Turn] When any of your yellow or red Tamers are deleted, you may place 1
//!     [Marcus Damon] from your trash as the top security card.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any of your yellow or red Tamers are deleted, you may place 1
//!     [Marcus Damon] from your trash as the top security card.
//! [Security] (none)
//! Q&A: Q4545/4546 — the treated Marcus is BOTH a Digimon and a Tamer. Q4549/4550 — the "then" attack
//!   MAY use that Marcus (it gains ＜Rush＞, so it can attack the turn it was treated) and may decline.
//!   Q4551 — the [All Turns] box ALSO triggers when a Marcus-treated-as-Digimon (still a Tamer) is
//!   deleted.

use crate::card_query::catalog::bt21_044 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_044::MARCUS_PICK;

use crate::decision::prompt::catalog::bt21_044::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt21_044::PLACE_GATE;

/// The controller's battle-area face-up [Marcus Damon] Tamers.
fn marcus_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_tamer() && d.matches_name(&query::PRINTED_1))
        })
        .map(|i| i.iid())
        .collect()
}

fn treat_marcus_then_attack(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your [Marcus Damon]s is also treated as …" — forced pick when present.
    let marcus = marcus_tamers(ctx);
    if !marcus.is_empty()
        && let Some(m) = ctx
            .pick_from_iids_prompt(marcus, 1, 1, &MARCUS_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::TreatTamerAsDigimon {
            iid: m.clone(),
            dp: 3000,
            duration: Duration::ThisTurn,
        });
        ops.push(Op::GrantKeyword {
            targets: vec![m.clone()],
            keyword: Kw::Rush,
            duration: Duration::ThisTurn,
        });
        ops.push(Op::GrantKeyword {
            targets: vec![m],
            keyword: Kw::Alliance,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| attack(ctx)))
    }
}

fn attack(ctx: &Ctx) -> RunResult {
    let attackers = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Any))
        .collect::<Vec<_>>();
    if attackers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker,
        end_of_turn: false,
        suspend: true,
        digimon_only: false,
    }]))
}

/// `[All Turns][OPT]` `When::OnAnyDeletion`: when a friendly yellow/red Tamer is deleted, you may place
/// 1 [Marcus Damon] from your trash as the top security card.
fn on_yr_tamer_deleted(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.as_ref().is_some_and(|f| {
                f.is_tamer && (f.colors.contains(&Color::Red) || f.colors.contains(&Color::Yellow))
            })
    }) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // A [Marcus Damon] in the trash to place as the top security card.
    let Some(_) = ctx.game.trash(p).iter().position(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::PRINTED_1.matches(&d))
    }) else {
        return Ok(Outcome::Nothing);
    };
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let Some(&trash_index) = ctx
            .pick_zone_cards_prompt(
                p,
                CardZone::Trash,
                CardFilter::any().matches_name(&query::PRINTED_1),
                1,
                1,
                &PLACE_GATE,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
            player: p,
            index: trash_index,
            top: true,
            face_up: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-044",
    name: "ライズグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed Yellow/Red Lv.4 cost 4 = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [GeoGreymon]: Cost 3.
        DigivolveReq {
            name_exact: Some("ジオグレイモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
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
                "[On Play] [When Digivolving] For the turn, 1 of your [Marcus Damon]s is also treated as a 3000 DP Digimon, can't digivolve, and gains ＜Rush＞ and ＜Alliance＞. Then, 1 of your Digimon may attack.",
                "【登場時】【進化時】ターン終了まで、自分の「大門大」1体はデジモン・DP3000としても扱い、進化できず、≪速攻≫と≪連携≫を得る。その後、自分のデジモン1体でアタックできる。",
                "【登場時】【進化時】在回合結束前，我方1隻「大門大」可視為數碼寶貝・DP3000，無法進化，獲得《速攻》和《聯手》。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【登场时】【进化时】直到回合结束为止，我方场上的1张“大门大”也视为数码宝贝·DP3000，且无法进化，并获得《速攻》和《联协》效果。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your yellow or red Tamers are deleted, you may place 1 [Marcus Damon] from your trash as the top security card.",
                "【お互いのターン】[ターンに1回]黄/赤の自分のテイマーが消滅したとき、自分のトラッシュから、「大門大」1枚をセキュリティの上に置ける。",
                "【雙方回合】［每回合1次］我方黃色/紅色馴獸師消滅時，從我方廢卡區中，可將1張「大門大」放置在我方安全區上面。",
                "【双方的回合】[每回合1次]当我方的黄色/红色驯兽师被消灭时，可以从我方的废弃区中，将1张“大门大”置于安防区最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your yellow or red Tamers are deleted, you may place 1 [Marcus Damon] from your trash as the top security card.",
                "【お互いのターン】[ターンに1回]黄/赤の自分のテイマーが消滅したとき、自分のトラッシュから、「大門大」1枚をセキュリティの上に置ける。",
                "【雙方回合】［每回合1次］我方黃色/紅色馴獸師消滅時，從我方廢卡區中，可將1張「大門大」放置在我方安全區上面。",
                "【双方的回合】[每回合1次]当我方的黄色/红色驯兽师被消灭时，可以从我方的废弃区中，将1张“大门大”置于安防区最上方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| treat_marcus_then_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| treat_marcus_then_attack(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_yr_tamer_deleted(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_yr_tamer_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MARCUS: CardDef = CardDef {
        number: "T-MAR",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GEO: CardDef = CardDef {
        number: "T-GEO",
        name: "ジオグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: treat a Marcus Damon as a 3000-DP ＜Rush＞＜Alliance＞ Digimon that can't digivolve.
    #[test]
    fn on_play_treats_marcus_as_digimon() {
        let reg = Registry::new(vec![&CARD, &MARCUS, &GEO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-MAR"], false)); // a Marcus Damon Tamer
        g.players[0].hand = vec!["BT21-044".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // the Marcus
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the "then" attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000,
            "Marcus treated as a 3000-DP Digimon"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Rush),
            "Marcus gains ＜Rush＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Alliance),
            "Marcus gains ＜Alliance＞"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::Digivolve)),
            "treated Marcus can't digivolve"
        );
    }

    // [When Digivolving]: treat a Marcus Damon as a 3000-DP ＜Rush＞＜Alliance＞ Digimon (separate
    // effect slot from [On Play]'s identical body).
    #[test]
    fn when_digivolving_treats_marcus_as_digimon() {
        static SRC4: CardDef = CardDef {
            number: "T-S4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MARCUS, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"], false));
        g.players[0].battle.push(inst(2, &["T-MAR"], false)); // a Marcus Damon Tamer
        g.players[0].hand = vec!["BT21-044".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // the Marcus
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the "then" attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000,
            "Marcus treated as a 3000-DP Digimon on digivolve"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Rush),
            "Marcus gains ＜Rush＞"
        );
    }

    // inherited [All Turns][OPT]: a buried RizeGreymon's own box (effect[3], the Inherited copy) also
    // fires when a friendly yellow/red Tamer is deleted.
    #[test]
    fn inherited_yr_tamer_deleted_places_marcus_from_trash() {
        static SACK_INH: CardDef = CardDef {
            number: "T-SAKI",
            name: "SackmonI",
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
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(3),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static YRT_INH: CardDef = CardDef {
            number: "T-YRTI",
            name: "YushimaI",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        static CARRIER44: CardDef = CardDef {
            number: "T-CAR44",
            name: "Carrier44mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MARCUS, &SACK_INH, &YRT_INH, &CARRIER44]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // RizeGreymon buried under a carrier — its Inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT21-044", "T-CAR44"], false));
        g.players[0].battle.push(inst(3, &["T-YRTI"], false)); // the yellow Tamer to delete
        g.players[0].battle.push(inst(4, &["T-SAKI"], false));
        g.players[0].trash = vec!["T-MAR".into()]; // a Marcus in the trash to place
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 4 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 1, .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "a [Marcus Damon] was placed as the top security card (inherited box)"
        );
    }

    // [All Turns][OPT]: when a friendly yellow/red Tamer is deleted, place a [Marcus Damon] from trash
    // as the top security card.
    #[test]
    fn yr_tamer_deleted_places_marcus_from_trash() {
        // A helper whose [Main] deletes a chosen own Tamer at iid 2 (fires OnAnyDeletion board-wide).
        static SACK: CardDef = CardDef {
            number: "T-SAK",
            name: "Sackmon",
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
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // A plain yellow Tamer (NOT a Marcus) to delete — so the only [Marcus Damon] in the trash is
        // the pre-placed one (a deleted Marcus would itself land in trash and skew the count).
        static YRT: CardDef = CardDef {
            number: "T-YRT",
            name: "Yushima",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MARCUS, &SACK, &YRT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // RizeGreymon on field (its [All Turns] live) + a yellow Tamer to delete + a sacker.
        g.players[0].battle.push(inst(1, &["BT21-044"], false));
        g.players[0].battle.push(inst(2, &["T-YRT"], false));
        g.players[0].battle.push(inst(3, &["T-SAK"], false));
        g.players[0].trash = vec!["T-MAR".into()]; // a Marcus in the trash to place
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 1, .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "a [Marcus Damon] was placed as the top security card"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-MAR"),
            "the Marcus left the trash"
        );
    }
    #[test]
    fn attack_uses_actual_treatment_after_memory_crosses_zero() {
        static FOE: CardDef = CardDef {
            number: "T-FOE44",
            name: "Foe",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MARCUS, &GEO, &FOE]);
        for with_marcus in [false, true] {
            for accept in [false, true] {
                let mut g = Game::new();
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = 2;
                g.next_iid = 30;
                let ally = if with_marcus {
                    inst(2, &["T-MAR"], false).with_entered_turn(5)
                } else {
                    inst(2, &["T-GEO"], false)
                };
                g.players[0].battle.push(ally);
                g.players[0].hand = vec!["BT21-044".into()];
                g.players[1].battle.push(inst(10, &["T-FOE44"], true));
                g.players[1].deck = vec!["T-FOE44".into(); 2];
                let mut e = Engine::new(g, &reg);
                let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
                let mut saw_gate = false;
                for _ in 0..30 {
                    if r != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap().clone();
                    r = match d.kind.selection_kind().clone() {
                        DecisionKind::ChooseDigimon { .. }
                            if d.prompt.label.as_ref() == Some(&ATTACKER_PICK) =>
                        {
                            saw_gate = true;
                            assert_eq!(e.game().memory, -5);
                            if with_marcus {
                                assert_eq!(crate::effective_dp(e.game(), &reg, 2), 3000);
                                assert!(crate::has_keyword(e.game(), &reg, 2, Property::Rush));
                                assert!(crate::has_keyword(e.game(), &reg, 2, Property::Alliance));
                            }
                            e = Engine::restore(e.snapshot(), &reg);
                            e.answer_choice(Answer::Iids(if accept { vec![2] } else { vec![] }))
                        }
                        DecisionKind::ChooseDigimon {
                            options,
                            min: 0,
                            max: 1,
                            ..
                        } => {
                            assert!(with_marcus && accept);
                            assert_eq!(options, vec![30], "Alliance chooses another ally");
                            e.answer_choice(Answer::Iids(vec![]))
                        }
                        DecisionKind::ChooseDigimon { options, .. } => {
                            assert!(options.contains(&2));
                            e.answer_choice(Answer::Iids(vec![2]))
                        }
                        DecisionKind::ChooseMode { target_iids, .. } => {
                            let idx = target_iids.iter().position(|iid| *iid == Some(10)).unwrap();
                            e.answer_choice(Answer::Number(idx as i32))
                        }
                        DecisionKind::YesNo | DecisionKind::Confirm => {
                            e.answer_choice(Answer::Bool(false))
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        other => panic!("unexpected {other:?}"),
                    };
                }
                assert!(saw_gate);
                assert_eq!(r, StepResult::Idle);
                assert_eq!(
                    e.committed().players[1].battle.iter().any(|i| i.iid == 10),
                    !accept
                );
                assert_eq!(
                    e.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap()
                        .suspended,
                    accept
                );
            }
        }
    }
}
