//! BT18-054 AncientKazemon（エンシェントイリスモン） — Digimon / Green·Red / Lv.6 / DP 11000 / play cost 11 / Mega / Vaccine /
//!   [Ancient Birdkin]·[Ten Warriors].
//! Digivolve: Green·Red Lv.5: Cost 3.
//! [Effect] [On Play] [When Digivolving] Suspend all of your opponent's Digimon with as much or less
//!   DP as this Digimon. None of their Digimon can unsuspend until the end of their turn.
//!   [All Turns] When this Digimon would leave the battle area, you may play 1 level 4 or lower Digimon
//!   card with the [Hybrid] trait or [Avian], [Bird] or [Fairy] in any of its traits from this
//!   Digimon's digivolution cards without paying the cost.
//! [Special Play Condition] DigiXros -2: [Kazemon]×[Zephyrmon]
//! [Inherited] (none)
//! [Security] (none)
//! Whole-side period restrictions re-read recipients (§15-11-2-2/3).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_054::LEAVE_GATE;
use crate::decision::prompt::catalog::bt18_054::LEAVE_PICK;

/// 「特徴に「鳥」/「妖精」を含むか「ハイブリッド体」を持つLv.4以下のデジモンカード」 (read on a
/// digivolution-card printed def).
fn le4_hybrid_avian_bird_fairy(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt18_054::TRAIT_CONTAINS_1.matches(&d)
            || crate::card_query::catalog::bt18_054::TRAIT_CONTAINS_2.matches(&d)
            || crate::card_query::catalog::bt18_054::TRAIT_EXACT_1.matches(&d))
}

fn play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "Suspend all of your opponent's Digimon with as much or less DP as this Digimon." Snapshot this
    // Digimon's effective DP, then collect every unsuspended opponent Digimon whose effective DP ≤ it.
    let my_dp = ctx.dp(&me);
    let mut ops: Vec<Op> = Vec::new();
    let opp_all = ctx.all_digimons(Filter::opponent_digimon());
    let mut batch_targets = Vec::new();
    for iid in &opp_all {
        if ctx.dp(iid) <= my_dp && !is_suspended(ctx.game, iid.clone()) {
            batch_targets.push(iid.clone());
        }
    }
    ops.extend(
        Simultaneous::Suspend {
            targets: batch_targets,
        }
        .into_ops(),
    );
    if ops.is_empty() {
        then_lock_opponents(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            then_lock_opponents(ctx)
        }))
    }
}

fn then_lock_opponents(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: 0,
        restriction: Some(Restriction::Unsuspend),
        max_digivolution_cards: None,
        max_level: None,
        suspended: None,
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

fn would_leave_self(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let mut idxs: Vec<usize> = Vec::new();

    for (pos, d) in inst.under_cards(ctx.registry) {
        if le4_hybrid_avian_bird_fairy(d) {
            idxs.push(pos);
        }
    }
    // "you may play 1 …" — labeled gate (skip when no candidate).
    if idxs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LEAVE_GATE, |ctx| {
        let locations: Vec<_> = idxs
            .iter()
            .map(|&position| (me.clone(), position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &LEAVE_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-054",
    name: "エンシェントイリスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // Printed Green·Red Lv.5 cost-3 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ANCIENT_BIRDKIN,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["フェアリモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シューツモン"]),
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
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend all of your opponent's Digimon with as much or less DP as this Digimon. None of their Digimon can unsuspend until the end of their turn.",
                "【登場時】【進化時】このデジモンのDP以下の相手のデジモン全てをレストさせる。相手のターン終了まで、相手のデジモン全てはアクティブにならない。",
                "【登場時】【進化時】使對方DP值低於等於此數碼寶貝的數碼寶貝全數休息。在對方回合結束前，對方全數數碼寶貝無法為活動狀態。",
                "【登场时】【进化时】将对方所有DP不高于此数码宝贝DP的数码宝贝转换为休息状态。直到对方的回合结束为止，对方的所有数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, you may play 1 level 4 or lower Digimon card with the [Hybrid] trait or [Avian], [Bird] or [Fairy] in any of its traits from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、特徴に「鳥」/「妖精」を含むか「ハイブリッド体」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，1張含有「鳥」/「妖精」特徵或擁有「混合體」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张特征中包含“鸟”/“妖精”或拥有“混合体”特征且等级不高于Lv.4的数码宝贝卡牌。",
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
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "OppSmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "OppBig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // A ≤Lv4 [Avian] dv-card for the leave box.
    static AVIAN4: CardDef = CardDef {
        number: "T-AV4",
        name: "Avian4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::AVIAN],
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: suspend opp Digimon ≤ this DP (the 5000 is suspended, the 13000 is NOT) + lock all.
    #[test]
    fn on_play_mass_suspends_le_dp_and_locks() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT18-054".into()];
        g.players[1].battle.push(inst(10, &["T-OS"])); // 5000 ≤ 11000 → suspended
        g.players[1].battle.push(inst(11, &["T-OB"])); // 13000 > 11000 → not suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "≤DP opponent suspended"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended,
            "above-DP opponent not suspended"
        );
        // Both opponents carry the unsuspend lock (none can unsuspend until the end of their turn).
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the suspended opponent is locked"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "ALL opponent Digimon are locked (none can unsuspend)"
        );
    }

    // effect[1] [When Digivolving]: same body, driven via digivolve.
    #[test]
    fn when_digivolving_mass_suspends_le_dp_and_locks() {
        static SRC5: CardDef = CardDef {
            number: "T-S5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT18-054".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OS"])); // 5000 ≤ 11000 → suspended
        g.players[1].battle.push(inst(11, &["T-OB"])); // 13000 > 11000 → not suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "≤DP opponent suspended"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended,
            "above-DP opponent not suspended"
        );
    }

    // [All Turns] WouldLeaveSelf: on deletion, play a ≤Lv4 [Avian] dv-card for free.
    #[test]
    fn would_leave_plays_avian_under_card() {
        let reg = Registry::new(vec![&CARD, &AVIAN4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-AV4", "BT18-054"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "AncientKazemon left (deleted)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AV4")),
            "the ≤Lv4 [Avian] dv-card was played as a new Digimon on leave"
        );
    }
}
