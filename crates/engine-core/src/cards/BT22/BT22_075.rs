//! BT22-075 Fakemon（フェイクモン） — Digimon / Purple·Green / Lv.5 / DP 8000 / play 8 / Ult./Appmon / Tool /
//!   [Camouflage].
//! Digivolve: 紫緑 Lv.4から4; 全 超から4 (rainbow circle; no color restriction).
//! [Effect]
//!   [Special Digivolution Condition] [App Fusion] [Roamon] & [Effecmon]: Cost 0 (If 2 such cards are
//!     linked together, stack the link card on top and digivolve.)
//!   ＜Retaliation＞
//!   [On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your trash or this
//!     Digimon's digivolution cards to this Digimon without paying the cost.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area, you may play 1 of this
//!     Digimon's link cards without paying the cost.
//!   [Link DP] +4000 DP
//!   [Link Condition] ＜Link＞ [Appmon] trait: Cost 3
//!   [Link Effect] ＜Scapegoat＞ (When this Digimon would be deleted other than by your effects, by
//!     deleting 1 of your other Digimon, it isn't deleted.)
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4938 — the `[On Play]`/`[When Digivolving]` link can only target a card that HAS ＜Link＞ (the
//!   §10-1 [Link Condition] is validated — a non-＜Link＞ card is not a candidate).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_075::LINK_GATE;
use crate::decision::prompt::catalog::bt22_075::LINK_PICK;
use crate::decision::prompt::catalog::bt22_075::PLAY_LINK_GATE;
use crate::decision::prompt::catalog::bt22_075::PLAY_LINK_PICK;

/// `[On Play]/[When Digivolving]`: optionally link 1 Lv≤4 Digimon card from the TRASH or this Digimon's
/// digivolution cards to SELF for free (§10-1 [Link Condition] still validated — Q4938).
fn link_le4_from_trash_free(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };

    let accept = |c: &CardId| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
        }) && ctx.link_condition_ok(c, ctx.controller, &host) // Q4938: must carry ＜Link＞
    };
    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.trash(ctx.controller).iter().enumerate() {
            if accept(c) {
                cands.push((LinkCandidate::Trash(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&host) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if accept(c) {
                cands.push((LinkCandidate::OwnStack(si), c.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        let Some((_, source)) = ctx
            .choose_link_sources_prompt(ctx.self_iid.clone(), &requests, (1, 1), &LINK_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
            host,
            source,
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// N6 `[All Turns][Once Per Turn]` `When::WouldLeaveSelf`: you MAY play 1 of this Digimon's link cards
/// for free as it leaves.
fn would_leave_play_link(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // (slot, face): `Op::PlayLinkCardAsDigimon` addresses a link SLOT, so the slot travels with the
    // label instead of being re-derived from the pick's position in the candidate list.
    //
    // EVERY link card is a candidate, deliberately — no `is_digimon` pre-filter (owner ruling
    // 2026-08-23 ㉞): "play 1 of this Digimon's link cards" names them all, and the Play procedure
    // decides legality. Becoming a link card does not turn an Option into a Digimon card, so an
    // Option link card is offered and then refused; `Op::PlayLinkCardAsDigimon` records a
    // `NotEligible` refusal and reports `Failed` so that refusal is visible rather than silent.
    // (A hard type filter would also be wrong for DUAL cards, which count as whichever side they
    // currently are.)
    let links: Vec<(usize, CardId)> = inst
        .link_ids()
        .iter()
        .enumerate()
        .filter(|(_, id)| ctx.registry.get(id).is_some())
        .map(|(li, id)| (li, id.to_string()))
        .collect();
    if links.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_LINK_GATE, |ctx| {
        let pos = if links.len() == 1 {
            0
        } else {
            match ctx
                .for_play(
                    ctx.controller,
                    CardZone::Under,
                    ctx.pick_from_cards_prompt(
                        links.iter().map(|(_, c)| c.clone()).collect(),
                        1,
                        1,
                        &PLAY_LINK_PICK,
                    ),
                )?
                .first()
            {
                Some(&i) => i,
                None => return Ok(Outcome::Nothing),
            }
        };
        let Some(link_index) = links.get(pos).map(|(li, _)| *li) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayLinkCardAsDigimon {
            host: me,
            link_index,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "BT22-075",
    name: "フェイクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 超, cost 4. Form is a trait.
        DigivolveReq {
            traits: &["超"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CAMOUFLAGE],
    attribute: Attribute::Tool,
    form: Form::AppUltimate,
    // §8-4: "[Roamon] & [Effecmon]: Cost 0" — the 2 ordered link-card/source pairs.
    app_fusion: &[
        AppFusionReq {
            link_card: "ロアモン",
            from_name: "エフェクモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "エフェクモン",
            from_name: "ロアモン",
            cost: 0,
        },
    ],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 4000,
    properties: &[Property::Retaliation],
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
                "[On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【登場時】【進化時】自分のトラッシュかこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。",
                "【登場時】【進化時】從我方廢卡區中或從此數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【登场时】【进化时】可以从我方废弃区中或此数码宝贝的进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接。",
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
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, you may play 1 of this Digimon's link cards without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルエリアを離れるとき、このデジモンのリンクカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，1張此數碼寶貝的連線卡片不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，可以不支付费用登场1张此数码宝贝的链接卡牌。",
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
                run: |ctx| link_le4_from_trash_free(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_le4_from_trash_free(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_leave_play_link(ctx),
            },
        ),
    ],
    // [Link Effect] ＜Scapegoat＞ — granted to the HOST while Fakemon is a link card (ActiveAt::Link).
    persistent: &[Persistent {
        active_at: ActiveAt::Link,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Scapegoat)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ＜Link＞-having Lv.3 Digimon — a valid link candidate and a valid link card to play back.
    static LK3: CardDef = CardDef {
        number: "T-LK3",
        name: "Link3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn link_choices_warn_only_for_the_card_that_cannot_enter() {
        static OPT: CardDef = CardDef {
            number: "T-OPTION-LINK",
            card_type: CardType::Option,
            ..CardDef::EMPTY
        };
        static DEL: CardDef = CardDef {
            number: "T-LINK-DEL",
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
            name: "Deleter",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LK3, &OPT, &DEL]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LINK-DEL"], &[]));
        g.players[1]
            .battle
            .push(inst(2, &["BT22-075"], &["T-OPTION-LINK", "T-LK3"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        if matches!(e.decision().unwrap().kind, DecisionKind::YesNo) {
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
        }
        assert!(
            matches!(
                e.decision().unwrap().kind.selection_kind(),
                DecisionKind::ChooseCards { .. }
            ),
            "{:?}",
            e.decision()
        );
        let warnings = e.probe_choice_warnings();
        assert!(
            warnings.iter().any(|w| w.option == Some(0)
                && w.kind == WarningKind::NoEffect(NoEffectReason::ResolvesToNothing)),
            "{warnings:?}"
        );
        assert!(
            !warnings
                .iter()
                .any(|w| w.option == Some(1) && matches!(w.kind, WarningKind::NoEffect(_))),
            "{warnings:?}"
        );
        let mut other = Engine::restore(e.snapshot(), &reg);
        assert_eq!(other.probe_choice_warnings(), warnings);
        assert_eq!(
            other.answer_choice(Answer::Indices(vec![1])),
            StepResult::Idle
        );
        assert!(
            other.committed().players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == "T-LK3"))
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert!(e.committed().players[1].battle.is_empty());
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 2);
        assert!(CARD.app_fusion.iter().all(|r| r.cost == 0));
        assert!(CARD.properties.contains(&Property::Retaliation));
        assert_eq!(CARD.link.as_ref().map(|l| l.cost), Some(3));
        assert_eq!(CARD.link_dp, 4000);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
    }

    // [On Play]: link a ≤Lv.4 ＜Link＞ Digimon from the TRASH to Fakemon for free.
    #[test]
    fn on_play_links_le4_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &LK3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-075".into()];
        g.players[0].trash = vec!["T-LK3".into()]; // a ＜Link＞-having Lv.3 in the trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let fake = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT22-075"))
            .expect("Fakemon on field");
        assert!(
            fake.links().iter().any(|l| l == "T-LK3"),
            "the trash Lv.3 ＜Link＞ card linked for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-LK3"),
            "the linked card left the trash"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Fakemon also links a ≤Lv.4 ＜Link＞
    // Digimon from the trash for free.
    #[test]
    fn when_digivolving_links_le4_from_trash_free() {
        static SRC: CardDef = CardDef {
            number: "T-SRC",
            name: "Srcmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &LK3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"], &[]));
        g.players[0].hand = vec!["BT22-075".into()];
        g.players[0].trash = vec!["T-LK3".into()]; // a ＜Link＞-having Lv.3 in the trash
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let fake = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Fakemon on field");
        assert!(
            fake.links().iter().any(|l| l == "T-LK3"),
            "the trash Lv.3 ＜Link＞ card linked for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-LK3"),
            "the linked card left the trash"
        );
    }

    // [Link Effect] ＜Scapegoat＞: a host carrying a Fakemon link card reports ＜Scapegoat＞ (folds through
    // the single `has_keyword` link-effect scan).
    #[test]
    fn link_effect_grants_host_scapegoat() {
        let reg = Registry::new(vec![&CARD, &LK3]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // A host with a Fakemon link card; and an unlinked twin without one.
        g.players[0].battle.push(inst(1, &["T-LK3"], &["BT22-075"]));
        g.players[0].battle.push(inst(2, &["T-LK3"], &[]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Scapegoat,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Scapegoat),
            "the host with a Fakemon link card gains ＜Scapegoat＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Scapegoat),
            "the unlinked twin does not"
        );
    }

    // N6 [All Turns]: when Fakemon would leave, it may play 1 of its link cards for free.
    #[test]
    fn would_leave_plays_link_card_free() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LK3, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        // p0 has a deleter; p1's Fakemon carries a link card and is about to be deleted.
        g.players[0].battle.push(inst(1, &["T-DEL"], &[]));
        g.players[1].battle.push(inst(2, &["BT22-075"], &["T-LK3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // delete Fakemon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the link card as it leaves
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "Fakemon still left (N6 is non-preventing)"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LK3")),
            "the link card entered play as a Digimon"
        );
    }

    /// `Op::PlayLinkCardAsDigimon` addresses a link SLOT. `link_cards` skips a slot the
    /// registry cannot read, so a candidate's POSITION in the label list is not its slot — with an
    /// unreadable card in slot 0 the single readable candidate is slot 1, and the "only one
    /// candidate → index 0" shortcut would play the unreadable card instead.
    #[test]
    fn the_played_link_is_addressed_by_its_slot_not_by_its_pick_position() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LK3, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-DEL"], &[]));
        // Link slot 0 is a card no registry knows; slot 1 is the real one.
        g.players[1]
            .battle
            .push(inst(2, &["BT22-075"], &["T-NOPE", "T-LK3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LK3")),
            "the READABLE link card (slot 1) is the one that entered play"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NOPE")),
            "slot 0 was never a candidate, so it was never played"
        );
    }

    /// All link cards are candidates under the adopted ruling. The play
    /// procedure refuses an Option link card and records that refusal.
    ///
    /// What this does NOT yet buy, measured at this very window: `probe_choice_warnings` still
    /// returns only `SourceLeaves` for both options, never `NoEffect` — its `NoEffect` branch is
    /// gated on an option carrying an iid, and `ChooseCards` options carry none. The refusal is
    /// recorded; this card choice does not provide a per-candidate refusal hint.
    ///
    /// Revert proof: put `crate::OpReportData::Took` back in the `ops.rs` arm and drop the
    /// `refuse(.., NotEligible)` → the refusal assertion is red.
    #[test]
    fn an_option_link_card_is_offered_but_refuses_instead_of_claiming_it_played() {
        static OPT_LINK: CardDef = CardDef {
            number: "T-OPTL",
            name: "Optionmon",
            card_type: CardType::Option,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LK3, &OPT_LINK, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-DEL"], &[]));
        // Two link cards, so the pick window really opens; slot 0 is the Option.
        g.players[1]
            .battle
            .push(inst(2, &["BT22-075"], &["T-OPTL", "T-LK3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        let mut offered: Vec<Vec<String>> = Vec::new();
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    offered.push(options.clone());
                    e.answer_choice(Answer::Indices(vec![0])) // pick the OPTION link card
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            offered,
            vec![vec!["T-OPTL".to_string(), "T-LK3".to_string()]],
            "㉞: the candidate list is NOT pre-filtered by card type"
        );
        assert!(
            e.refusals()
                .iter()
                .any(|rf| rf.iid == Some(2) && rf.reason == FailReason::NotEligible),
            "the op admits it did not play the Option link card, got {:?}",
            e.refusals()
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .chain(c.players[1].battle.iter())
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OPTL")),
            "and it really did not enter the battle area as a Digimon"
        );
    }
}
