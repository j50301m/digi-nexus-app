//! EX11-046 Galacticmon.
//! digimon; black; play cost 14; level 6; DP 14000.
//! Traits: Unknown, LIBERATOR.
//! Form: Mega. Attribute: Unknown.
//! Digivolve:
//! black Lv.5: Cost 6.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] [Snatchmon]: Cost 9/[Galacticmon]: Cost 5
//! [On Play] [When Digivolving] Choose 1 of your opponent's highest play cost Digimon and delete all of their other Digimon. Then, if this Digimon has 4 or more [Vemmon] in its digivolution cards, until your opponent's turn ends, it gains ＜Blocker＞ and isn't affected by their effects.[End of Opponent's Turn] This Digimon may digivolve into [Galacticmon] in the hand or trash, ignoring digivolution requirements and without paying the cost.
//! [Special Play Condition] Assembly -6: 8 cards w/[Vemmon] in text
//! Inherited:
//! None.
//! Security:
//! None.

use crate::card_query::catalog::ex11_046 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_046::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex11_046::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex11_046::KEEP_PICK;

/// A [Galacticmon]-name Digimon card (the [End of Opponent's Turn] digivolve target).
fn is_galacticmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_GALACTICMON.matches(&d)
}

/// An Assembly slot / count material: any card with [Vemmon] in its text.
fn vemmon_text_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex11_046::TEXT_VEMMON.matches(&d)
}

/// Count cards NAMED [Vemmon] in `host`'s digivolution cards (strictly below the active top).
/// §2-3-1-2: the bracket stands alone in 「「ベムモン」が4枚以上あるなら」, so this is the card's
/// name — a card that merely mentions [Vemmon] in its text does not count.
fn vemmon_under_count(ctx: &Ctx, host: Iid) -> usize {
    ctx.game.instance(&host).map_or(0, |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| query::NAME_EXACT_VEMMON.matches(d))
            .count()
    })
}

/// `[On Play][When Digivolving]`: choose 1 of the opponent's highest PRINTED-play-cost Digimon to keep,
/// delete every OTHER opponent Digimon; then if ≥4 [Vemmon] under self, gain ＜Blocker＞ + immunity.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    let me = ctx.self_iid.clone();
    let all_opp = ctx.all_digimons(Filter::opponent_digimon());
    // Pick 1 of the highest-cost opponent Digimon to KEEP (forced when unique, labeled on a tie).
    // Q5895/Q6025 + ruling 56: a Digimon with NO play cost is not in the comparison at all, so it is
    // never the kept "highest" and is deleted as an "other" — the `filter_map` IS that rule.
    let max_cost = CardNumber::highest(
        all_opp
            .iter()
            .map(|i| ctx.game.effective_play_cost(ctx.registry, i)),
    );
    let kept: Option<Iid> = if max_cost.exists() {
        let tied: Vec<Iid> = all_opp
            .iter()
            .filter(|&i| ctx.game.effective_play_cost(ctx.registry, i) == max_cost)
            .cloned()
            .collect();
        match tied.as_slice() {
            [only] => Some(only.clone()),
            _ => ctx
                .pick_from_iids_prompt(tied, 1, 1, &KEEP_PICK)?
                .into_iter()
                .next(),
        }
    } else {
        None // no opponent Digimon has a printed play cost → keep none, delete all (Q5895)
    };
    // Delete every opponent Digimon EXCEPT the kept one.
    let mut batch_targets = Vec::new();
    for iid in &all_opp {
        if Some(iid.clone()) != kept {
            batch_targets.push(iid.clone());
        }
    }
    ops.extend(
        Simultaneous::Delete {
            targets: batch_targets,
        }
        .into_ops(),
    );
    if ops.is_empty() {
        return fresh_vemmon_buffs(ctx, me);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        fresh_vemmon_buffs(ctx, me)
    }))
}

fn fresh_vemmon_buffs(ctx: &Ctx, me: Option<Iid>) -> RunResult {
    let mut ops = Vec::new();
    if let Some(me) = me
        && vemmon_under_count(ctx, me.clone()) >= 4
    {
        let dur = until_their_turn_end(ctx);
        ops.push(Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Blocker,
            duration: dur.clone(),
        });
        ops.push(Op::GrantImmunity {
            targets: vec![me],
            immunity: Immunity::OpponentAllEffects,
            duration: dur,
        });
    }
    Ok(ops_or_nothing(ops))
}

/// `[End of Opponent's Turn]`: THIS Digimon may digivolve into a [Galacticmon] in the hand or trash,
/// ignoring reqs, free.
fn eot_self_digivolve_into_galacticmon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    #[derive(Clone, Copy)]
    enum Src {
        Hand(usize),
        Trash(usize),
    }
    let mut labels: Vec<(Src, CardId)> = Vec::new();
    for (i, card) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(card).is_some_and(is_galacticmon) {
            labels.push((Src::Hand(i), card.clone()));
        }
    }
    for (i, card) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(card).is_some_and(is_galacticmon) {
            labels.push((Src::Trash(i), card.clone()));
        }
    }
    if labels.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let chosen = if labels.len() == 1 {
            0
        } else {
            let opts: Vec<CardId> = labels.iter().map(|(_, c)| c.clone()).collect();
            let zones: Vec<CardZone> = labels
                .iter()
                .map(|(s, _)| match s {
                    Src::Hand(_) => CardZone::Hand,
                    Src::Trash(_) => CardZone::Trash,
                })
                .collect();
            match ctx
                .pick_from_cards_zoned_prompt(opts, zones, 1, 1, &DIGIVOLVE_PICK)?
                .first()
            {
                Some(&j) => j,
                None => return Ok(Outcome::Nothing),
            }
        };
        let Some(&(src, _)) = labels.get(chosen) else {
            return Ok(Outcome::Nothing);
        };
        // "ignoring digivolution requirements and without paying the cost" — the A7 fixed-cost-0 ignore-reqs
        // digivolve, source = self.
        Ok(Outcome::Sequence(vec![match src {
            Src::Hand(hand_index) => Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: me,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::ex11_046::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            Src::Trash(trash_index) => Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target: me,
                trash_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::ex11_046::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-046",
    name: "ラグナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Snatchmon]: Cost 9.
        DigivolveReq {
            name_exact: Some("スナッチモン"),
            cost: 9,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Galacticmon]: Cost 5.
        DigivolveReq {
            name_exact: Some("ラグナモン"),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNKNOWN, crate::TypeTrait::LIBERATOR],
    // [Special Play Condition] Assembly -6: 8 cards w/[Vemmon] in text.
    assembly: Some(AssemblyReq {
        discount: 6,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: vemmon_text_card,
            count: 8,
        }]),
        distinct_names: false,
    }),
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
                "[On Play] [When Digivolving] Choose 1 of your opponent's highest play cost Digimon and delete all of their other Digimon. Then, if this Digimon has 4 or more [Vemmon] in its digivolution cards, until your opponent's turn ends, it gains ＜Blocker＞ and isn't affected by their effects.",
                "【登場時】【進化時】最も登場コストの高い相手のデジモン1体を選び、選んだデジモン以外の相手のデジモン全てを消滅させる。その後、このデジモンの進化元に「ベムモン」が4枚以上あるなら、相手のターン終了まで、このデジモンは≪ブロッカー≫を得て、相手の効果を受けない。",
                "【登場時】【進化時】選擇對方1隻登場消耗值最高的數碼寶貝，除了選擇的數碼寶貝以外，消滅對方全數數碼寶貝。之後，若此數碼寶貝的進化元中有「異眼獸」4張以上，在對方回合結束前，此數碼寶貝獲得《格擋》、不受對方的效果影響。",
                "【登场时】【进化时】选择对方1只登场费用最高的数码宝贝，并消灭对方被选中数码宝贝以外的所有数码宝贝。此后，若此数码宝贝的进化源中有4张或更多“贝姆兽”，则直到对方的回合结束为止，此数码宝贝获得《阻挡者》效果，且不受到对方的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent's Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent's Turn] This Digimon may digivolve into [Galacticmon] in the hand or trash, ignoring digivolution requirements and without paying the cost.",
                "【相手のターン終了時】このデジモンを手札/トラッシュの「ラグナモン」に進化条件を無視してコストを支払わずに進化できる。",
                "【對方回合結束時】此數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌/廢卡區中的「末日浩劫獸」。",
                "【对方的回合结束时】可以将此数码宝贝无视进化条件且不支付费用进化成手牌/废弃区中的“诸神黄昏兽”。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| eot_self_digivolve_into_galacticmon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEM: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A real Snatchmon number so `has_vemmon_in_text` (which keys off `def.number`, not the fixture
    // name — "スナッチモン" does not literally contain "Vemmon") sees it as a [Vemmon]-text Assembly
    // material. BT18-065 is an enumerated member of `has_vemmon_in_text`.
    static SNATCH: CardDef = CardDef {
        number: "BT18-065",
        name: "スナッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_HI: CardDef = CardDef {
        number: "T-HI",
        name: "Himon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A cost-less opponent Digimon (a token — printed play_cost None → never the kept "highest").
    static OPP_TOKEN: CardDef = CardDef {
        number: "T-TOK",
        name: "Tokmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    // A [Galacticmon]-name Digimon (the [EoOppT] self-digivolve target), whose Black Lv.5 line would
    // normally require a Lv.5 source — but this digivolve IGNORES reqs.
    static GALAC2: CardDef = CardDef {
        number: "T-GAL2",
        name: "ラグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_and_assembly_lines() {
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "Black Lv.5 + [Snatchmon] + [Galacticmon] SDC lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name_exact == Some("スナッチモン") && d.cost == 9)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name_exact == Some("ラグナモン") && d.cost == 5)
        );
        let asm = CARD.assembly.as_ref().expect("assembly");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 6);
        assert_eq!(slots[0].count, 8);
        assert!(
            (slots[0].is)(LiveCard::loose(&SNATCH)),
            "[Snatchmon] is a [Vemmon]-text Assembly material"
        );
    }

    // A plain Black Lv.5 body — matches only the printed line (cost 6), so no line choice.
    static BLACK5: CardDef = CardDef {
        number: "T-B5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // [On Play] (effect index 0) end-to-end: the highest-play-cost opponent Digimon is unique, so it
    // is kept without a pick and every other opponent Digimon dies. A freshly played Galacticmon has
    // no digivolution cards, so the ≥4 [Vemmon] rider stays off.
    #[test]
    fn on_play_end_to_end_keeps_highest_and_deletes_the_rest() {
        let reg = Registry::new(vec![&CARD, &VEM, &OPP_HI, &OPP_MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 14;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX11-046".into()];
        g.players[1].battle.push(inst(10, &["T-HI"])); // cost 11 — the unique highest, kept
        g.players[1].battle.push(inst(11, &["T-MID"])); // cost 5 — deleted
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-11 opponent was the one kept"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "every OTHER opponent Digimon was deleted"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX11-046"))
            .expect("Galacticmon entered play");
        assert!(
            !crate::has_keyword(c, &reg, me.iid, Property::Blocker),
            "no digivolution cards → fewer than 4 [Vemmon] → no ＜Blocker＞"
        );
        assert_eq!(c.memory, 0, "the printed play cost 14 was paid");
    }

    // [When Digivolving] (effect index 1) end-to-end: same body, and here the stack really does carry
    // 4 [Vemmon], so the rider grants ＜Blocker＞.
    #[test]
    fn when_digivolving_end_to_end_grants_blocker_off_four_vemmon() {
        let reg = Registry::new(vec![&CARD, &VEM, &BLACK5, &OPP_HI, &OPP_MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 12;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-VEM", "T-VEM", "T-VEM", "T-VEM", "T-B5"]));
        g.players[0].hand = vec!["EX11-046".into()];
        g.players[0].deck = vec!["T-B5".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-HI"])); // cost 11 — kept
        g.players[1].battle.push(inst(11, &["T-MID"])); // cost 5 — deleted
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
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-11 opponent was kept"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 opponent was deleted"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "4 [Vemmon] digivolution cards → ＜Blocker＞"
        );
        assert_eq!(c.memory, 12 - 6, "the Black Lv.5 line cost 6");
    }

    // [When Digivolving]: keep the highest-cost opponent, delete all others; with ≥4 [Vemmon] under,
    // gain ＜Blocker＞ + OpponentAllEffects immunity.
    #[test]
    fn keeps_highest_deletes_others_and_grants_when_four_vemmon() {
        let reg = Registry::new(vec![&CARD, &VEM, &SNATCH, &OPP_HI, &OPP_MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.next_iid = 40;
        // Galacticmon with 4 [Vemmon] under it + a [Snatchmon] base (the SDC source, cost 9).
        g.players[0]
            .battle
            .push(inst(1, &["T-VEM", "T-VEM", "T-VEM", "T-VEM", "EX11-046"]));
        g.players[1].battle.push(inst(10, &["T-HI"])); // cost 11 (kept)
        g.players[1].battle.push(inst(11, &["T-MID"])); // cost 5 (deleted)
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-046".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &[],
            0,
        );
        match on_play_or_digivolving(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, then } => {
                assert!(
                    ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets }) if targets.contains(&ctx.game.test_reference(11)))),
                    "deletes the cost-5"
                );
                assert!(
                    !ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets }) if targets.contains(&ctx.game.test_reference(10)))),
                    "keeps the cost-11"
                );
                let tail = then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
                )
                .expect("no pause");
                assert!(
                    matches!(tail, crate::OutcomeData::Sequence(ref tail) if tail.iter().any(|o| matches!(
                        o,
                        crate::OpData::GrantKeyword {
                            keyword: Kw::Blocker,
                            ..
                        }
                    ))),
                    "≥4 [Vemmon] → gains ＜Blocker＞"
                );
                assert!(
                    matches!(tail, crate::OutcomeData::Sequence(ref tail) if tail.iter().any(|o| matches!(
                        o,
                        crate::OpData::GrantImmunity {
                            immunity: Immunity::OpponentAllEffects,
                            ..
                        }
                    ))),
                    "≥4 [Vemmon] → isn't affected by opponent effects"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Q5895: all opponent Digimon have NO play cost → none is chooseable → ALL are deleted.
    #[test]
    fn all_costless_opponents_are_all_deleted() {
        let reg = Registry::new(vec![&CARD, &OPP_TOKEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-046"]));
        g.players[1].battle.push(inst(10, &["T-TOK"]));
        g.players[1].battle.push(inst(11, &["T-TOK"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-046".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &[],
            0,
        );
        match on_play_or_digivolving(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, .. } => {
                assert!(ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets }) if targets.contains(&ctx.game.test_reference(10)))));
                assert!(ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets }) if targets.contains(&ctx.game.test_reference(11)))));
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Fewer than 4 [Vemmon] under → keep-highest/delete-others still runs, but NO grant.
    #[test]
    fn under_four_vemmon_no_grant() {
        let reg = Registry::new(vec![&CARD, &VEM, &OPP_HI]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-VEM", "T-VEM", "EX11-046"])); // only 2 [Vemmon]
        g.players[1].battle.push(inst(10, &["T-HI"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-046".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &[],
            0,
        );
        match on_play_or_digivolving(&ctx).expect("no pause") {
            crate::OutcomeData::Nothing => {
                // Only iid 10 exists and it is the kept highest → no deletes, and <4 Vemmon → no grant.
                // Only iid 10 is kept and fewer than four Vemmon grant nothing.
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    // §2-3-1-2: 「進化元に「ベムモン」が4枚以上」 counts cards NAMED [Vemmon]. A [Snatchmon] is a
    // [Vemmon]-TEXT card (the Assembly line's reading) and must not fill one of the four.
    #[test]
    fn a_vemmon_text_card_does_not_count_as_a_vemmon() {
        fn blocker(under: &[&str]) -> bool {
            let reg = Registry::new(vec![&CARD, &VEM, &SNATCH, &BLACK5, &OPP_HI, &OPP_MID]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 10;
            g.memory = 12;
            g.next_iid = 40;
            let mut stack: Vec<&str> = under.to_vec();
            stack.push("T-B5");
            g.players[0].battle.push(inst(1, &stack));
            g.players[0].hand = vec!["EX11-046".into()];
            g.players[0].deck = vec!["T-B5".into(); 3];
            g.players[1].battle.push(inst(10, &["T-HI"]));
            g.players[1].battle.push(inst(11, &["T-MID"]));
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
            crate::has_keyword(e.committed(), &reg, 1, Property::Blocker)
        }
        assert!(
            !blocker(&["T-VEM", "T-VEM", "T-VEM", "BT18-065"]),
            "3 [Vemmon] and 1 [Vemmon]-text card is not 4 [Vemmon]"
        );
        assert!(
            blocker(&["T-VEM", "T-VEM", "T-VEM", "T-VEM"]),
            "4 cards named [Vemmon] → ＜Blocker＞"
        );
    }

    // [End of Opponent's Turn]: self digivolves into a [Galacticmon] in hand, ignoring reqs, free.
    #[test]
    fn eot_self_digivolves_into_galacticmon_from_hand() {
        let reg = Registry::new(vec![&CARD, &GALAC2, &VEM]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → p0's [End of Opponent's Turn]
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-046"])); // Galacticmon on field (source = self)
        g.players[0].hand = vec!["T-GAL2".into()]; // a [Galacticmon] to digivolve into
        g.players[0].deck = vec!["T-VEM".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
            .expect("still on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-GAL2"),
            "self digivolved into [Galacticmon] from hand (ignoring reqs, free)"
        );
    }
}
