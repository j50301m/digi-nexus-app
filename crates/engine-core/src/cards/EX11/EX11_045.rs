//! EX11-045 Metatromon.
//! digimon; black; play cost 12; level 6; DP 12000.
//! Traits: Machine, LIBERATOR.
//! Form: Mega. Attribute: Vaccine.
//! Digivolve:
//! black Lv.5: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Maquinamon] in text: Cost 3
//! ＜Blocker＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, 1 of their Digimon or Tamers can't digivolve until their turn ends.[End of Your Turn] [Once Per Turn] 1 of your other Digimon may digivolve into a green Digimon card with [Maquinamon] in its text in the hand without paying the cost.
//! [Special Play Condition] Assembly -5: 5 black Digimon cards w/[Maquinamon] in text
//! Inherited:
//! [All Turns] [Once Per Turn] When effects add to this Digimon's digivolution cards, delete 1 of your opponent's Digimon with the lowest play cost.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_045::CANT_DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex11_045::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex11_045::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex11_045::INHERITED_DELETE_PICK;
use crate::decision::prompt::catalog::ex11_045::SOURCE_PICK;
use crate::decision::prompt::catalog::ex11_045::TARGET_PICK;

/// Assembly slot predicate: a black Digimon card with [Maquinamon] in its text.
fn black_maquinamon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Black)
        && crate::card_query::catalog::ex11_045::TEXT_MAQUINAMON.matches(&d)
}

/// A GREEN [Maquinamon]-text Digimon card (the [End of Your Turn] digivolve target).
fn green_maquinamon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Green)
        && crate::card_query::catalog::ex11_045::TEXT_MAQUINAMON.matches(&d)
}

/// The opponent's own battle-area Digimon/Tamer iids (the can't-digivolve pool — Digimon OR Tamer).
fn opp_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[On Play][When Digivolving][When Attacking][Once Per Turn]`: ＜De-Digivolve 2＞ 1 opponent Digimon,
/// then 1 of their Digimon/Tamer can't digivolve until their turn ends (a SEPARATE pick).
fn dedigivolve_then_lock(ctx: &Ctx) -> RunResult {
    // The [When Attacking] arm is subject-keyed; gate defensively on the attacker being self.
    if let Event::Attacking { iid, .. } = ctx.event.clone()
        && ctx.self_iid.clone() != Some(iid)
    {
        return Ok(Outcome::Nothing);
    }
    let mut ops: Vec<Op> = Vec::new();
    // "＜De-Digivolve 2＞ 1 of your opponent's Digimon" (mandatory if a target exists).
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 2,
        });
    }
    // "Then, 1 of their Digimon or Tamers can't digivolve until their turn ends." (a SEPARATE pick).
    let pool = opp_digimon_or_tamer(ctx);
    if !pool.is_empty() {
        let dur = until_their_turn_end(ctx);
        if let Some(iid) = ctx
            .pick_from_iids_prompt(pool, 1, 1, &CANT_DIGIVOLVE_PICK)?
            .first()
            .cloned()
        {
            ops.push(Op::Restrict {
                iid,
                restriction: Restriction::Digivolve,
                duration: dur,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

/// `[End of Your Turn][Once Per Turn]`: 1 of your OTHER Digimon may digivolve into a green
/// [Maquinamon]-text Digimon card in hand without paying the cost (the line cost is fully waived).
fn end_of_turn_free_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "1 of your OTHER Digimon" — sources exclude Metatromon itself, each with the hand slots it
    // could digivolve into.
    let per_source: Vec<(Iid, Vec<usize>)> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me)))
        .into_iter()
        .map(|s| {
            let slots = ctx.effect_digivolve_candidates(
                &s,
                CardZone::Hand,
                &crate::effect_evolution::catalog::ex11_045::RESPECT.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| green_maquinamon_digimon(d),
            );
            (s, slots)
        })
        .collect();
    let mut hand_cands: Vec<usize> = per_source
        .iter()
        .flat_map(|(_, slots)| slots.iter().copied())
        .collect();
    hand_cands.sort_unstable();
    hand_cands.dedup();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let pairs: Vec<_> = per_source
            .iter()
            .flat_map(|(source, slots)| slots.iter().map(move |&index| (index, source.clone())))
            .collect();
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &TARGET_PICK,
            &SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: source,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::ex11_045::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[All Turns][Once Per Turn]` `When::WhenUnderPlaced` (self-keyed): when effects add to this
/// Digimon's dv cards, delete 1 of the opponent's LOWEST play cost Digimon.
fn inherited_under_placed_delete_lowest(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The host-keyed `Event::UnderPlaced { host }` must be THIS carrier (Q5894: never a link — the
    // engine only emits this on a §8-1-2-7 placement).
    let Event::UnderPlaced { host, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if host != me {
        return Ok(Outcome::Nothing);
    }
    common::delete_one_lowest_opponent(
        ctx,
        |ctx, i| ctx.game.effective_play_cost(ctx.registry, &i),
        &INHERITED_DELETE_PICK,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX11-045",
    name: "メタトロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Maquinamon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            in_text: Some(TextToken::Maquinamon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Blocker],
    // [Special Play Condition] Assembly -5: 5 black Digimon cards w/[Maquinamon] in text.
    assembly: Some(AssemblyReq {
        discount: 5,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: black_maquinamon_digimon,
            count: 5,
        }]),
        distinct_names: false,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, 1 of their Digimon or Tamers can't digivolve until their turn ends.",
                "【登場時】【進化時】【アタック時】[ターンに1回]相手のデジモン1体を≪退化2≫。その後、相手のターン終了まで、相手のデジモン/テイマー1体は進化できない。",
                "【登場時】【進化時】【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化2》。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法進化。",
                "【登场时】【进化时】【攻击时】[每回合1次]将对方的1只数码宝贝《退化2》。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法进化。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your other Digimon may digivolve into a green Digimon card with [Maquinamon] in its text in the hand without paying the cost.",
                "【自分のターン終了時】[ターンに1回]他の自分のデジモン1体を手札の「マキナモン」の記述がある緑のデジモンカードにコストを支払わずに進化できる。",
                "【我方回合結束時】［每回合1次］我方1隻其他的數碼寶貝不需耗費消耗值即可進化成手牌中有記載「瑪奇納獸」綠色的數碼寶貝卡。",
                "【我方的回合结束时】[每回合1次]可以不支付费用将我方另1只数码宝贝进化成手牌中记述有“玛机那兽”的绿色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects add to this Digimon's digivolution cards, delete 1 of your opponent's Digimon with the lowest play cost.",
                "【お互いのターン】［ターンに1回］このデジモンの進化元が効果で増えたとき、最も登場コストの低い相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］此數碼寶貝的進化元因效果而增加時，消滅對方1隻登場消耗值最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，消灭对方1只登场费用最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        // [On Play][When Digivolving][When Attacking][Once Per Turn] — ONE box, one OPT key.
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| dedigivolve_then_lock(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_free_digivolve(ctx),
            },
        ),
        // [Inherited] [All Turns][Once Per Turn] — the when-under-placed delete-lowest reactor.
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_under_placed_delete_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black [Maquinamon]-text Digimon (an Assembly material — uses EX11-027's number so
    // `has_maquinamon_in_text` matches it by name too).
    static BMAQ: CardDef = CardDef {
        number: "EX11-027",
        name: "マキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // A green [Maquinamon]-text Lv.6 Digimon (the [End of Your Turn] digivolve target); its Green Lv.5
    // digivolve line accepts a green Lv.5 source.
    static GMAQ: CardDef = CardDef {
        number: "EX11-073",
        name: "エクスマキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // A green Lv.5 base (a valid digivolve source for GMAQ).
    static G5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An over-stacked opponent Digimon (the ＜De-Digivolve 2＞ target).
    static OPP_BASE: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_LO: CardDef = CardDef {
        number: "T-LO",
        name: "Lomon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(
            CARD.digivolve[1].in_text,
            Some(TextToken::Maquinamon),
            "SDC in-text condition"
        );
        let asm = CARD.assembly.as_ref().expect("assembly");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 5);
        assert_eq!(slots[0].count, 5);
        assert!(
            (slots[0].is)(LiveCard::loose(&BMAQ)),
            "black [Maquinamon]-text Digimon is an Assembly material"
        );
        assert!(!asm.distinct_names, "5 cards, not 5 distinct names");
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::WhenUnderPlaced && e.active_at == ActiveAt::Inherited)
        );
    }

    // [On Play]: ＜De-Digivolve 2＞ the over-stacked opponent Digimon, then 1 of their Digimon can't
    // digivolve until their turn ends.
    #[test]
    fn on_play_dedigivolves_then_locks_digivolve() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_TOP]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-045".into()];
        // An over-stacked opponent Digimon (3 cards → ＜De-Digivolve 2＞ trims it) + a second opponent.
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP3", "T-OPPT", "T-OPPT"]));
        g.players[1].battle.push(inst(11, &["T-OPP3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // ＜De-Digivolve 2＞ trimmed iid 10 down to its Lv.3 base.
        let opp10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("iid 10 alive");
        assert_eq!(
            opp10.stack(),
            vec!["T-OPP3".to_string()],
            "＜De-Digivolve 2＞ peeled 2 cards"
        );
        // iid 10 was also chosen for the can't-digivolve lock (first ChooseDigimon after the De-Digivolve
        // pick — the answer loop chose iid 10 for both picks here).
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Digivolve)),
            "an opponent Digimon can't digivolve"
        );
    }

    // [End of Your Turn]: 1 of your other Digimon digivolves into a green [Maquinamon]-text card in hand
    // for free.
    #[test]
    fn end_of_turn_digivolves_other_into_green_maquinamon_free() {
        let reg = Registry::new(vec![&CARD, &GMAQ, &G5]);
        let mut g = base();
        g.memory = 0; // free digivolve — no memory needed
        g.players[0].battle.push(inst(1, &["EX11-045"]));
        g.players[0].battle.push(inst(2, &["T-G5"]));
        g.players[0].hand = vec!["EX11-073".into()];
        g.players[0].deck = vec!["T-G5".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-073")),
            "the other Digimon digivolved into the green [Maquinamon]-text card for free"
        );
    }

    // Inherited [All Turns] WhenUnderPlaced: with Metatromon buried under a host, an effect adding to the
    // host's dv cards deletes the opponent's lowest play cost Digimon.
    #[test]
    fn inherited_under_placed_deletes_lowest() {
        // A test source whose [Main] places itself under the host iid 1 (an under-placement).
        static PLACER: CardDef = CardDef {
            number: "T-PLACER",
            name: "Placermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
                    run: |_ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlaceUnderAsDigivolution {
                                source: _ctx.game.test_reference(20),
                                host: _ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &G5, &OPP_TOP, &OPP_LO, &PLACER]);
        let mut g = base();
        // Metatromon BURIED under a top host (its inherited box is live).
        g.players[0].battle.push(inst(1, &["EX11-045", "T-G5"]));
        g.players[0].battle.push(inst(20, &["T-PLACER"])); // the placer source
        // Opponent: cost-7 + cost-4 (the lowest, the delete target).
        g.players[1].battle.push(inst(10, &["T-OPPT"]));
        g.players[1].battle.push(inst(11, &["T-LO"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // the lowest (cost-4) delete is forced
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the lowest play cost Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the pricier one survives"
        );
    }
}
