//! EX11-036 Dalphomon.
//! digimon; green; play cost 12; level 6; DP 12000.
//! Traits: Beast, LIBERATOR.
//! Form: Mega. Attribute: Virus.
//! Digivolve:
//! green Lv.5: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Maquinamon] in text: Cost 3
//! ＜Vortex＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Suspend 2 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.[End of Your Turn] [Once Per Turn] 1 of your other Digimon may digivolve into a black Digimon card with [Maquinamon] in its text in the hand without paying the cost.
//! [Special Play Condition] Assembly -5: 5 green Digimon cards w/[Maquinamon] in text
//! Inherited:
//! [Your Turn] [Once Per Turn] When this Digimon gets linked, suspend 1 of your opponent's Digimon. Then, this Digimon may attack.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_036::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex11_036::LINK_SUSPEND_PICK;
use crate::decision::prompt::catalog::ex11_036::SKIP_PICK;
use crate::decision::prompt::catalog::ex11_036::SOURCE_PICK;
use crate::decision::prompt::catalog::ex11_036::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex11_036::TARGET_PICK;

/// Assembly slot predicate: a green Digimon card with [Maquinamon] in its text.
fn green_maquinamon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Green)
        && crate::card_query::catalog::ex11_036::TEXT_MAQUINAMON.matches(&d)
}

/// A BLACK [Maquinamon]-text Digimon card (the [End of Your Turn] digivolve target).
fn black_maquinamon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Black)
        && crate::card_query::catalog::ex11_036::TEXT_MAQUINAMON.matches(&d)
}

/// The opponent's own battle-area Digimon/Tamer iids (the suspend / can't-unsuspend pool).
fn opp_own_targets(ctx: &Ctx) -> Vec<Iid> {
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

/// `[On Play][When Digivolving][When Attacking][Once Per Turn]` (ONE `WhenPlayedDigivolvingOrAttacking`
/// box, one §15-14-1 key): suspend 2 opponent Digimon/Tamers, then 1 of theirs can't unsuspend
/// (Q5860 — a SEPARATE pick).
fn suspend2_then_lock(ctx: &Ctx) -> RunResult {
    // The [When Attacking] arm is subject-keyed; gate defensively on the attacker being self.
    if let Event::Attacking { iid, .. } = ctx.event.clone()
        && ctx.self_iid.clone() != Some(iid)
    {
        return Ok(Outcome::Nothing);
    }
    let mut ops: Vec<Op> = Vec::new();
    let pool = opp_own_targets(ctx);
    if !pool.is_empty() {
        let picks = ctx.pick_from_iids_prompt(pool, 2, 2, &SUSPEND_PICK)?;
        let mut batch_targets = Vec::new();
        for iid in &picks {
            batch_targets.push(iid.clone());
        }
        ops.extend(
            Simultaneous::Suspend {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    let pool2 = opp_own_targets(ctx);
    if !pool2.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(pool2, 1, 1, &SKIP_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(Outcome::Sequence(ops))
}

/// The hand slots `source` could digivolve into (only the payment is waived, never the reqs).
fn maquinamon_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex11_036::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| black_maquinamon_digimon(d),
    )
}

/// `[End of Your Turn][Once Per Turn]`: 1 of your OTHER Digimon may digivolve into a black
/// [Maquinamon]-text Digimon card in hand without paying the cost (the line cost is fully waived).
fn end_of_turn_free_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "1 of your OTHER Digimon" — sources exclude Dalphomon itself.
    let sources = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
    let mut hand_cands: Vec<usize> = Vec::new();
    for s in &sources {
        for i in maquinamon_slots(ctx, s.clone()) {
            if !hand_cands.contains(&i) {
                hand_cands.push(i);
            }
        }
    }
    hand_cands.sort_unstable();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                maquinamon_slots(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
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
            requirements: crate::effect_evolution::catalog::ex11_036::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[Your Turn][Once Per Turn]` `When::AnyLinked` (gate host == self, your turn): suspend 1
/// opponent Digimon, then THIS Digimon (self) may attack.
fn inherited_linked_suspend_attack(ctx: &Ctx) -> RunResult {
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx
        .self_iid
        .clone()
        .clone()
        .filter(|host| members.iter().any(|m| m.host == *host))
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if host != me || ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let mut ops: Vec<Op> = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LINK_SUSPEND_PICK)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    // "this Digimon may attack" — an unqualified optional attack (player or Digimon), §11-2 binds.
    ops.push(Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Any,
        end_of_turn: false,
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-036",
    name: "ダルフォモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Vortex],
    // [Special Play Condition] Assembly -5: 5 green Digimon cards w/[Maquinamon] in text.
    assembly: Some(AssemblyReq {
        discount: 5,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: green_maquinamon_digimon,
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
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Suspend 2 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】【アタック時】[ターンに1回]相手のデジモン/テイマー2体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】【攻擊時】［每回合1次］使對方2隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】【攻击时】[每回合1次]将对方的2只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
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
                "[End of Your Turn] [Once Per Turn] 1 of your other Digimon may digivolve into a black Digimon card with [Maquinamon] in its text in the hand without paying the cost.",
                "【自分のターン終了時】[ターンに1回]他の自分のデジモン1体を手札の「マキナモン」の記述がある黒のデジモンカードにコストを支払わずに進化できる。",
                "【我方回合結束時】［每回合1次］我方1隻其他的數碼寶貝不需耗費消耗值即可進化成手牌中有記載「瑪奇納獸」黑色的數碼寶貝卡。",
                "【我方的回合结束时】[每回合1次]可以不支付费用将我方另1只数码宝贝进化成手牌中记述有“玛机那兽”的黑色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, suspend 1 of your opponent's Digimon. Then, this Digimon may attack.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、相手のデジモン1体をレストさせる。その後、このデジモンでアタックできる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，使對方1隻數碼寶貝休息。之後，可使用此數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，将对方的1只数码宝贝转换为休息状态。此后，可以用此数码宝贝进行攻击。",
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
                run: |ctx| suspend2_then_lock(ctx),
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
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_linked_suspend_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green [Maquinamon]-text Digimon (an Assembly material — uses EX11-027's number so
    // `has_maquinamon_in_text` matches it by name too).
    static GMAQ: CardDef = CardDef {
        number: "EX11-027",
        name: "マキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // A black [Maquinamon]-text Lv.6 Digimon (the [End of Your Turn] digivolve target); its Green Lv.5
    // digivolve line accepts a green Lv.5 source.
    static BMAQ: CardDef = CardDef {
        number: "EX11-073",
        name: "エクスマキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // A green Lv.5 base (a valid digivolve source for BMAQ).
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
    // An opponent Digimon (the suspend/lock target).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Tamer (a valid suspend target).
    static OTAM: CardDef = CardDef {
        number: "T-OTAM",
        name: "Otammon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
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
        assert!(CARD.properties.contains(&Property::Vortex));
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
            (slots[0].is)(LiveCard::loose(&GMAQ)),
            "green [Maquinamon]-text Digimon is an Assembly material"
        );
        assert!(!asm.distinct_names, "5 cards, not 5 distinct names");
    }

    // [On Play]: suspend 2 opponent Digimon/Tamers, then lock 1.
    #[test]
    fn on_play_suspends_two_then_locks() {
        let reg = Registry::new(vec![&CARD, &OPP, &OTAM]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-036".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { max, .. } => {
                    if max >= 2 {
                        e.answer_choice(Answer::Iids(vec![10, 11]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended)
        );
    }

    // Assembly -5: play EX11-036 placing 5 green [Maquinamon]-text materials from the trash
    // underneath; pay play cost 12 − 5 = 7.
    #[test]
    fn assembly_places_five_materials_and_discounts() {
        let reg = Registry::new(vec![&CARD, &GMAQ]);
        let mut g = base();
        g.memory = 7; // pay 7 → 0
        g.players[0].hand = vec!["EX11-036".into()];
        g.players[0].trash = vec![
            "EX11-027".into(),
            "EX11-027".into(),
            "EX11-027".into(),
            "EX11-027".into(),
            "EX11-027".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: vec![0, 1, 2, 3, 4],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints.complete_order(&selected, &[]).unwrap(),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let inst0 = c.players[0].battle.first().expect("EX11-036 landed");
        assert_eq!(inst0.stack_top().map(String::as_str), Some("EX11-036"));
        assert_eq!(
            inst0.stack().iter().filter(|s| *s == "EX11-027").count(),
            5,
            "five materials placed underneath"
        );
        assert_eq!(c.memory, 0, "play cost 12 − 5 = 7 paid (7 − 7 = 0)");
    }

    // A ＜Link＞-capable body (the card that gets plugged into the carrier).
    static LINKCARD: CardDef = CardDef {
        number: "T-LKC",
        name: "Linkcardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    // A Tamer whose [Main] links battle instance 3 onto host 1 (the NEW-1 Battle link source).
    static LINKER: CardDef = CardDef {
        number: "T-LINKER",
        name: "Linkermon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::LinkCardWithPayment {
                            host: ctx.game.test_reference(1),
                            source: crate::LinkCardSourceData::Battle {
                                iid: ctx.game.test_reference(3),
                            },
                            payment: Payment::WithoutPaying,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Inherited [Your Turn][OPT] (effect index 2): the carrier getting linked suspends 1 opponent
    // Digimon, then MAY attack (declined here — the suspend is the observation).
    #[test]
    fn inherited_gets_linked_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &G5, &OPP, &LINKCARD, &LINKER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-036", "T-G5"])); // carrier wearing the box
        g.players[0].battle.push(inst(2, &["T-LINKER"]));
        g.players[0].battle.push(inst(3, &["T-LKC"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[
                Answer::Iids(vec![10]), // suspend the opponent's Digimon
                Answer::Number(0),      // "this Digimon may attack" — decline
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended when the carrier got linked"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.links().to_vec()),
            Some(vec!["T-LKC".to_string()]),
            "the card really was linked onto the carrier"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the optional attack was declined"
        );
    }

    // [End of Your Turn]: 1 of your other Digimon digivolves into a black [Maquinamon]-text card in
    // hand for free.
    #[test]
    fn end_of_turn_digivolves_other_into_black_maquinamon_free() {
        let reg = Registry::new(vec![&CARD, &BMAQ, &G5]);
        let mut g = base();
        g.memory = 0; // free digivolve — no memory needed
        // Dalphomon in play + another green Lv.5 Digimon (the source); a black ExMaquinamon in hand.
        g.players[0].battle.push(inst(1, &["EX11-036"]));
        g.players[0].battle.push(inst(2, &["T-G5"]));
        g.players[0].hand = vec!["EX11-073".into()];
        g.players[0].deck = vec!["T-G5".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        // Drive to end of turn: pass priority so the turn-end sweep fires the EndOfTurn trigger.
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-073")),
            "the other Digimon digivolved into the black [Maquinamon]-text card for free"
        );
    }
}
