//! BT15-058 Ginryumon（ギンリュウモン） — Digimon / Black·Green / Lv.4 / DP 4000 / play 4 /
//!   digivolve Black 3 from Lv.3, Green 3 from Lv.3 / Champion / Vaccine /
//!   [Beast Dragon]/[X Antibody]/[DigiPolice].
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.3 w/[X Antibody]/[DigiPolice] trait: Cost 2
//! [Effect]
//!   ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force it to
//!     attack this Digimon instead.)
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. If a Tamer card with the
//!     [DigiPolice] trait is in this Digimon's digivolution cards, that Digimon can't unsuspend until
//!     the end of their turn.
//! [Inherited]
//!   [All Turns][Once Per Turn] When this Digimon becomes suspended, suspend 1 of your opponent's
//!     Digimon or Tamers with a play cost less than or equal to this Digimon's play cost.
//! [Security] (none)
//!
//! References: Q2542.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_058::INHERITED_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt15_058::SUSPEND_PICK;

/// Whether a [DigiPolice]-trait Tamer card sits among instance `iid`'s digivolution cards (the WHOLE
/// stack — top + under-cards; §4-3-3 the digivolution cards include the under-cards). Read at effect
/// resolution.
fn digipolice_tamer_in_stack(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    // The whole stack: the digivolution cards by their print, and the TOP as the board reads it
    // now.
    inst.under_cards(ctx.registry).any(|(_, d)| {
        d.printed_card_type() == CardType::Tamer
            && crate::card_query::catalog::bt15_058::TRAIT_EXACT_1.matches(&d)
    }) || top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        d.is_tamer() && crate::card_query::catalog::bt15_058::TRAIT_EXACT_1.matches(&d)
    })
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend {
            iid: target.clone(),
        }],
        move |ctx, _| {
            if !digipolice_tamer_in_stack(ctx, me) {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::Restrict {
                iid: target,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            }]))
        },
    ))
}

/// Inherited `[All Turns][OPT]` `When::WhenSuspended` (self): suspend 1 opponent Digimon-or-Tamer
/// with play cost ≤ this Digimon's play cost.
fn inherited_on_suspended(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    // Ruling 56 / Q843: with no play cost on this Digimon there is no bound at all — absence is
    // outside the play-cost order, not the value 0.
    let cap =
        top_card_def(ctx.game, ctx.registry, me).map_or(CardNumber::ABSENT, |d| d.play_cost());
    if !cap.exists() {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    let mut options: Vec<Iid> = Vec::new();
    {
        for inst in ctx.game.battle(opp) {
            let ok = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| (d.is_digimon() || d.is_tamer()) && d.is_play_cost_at_most(cap));
            if ok {
                options.push(inst.iid());
            }
        }
    }
    if options.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(options, 1, 1, &INHERITED_SUSPEND_PICK)?
        .first()
    {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Suspend {
            iid: target.clone(),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT15-058",
    name: "ギンリュウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition]: Lv.3 w/[X Antibody] OR [DigiPolice] trait, cost 2 (an OR of
        // traits = two separate lines).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["X抗体"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["デジ対"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST_DRAGON,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::DIGIPOLICE,
    ],
    properties: &[Property::Blocker],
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. If a Tamer card with the [DigiPolice] trait is in this Digimon's digivolution cards, that Digimon can't unsuspend until the end of their turn.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。このデジモンの進化元に特徴に「デジ対」を持つテイマーカードがあるなら、相手のターン終了まで、そのデジモンはアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。若此數碼寶貝的進化元中有擁有「數對」特徵的馴獸師卡，在對方回合結束前，該數碼寶貝無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。若此数码宝贝的进化源中存在拥有“数码部队”特征的驯兽师卡牌，则直到对方的回合结束为止，该数码宝贝无法转换为活跃状态。",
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
                "[All Turns] [Once Per Turn] When this Digimon becomes suspended, suspend 1 of your opponent's Digimon or Tamers with a play cost less than or equal to this Digimon's play cost.",
                "【お互いのターン】［ターンに1回］このデジモンがレストしたとき、このデジモンの登場コスト以下の相手のデジモン/テイマー1体をレストさせる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，使對方1隻登場消耗值小於等於此數碼寶貝的數碼寶貝/馴獸師休息。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，将对方1只登场费用不高于此数码宝贝登场费用的数码宝贝/驯兽师转换为休息状态。",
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
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static POLICE_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Policemon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with a [DigiPolice] Tamer under it → suspend the opponent + it can't unsuspend.
    #[test]
    fn digivolving_suspends_and_locks_with_police_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &POLICE_TAMER, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Source = a Lv.3 [DigiPolice] over a [DigiPolice] Tamer (so the Tamer ends up among Ginryumon's
        // digivolution cards after digivolving).
        g.players[0].battle.push(inst(1, &["T-PT", "T-LV3"]));
        g.players[0].hand = vec!["BT15-058".into()];
        g.players[0].deck = vec!["T-OB".into()]; // §8-1-3 draw source
        g.players[1].battle.push(inst(10, &["T-OB"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The [DigiPolice] Lv.3 source matches multiple digivolve lines → a cost-line choice.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert!(opp.suspended, "the opponent Digimon was suspended");
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "with a [DigiPolice] Tamer under Ginryumon, the suspended Digimon can't unsuspend"
        );
    }

    // [On Play] WITHOUT a [DigiPolice] Tamer under it → suspend only (no unsuspend lock).
    #[test]
    fn on_play_suspends_only_without_police_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-058".into()];
        g.players[1].battle.push(inst(10, &["T-OB"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert!(opp.suspended, "suspended");
        assert!(
            !crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "no [DigiPolice] Tamer under it → no unsuspend lock"
        );
    }

    // A [Main] Digimon that suspends a chosen Digimon by effect (drives Ginryumon's WhenSuspended).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS58",
        name: "Susmon58",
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
                    let t = ctx.pick_digimon(crate::FilterData::your_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    static HOST58: CardDef = CardDef {
        number: "T-HOST58",
        name: "Hostmon58",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // Inherited [All Turns][OPT] `When::WhenSuspended` (self): Ginryumon BURIED under a host — when
    // the HOST becomes suspended, suspend 1 opponent Digimon/Tamer with play cost ≤ the HOST's (the
    // cap reads the carrier's top card, per the box's own `me` = the host instance).
    #[test]
    fn inherited_on_suspended_suspends_le_cost_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &SUSPENDER, &HOST58]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-058", "T-HOST58"])); // Ginryumon buried under the host
        g.players[0].battle.push(inst(2, &["T-SUS58"])); // the effect-suspender
        g.players[1].battle.push(inst(10, &["T-OB"])); // opp play-cost-3 (≤4)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // suspend the host (buries Ginryumon under)
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the inherited box suspended the ≤4-cost opponent when the host became suspended"
        );
    }

    // An opponent printed at play cost 9 — over the host's printed 7 unless a buff moves either.
    static OPP_NINE: CardDef = CardDef {
        number: "T-O9",
        name: "OppNine",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    // Drives the inherited box with `host` (p0, iid 1) and `foe` (p1, iid 11, printed cost 9);
    // returns whether the foe was offered and suspended.
    fn foe_11_suspended(host: Instance, foe: Instance) -> bool {
        let reg = Registry::new(vec![&CARD, &OPP_NINE, &SUSPENDER, &HOST58]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(host);
        g.players[0].battle.push(inst(2, &["T-SUS58"]));
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .is_some_and(|i| i.suspended)
    }

    // Regression (the cap side): "this Digimon's play cost" is the host's CURRENT play
    // cost (N2, Q2647). Printed 7 under a +2 buff ⇒ cap 9 ⇒ the cost-9 foe is eligible. (The
    // printed read capped at 7 and never offered it.)
    #[test]
    fn inherited_cap_is_the_hosts_current_play_cost() {
        let mut host = inst(1, &["BT15-058", "T-HOST58"]); // printed 7
        host.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(2),
            crate::DurationData::Permanent,
        ));
        assert!(
            foe_11_suspended(host, inst(11, &["T-O9"])),
            "cap 7 + 2 = 9 NOW ⇒ the cost-9 foe was offered and suspended"
        );
    }

    // Regression (the target side): the foe's play cost is its CURRENT play cost. Printed
    // 9 under a −2 buff costs 7 ⇒ within the printed-7 cap. (The printed read saw 9 > 7.)
    #[test]
    fn inherited_target_is_judged_by_its_current_play_cost() {
        let mut foe = inst(11, &["T-O9"]); // printed 9
        foe.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-2),
            crate::DurationData::Permanent,
        ));
        assert!(
            foe_11_suspended(inst(1, &["BT15-058", "T-HOST58"]), foe),
            "the foe costs 9 − 2 = 7 NOW ⇒ within the cap ⇒ suspended"
        );
    }

    #[test]
    fn has_blocker_and_digivolve_lines() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(CARD.digivolve.len(), 4);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }
}
