//! EX6-031 Shakamon（シャカモン） — Digimon / Yellow / Lv.7 / DP 15000 / play cost 15 / Mega / Vaccine /
//!   [Tathāgata].
//! Digivolve: Yellow Lv.6: Cost 4.
//! Digivolve: [Special Digivolution Condition] [Digivolve] [Sanzomon]/[Gokuumon]/[Sagomon]/
//!   [Cho-Hakkaimon]: Cost 6.
//! [Effect]
//!   [On Play] [When Digivolving] All Digimon gain ＜Security A. -1＞ until the end of your opponent's
//!     turn.
//!   [All Turns] When this Digimon would be deleted or returned to the hand or deck, you may play 1
//!     [Sanzomon] and 1 [Gokuumon], [Sagomon] or [Cho-Hakkaimon] from its digivolution cards without
//!     paying the cost.
//!   [Your Turn] Change all of your Digimon's ＜Security A. -＞ to ＜Security A. +＞.
//!   [End of Opponent's Turn] [Once Per Turn] You may place 1 Digimon with ＜Security A.＞ on top of
//!     its owner's security stack.
//! [Special Play Condition] DigiXros -2: [Sanzomon]×[Gokuumon]×[Sagomon]×[Cho-Hakkaimon]
//! [Inherited] (none)
//! [Security] (none)
//! Q&A (Mar. 28, 2024):
//!
//! References: Q3751, Q3752, Q3753, Q3754.

use crate::card_query::catalog::ex6_031 as query;
use crate::cards::prelude::*;

/// A [Sanzomon] Digimon under-card.
fn is_sanzomon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_SANZOMON.matches(&d)
}

/// A [Gokuumon]/[Sagomon]/[Cho-Hakkaimon] Digimon under-card.
fn is_goku_sago_choha(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_GOKUUMON.matches(&d)
            || query::NAME_EXACT_SAGOMON.matches(&d)
            || query::NAME_EXACT_CHO_HAKKAIMON.matches(&d))
}
use crate::decision::prompt::catalog::ex6_031::GOKU_PICK;
use crate::decision::prompt::catalog::ex6_031::LEAVE_GATE;
use crate::decision::prompt::catalog::ex6_031::PLACE_GATE;
use crate::decision::prompt::catalog::ex6_031::PLACE_PICK;
use crate::decision::prompt::catalog::ex6_031::SANZO_PICK;

/// `[On Play]`/`[When Digivolving]`: all field Digimon gain ＜Security A. -1＞ (both sides).
fn mass_security_minus1(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::AddTimedAura {
            suspended: None,
            recipient: None,
            controller: ctx.controller,
            dp: 0,
            keyword: Some(Kw::SecurityAttack(-1)),
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            immunity: None,
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Own,
            duration: until_their_turn_end(ctx),
        },
        Op::AddTimedAura {
            suspended: None,
            recipient: None,
            controller: ctx.controller,
            dp: 0,
            keyword: Some(Kw::SecurityAttack(-1)),
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            immunity: None,
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Opponent,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

/// `[All Turns]` `When::WouldLeaveSelf`: on delete / return-to-hand/deck, optionally play 1 [Sanzomon]
/// + 1 [Gokuumon]/[Sagomon]/[Cho-Hakkaimon] under-card free.
fn would_leave_play_two(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, kind, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // 「消滅するときか、手札、デッキに戻るとき」— a move to the security stack is neither.
    if iid != me || !matches!(kind, LeaveKind::Deleted | LeaveKind::ReturnedToHandOrDeck) {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let sanzo: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| is_sanzomon(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    let goku: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| is_goku_sago_choha(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    // Q3751: either available role can be played when the other is absent.
    if sanzo.is_empty() && goku.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LEAVE_GATE, |ctx| {
        let mut idxs = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_groups_prompt(
                &me,
                &[(&SANZO_PICK, is_sanzomon), (&GOKU_PICK, is_goku_sago_choha)],
                &LEAVE_GATE,
            ),
        )?;
        if idxs.is_empty() {
            return Ok(Outcome::Nothing);
        }
        idxs.sort_unstable_by_key(|card| std::cmp::Reverse(card.position()));
        let ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
            sources: idxs
                .into_iter()
                .map(|card| PlaySource::Under { card })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops();
        Ok(Outcome::Sequence(ops))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[End of Opponent's Turn][Once Per Turn]`: optionally place 1 ＜Security A.＞ Digimon on top of its
/// owner's security stack.
fn end_of_opp_turn_place(ctx: &ActivationCtx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::any_digimon())
        .into_iter()
        .filter(|iid| ctx.game.has_security_attack(ctx.registry, iid))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &PLACE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
            iid: target,
            top: true, // "on TOP of its owner's security stack"
            face_up: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-031",
    name: "シャカモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Sanzomon]/[Gokuumon]/[Sagomon]/[Cho-Hakkaimon]:
        // Cost 6 — four bare-bracket name lines (each `name_exact`, no colour/level constraint).
        DigivolveReq {
            cost: 6,
            name_exact: Some("サンゾモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 6,
            name_exact: Some("ゴクウモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 6,
            name_exact: Some("サゴモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 6,
            name_exact: Some("チョ・ハッカイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::TATH_GATA],
    // DigiXros -2 from 4 DISTINCT-named materials: [Sanzomon]×[Gokuumon]×[Sagomon]×[Cho-Hakkaimon]
    // (EX3-014 distinct precedent). "A×B×C×D" = one slot per name, max 1 each, distinct_names.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            name: crate::NameRequirement::Exact(&[
                "サンゾモン",
                "ゴクウモン",
                "サゴモン",
                "チョ・ハッカイモン",
            ]),
            max: 4,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: true,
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
                "[On Play] [When Digivolving] All Digimon gain ＜Security A. -1＞ until the end of your opponent's turn.",
                "【登場時】【進化時】相手のターン終了まで、デジモン全てに≪Sアタック-1≫を与える。",
                "【登場時】【進化時】在對方回合結束前，造成全數數碼寶貝《S攻擊-1》。",
                "【登场时】【进化时】直到对方的回合结束为止，给与所有的数码宝贝《安防攻击-1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-5",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn] [Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] [Once Per Turn] You may place 1 Digimon with ＜Security A.＞ on top of its owner's security stack.",
                "【相手のターン終了時】[ターンに1回]≪Sアタック≫を持つデジモン1体を持ち主のセキュリティの上に置ける。",
                "【對方回合結束時】［每回合1次］可將1隻持有《S攻擊》的數碼寶貝放置在其持有者的安全區上面。",
                "【对方的回合结束时】[每回合1次]可以将1只拥有《安防攻击》效果的数码宝贝置于其持有者的安防区最上方。",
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
                "[All Turns] When this Digimon would be deleted or returned to the hand or deck, you may play 1 [Sanzomon] and 1 [Gokuumon], [Sagomon] or [Cho-Hakkaimon] from its digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンが消滅するときか、手札、デッキに戻るとき、このデジモンの進化元の「サンゾモン」1枚と「ゴクウモン」/「サゴモン」/「チョ・ハッカイモン」1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將消滅時，或即將放回手牌、卡組時，此數碼寶貝的進化元中1張「三藏獸」和1張「孫悟空獸」/「沙悟獸」/「豬八戒獸」不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要被消灭时，或将要放回到手牌、卡组中时，可以从此数码宝贝的进化源中不支付费用登场1张“三藏兽”和1张“悟空兽”/“沙悟兽”/“猪八戒兽”。",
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
                run: |ctx| mass_security_minus1(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mass_security_minus1(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_play_two(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_opp_turn_place(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::FlipNegativeSecurityAttack],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SANZOMON: CardDef = CardDef {
        number: "T-SANZO",
        name: "サンゾモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GOKUUMON: CardDef = CardDef {
        number: "T-GOKU",
        name: "ゴクウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SAGOMON: CardDef = CardDef {
        number: "T-SAGO",
        name: "サゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static CHOHAKKAI: CardDef = CardDef {
        number: "T-CHOHA",
        name: "チョ・ハッカイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Digimon with a printed ＜Security A. +1＞ icon (the [End of Opponent's Turn] place target).
    static SEC_ATTACKER: CardDef = CardDef {
        number: "T-SECA",
        name: "SecAmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::SecurityAttack(1)],
        ..CardDef::EMPTY
    };
    static SEC_MINUS2: CardDef = CardDef {
        number: "T-SECM2",
        name: "MinusSecAmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::SecurityAttack(-2)],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Its security effect removes the live transform source after the first real check.
    static SECURITY_DELETE_SOURCE: CardDef = CardDef {
        number: "T-SEC-DELETE-SHAKA",
        name: "Remove シャカモン",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 15;
        g.next_iid = 60;
        g
    }

    fn security_attack_instances(game: &Game, registry: &Registry, iid: crate::Iid) -> Vec<i32> {
        crate::state::effective_security_attack_instances_at(
            game,
            registry,
            iid,
            crate::ReadBudget::FULL,
        )
    }

    #[test]
    fn your_turn_flips_each_live_negative_security_attack_instance() {
        let reg = Registry::new(vec![&CARD, &SEC_MINUS2, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX6-031"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-SECM2"]).with_buffs(vec![
                Buff::rule(
                    BuffKind::Keyword(Kw::SecurityAttack(-1)),
                    crate::DurationData::Permanent,
                ),
                Buff::rule(
                    BuffKind::Keyword(Kw::SecurityAttack(-1)),
                    crate::DurationData::Permanent,
                ),
                Buff::rule(
                    BuffKind::Keyword(Kw::SecurityAttack(1)),
                    crate::DurationData::Permanent,
                ),
            ]));
        g.players[1].battle.push(inst(6, &["T-SECM2"]));
        assert_eq!(
            security_attack_instances(&g, &reg, 2),
            vec![2, 1, 1, 1],
            "printed and granted negatives flip separately"
        );
        assert_eq!(
            crate::state::security_attack_check_count(crate::Board::full(&g, g.turn), &reg, 2),
            6,
            "the same instances drive the actual Security Attack count"
        );
        assert!(crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)));
        assert!(!crate::has_keyword(
            &g,
            &reg,
            2,
            Property::SecurityAttack(-1)
        ));
        assert!(crate::has_security_attack(&g, &reg, 2));
        assert_eq!(
            security_attack_instances(&g, &reg, 6),
            vec![-2],
            "the Your Turn marker never reaches the opponent"
        );

        g.players[0].battle.push(inst(3, &["EX6-031"]));
        assert_eq!(
            security_attack_instances(&g, &reg, 2),
            vec![2, 1, 1, 1],
            "two sources do not flip twice"
        );
        g.turn = 1;
        assert_eq!(
            security_attack_instances(&g, &reg, 2),
            vec![-2, -1, -1, 1],
            "opponent turn restores live signs"
        );
        g.turn = 0;
        g.players[0]
            .battle
            .retain(|inst| inst.iid != 1 && inst.iid != 3);
        assert_eq!(
            security_attack_instances(&g, &reg, 2),
            vec![-2, -1, -1, 1],
            "source leaving removes the transform"
        );
        g.players[0].battle.push(inst(4, &["EX6-031"]));
        assert_eq!(
            security_attack_instances(&g, &reg, 2),
            vec![2, 1, 1, 1],
            "restored source applies live again"
        );
        g.players[0].battle.push(inst(5, &["T-SECM2"]));
        assert_eq!(
            security_attack_instances(&g, &reg, 5),
            vec![2],
            "a later recipient is transformed by the same live marker"
        );
    }

    #[test]
    fn security_attack_transform_drives_live_engine_checks_after_restore() {
        let reg = Registry::new(vec![&CARD, &SEC_MINUS2, &FILL, &SECURITY_DELETE_SOURCE]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX6-031"]));
        g.players[0].battle.push(inst(2, &["T-SECM2"]));
        // Security is popped from the tail. The first checked Option deletes Shakamon, so the
        // live count becomes zero before a second check; this is not an entry-count snapshot.
        g.players[1].security = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-SEC-DELETE-SHAKA".into(),
        ];
        let mut e = Engine::restore(Engine::new(g, &reg).snapshot(), &reg);
        let result = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        assert!(
            result != StepResult::AwaitDecision,
            "unexpected attack decision: {:?}",
            e.decision()
        );
        assert_eq!(result, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the first checked card removed the live transform source"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the restored Engine performed exactly one check before the source loss changed count"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the checker remained live; stopping came from the re-read count"
        );
    }

    // DigiXros -2 from 4 distinct-named materials → base 15 − 2×4 = 7 paid. Then the [On Play] grants
    // every field Digimon ＜Security A. -1＞.
    #[test]
    fn digixros_four_distinct_then_mass_secminus1() {
        let reg = Registry::new(vec![
            &CARD, &SANZOMON, &GOKUUMON, &SAGOMON, &CHOHAKKAI, &OPP,
        ]);
        let mut g = base();
        g.players[0].hand = vec![
            "EX6-031".into(),
            "T-SANZO".into(),
            "T-GOKU".into(),
            "T-SAGO".into(),
            "T-CHOHA".into(),
        ];
        g.players[1].battle.push(inst(20, &["T-OPP"])); // an opponent Digimon (grant target)
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Hand(2),
                crate::XrosMaterialData::Hand(3),
                crate::XrosMaterialData::Hand(4),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints.complete_order(selected, &[]).unwrap();
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let shaka = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX6-031"))
            .expect("Shakamon on the field");
        assert_eq!(shaka.stack().len(), 5, "4 materials placed under Shakamon");
        assert_eq!(
            before - c.memory,
            7,
            "DigiXros -2 × 4 materials: 15 − 8 = 7 paid"
        );
        // The mass grant: the opponent Digimon (and Shakamon) carry ＜Security A. -1＞.
        assert!(
            crate::has_keyword(c, &reg, 20, Property::SecurityAttack(-1)),
            "opp got ＜Security A. -1＞"
        );
    }

    // effect[1] `[When Digivolving]`: the same mass ＜Security A. -1＞ body off the DIGIVOLVE entry —
    // the DigiXros test above enters through `[On Play]` (effect[0]) only. The [Sanzomon] Special
    // Digivolution Condition line (cost 6) is the sole matching line for a Lv.5 [Sanzomon] source.
    #[test]
    fn when_digivolving_grants_mass_security_minus1() {
        let reg = Registry::new(vec![&CARD, &SANZOMON, &OPP, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SANZO"])); // the [Sanzomon] digivolve source
        g.players[0].hand = vec!["EX6-031".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // for the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[], // the mass grant asks nothing
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().cloned()),
            Some("EX6-031".to_string()),
            "Shakamon digivolved onto the [Sanzomon]"
        );
        assert!(
            crate::has_keyword(c, &reg, 20, Property::SecurityAttack(-1)),
            "the opponent's Digimon got ＜Security A. -1＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "Shakamon's own granted negative instance transforms to ＜Security A. +1＞ on your turn"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::SecurityAttack(-1)),
            "the transform changes Shakamon's negative instance without changing the opponent's grant"
        );
        assert_eq!(
            before - c.memory,
            6,
            "the [Sanzomon] Special Digivolution Condition line costs 6"
        );
    }

    // DigiXros distinct_names: two same-named materials are rejected (a no-op) → no Shakamon.
    #[test]
    fn digixros_rejects_duplicate_names() {
        static SANZO2: CardDef = CardDef {
            number: "T-SANZO2",
            name: "サンゾモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SANZOMON, &SANZO2]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-031".into(), "T-SANZO".into(), "T-SANZO2".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Hand(2),
            ], // same NAME "Sanzomon"
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "duplicate-named materials → illegal DigiXros no-op"
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-031")),
            "no Shakamon (distinct_names violated)"
        );
        assert_eq!(c.memory, before, "no cost paid");
    }

    // A helper card whose [Main] deletes iid 1 (drives the WouldLeave on Shakamon).
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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

    // [All Turns] would-leave: a deleted Shakamon plays 1 [Sanzomon] + 1 [Gokuumon] under-card free.
    #[test]
    fn would_leave_plays_sanzo_and_goku_free() {
        let reg = Registry::new(vec![&CARD, &SANZOMON, &GOKUUMON, &OPP, &DEL]);
        let mut g = base();
        g.turn = 1; // opponent's turn (p1 acts)
        g.next_iid = 100;
        // Shakamon over a [Sanzomon] + a [Gokuumon] under-card (stack bottom→top).
        g.players[0]
            .battle
            .push(inst(1, &["T-SANZO", "T-GOKU", "EX6-031"]));
        g.players[1].battle.push(inst(20, &["T-DEL"])); // p1 helper that deletes Shakamon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().expect("selection").kind,
                    );
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Shakamon is gone; a [Sanzomon] and a [Gokuumon] were played back to p0's field.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shakamon left the field"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SANZO")),
            "the [Sanzomon] under-card was played free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GOKU")),
            "the [Gokuumon] under-card was played free"
        );
    }

    // The rescue reads the printed leave kinds: a move to the security stack is not a deletion
    // or a return to hand/deck, so the digivolution cards stay put.
    #[test]
    fn would_leave_to_security_does_not_play_the_under_cards() {
        static TO_SEC: CardDef = CardDef {
            number: "T-TOSEC",
            name: "Securitymon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => crate::OutcomeData::Sequence(vec![
                                    crate::OpData::FieldToSecurity {
                                        iid: ctx.game.test_reference(iid),
                                        top: true,
                                        face_up: false,
                                    },
                                ]),
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SANZOMON, &GOKUUMON, &OPP, &TO_SEC]);
        let mut g = base();
        g.turn = 1;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(inst(1, &["T-SANZO", "T-GOKU", "EX6-031"]));
        g.players[1].battle.push(inst(20, &["T-TOSEC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut asked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                asked = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    asked = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert!(!asked, "no rescue offer on a move to the security stack");
        let c = e.committed();
        assert!(
            c.players[0].battle.is_empty(),
            "Shakamon and its stack left the field"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the whole stack went to p0's security"
        );
    }

    // [End of Opponent's Turn]: place a ＜Security A.＞ Digimon on top of its owner's security stack.
    #[test]
    fn end_of_opp_turn_places_security_attacker() {
        let reg = Registry::new(vec![&CARD, &SEC_ATTACKER, &FILL]);
        let mut g = base();
        g.turn = 1; // opponent's turn → EndOfOpponentTurn fires for p0 (Shakamon's controller)
        g.phase = Phase::Main;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX6-031"])); // Shakamon (the reactor)
        g.players[0].battle.push(inst(2, &["T-SECA"])); // a ＜Security A. +1＞ Digimon (place target)
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        // p1 ends its turn (AdvancePhase out of Main triggers EndOfTurn/EndOfOpponentTurn).
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&2),
                        "the ＜Security A.＞ Digimon is a place target"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the ＜Security A.＞ Digimon left the field"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "…placed on top of its owner's (p0) security"
        );
    }

    #[test]
    fn would_leave_can_play_the_only_available_role() {
        for seat in [0, 1] {
            let sanzo = &crate::cards::card_ex6_025::CARD;
            let goku = &crate::cards::card_ex6_023::CARD;
            let reg = Registry::new(vec![&CARD, &DEL, sanzo, goku]);
            for rescued in [sanzo.number, goku.number] {
                let mut g = Game::new();
                g.turn = 1;
                g.phase = Phase::Main;
                g.turn_count = 4;
                g.memory = 5;
                g.next_iid = 100;
                g.players[0].battle.push(inst(1, &[rescued, CARD.number]));
                g.players[1].battle.push(inst(20, &["T-DEL"]));
                let mut e =
                    Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
                crate::cards::common::act_scripted_with_placement_order(
                    &mut e,
                    Action::ActivateMain { iid: 20 },
                    &[Answer::Indices(vec![0]), Answer::Iids(vec![])],
                );
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .all(|i| i.iid != 1)
                );
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .filter(|i| i.stack_top().map(String::as_str) == Some(rescued))
                        .count(),
                    1
                );
            }
        }
    }
}
