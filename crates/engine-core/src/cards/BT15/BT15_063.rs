//! BT15-063 Hisyaryumon（ヒシャリュウモン） — Digimon / Black·Green / Lv.5 / DP 7000 / play 7 /
//!   digivolve Black 4 from Lv.4, Green 4 from Lv.4 / Ultimate / Vaccine /
//!   [Beast Dragon]/[X Antibody]/[DigiPolice].
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[X Antibody]/[DigiPolice] trait: Cost 3
//! [Effect]
//!   ＜Blocker＞
//!   [All Turns] When an effect suspends another Digimon or Tamer, if a Tamer card with the
//!     [DigiPolice] trait is in this Digimon's digivolution cards, this Digimon may digivolve into a
//!     Digimon card with the [Beast Dragon] or [DigiPolice] trait in your hand without paying the cost.
//! [Inherited]
//!   [All Turns][Once Per Turn] When an effect suspends another Digimon or Tamer, unsuspend 1 of your
//!     Digimon with the [Beast Dragon] or [DigiPolice] trait.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_063::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt15_063::DIGIVOLVE_TARGET;
use crate::decision::prompt::catalog::bt15_063::UNSUSPEND_PICK;

/// Whether this `When::WhenSuspended` event is "an EFFECT suspended ANOTHER Digimon/Tamer" relative to
/// the carrier `me` — `by_effect == true` AND the suspended iid is not the carrier itself.
fn effect_suspended_another(ctx: &Ctx, me: Iid) -> bool {
    matches!(&ctx.event, Event::Suspended { members } if members.iter().any(|m| m.iid != me && m.by_effect))
}

/// Whether a [DigiPolice]-trait Tamer card sits among instance `iid`'s digivolution cards (whole stack).
fn digipolice_tamer_in_stack(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    // The whole stack: the digivolution cards by their print, and the TOP as the board reads it
    // now.
    inst.under_cards(ctx.registry).any(|(_, d)| {
        d.printed_card_type() == CardType::Tamer
            && crate::card_query::catalog::bt15_063::TRAIT_EXACT_1.matches(&d)
    }) || top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        d.is_tamer() && crate::card_query::catalog::bt15_063::TRAIT_EXACT_1.matches(&d)
    })
}

/// "a Digimon card with the [Beast Dragon] or [DigiPolice] trait".
fn beast_dragon_or_police_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt15_063::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt15_063::TRAIT_EXACT_1.matches(&d))
}

fn on_effect_suspend_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !effect_suspended_another(ctx, me.clone()) || !digipolice_tamer_in_stack(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    // The hand slots this Digimon may reach — the engine's own enumeration, narrowed to the
    // [Beast Dragon]/[DigiPolice] traits this effect prints.
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt15_063::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| beast_dragon_or_police_digimon(d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_TARGET)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying, // "without paying the cost" — Q1740: reqs still apply
            requirements: crate::effect_evolution::catalog::bt15_063::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[All Turns][OPT]` `When::WhenSuspended`: when an effect suspends another Digimon/Tamer,
/// unsuspend 1 of YOUR [Beast Dragon]/[DigiPolice] Digimon.
fn inherited_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !effect_suspended_another(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    // §1-3-3: an already-active qualifying Digimon remains a legal target.
    let p = ctx.controller;
    let mut options: Vec<Iid> = Vec::new();
    {
        for inst in ctx.game.battle(p) {
            let ok = top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_digimon()
                    && (crate::card_query::catalog::bt15_063::TRAIT_EXACT_2.matches(&d)
                        || crate::card_query::catalog::bt15_063::TRAIT_EXACT_1.matches(&d))
            });
            if ok {
                options.push(inst.iid());
            }
        }
    }
    if options.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(options, 1, 1, &UNSUSPEND_PICK)?
        .first()
    {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Unsuspend {
            iid: target.clone(),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT15-063",
    name: "ヒシャリュウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["X抗体"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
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
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an effect suspends another Digimon or Tamer, unsuspend 1 of your Digimon with the [Beast Dragon] or [DigiPolice] trait.",
                "【お互いのターン】［ターンに1回］効果で他のデジモン/テイマーがレストしたとき、特徴に「獣竜型」/「デジ対」を持つ自分のデジモン1体をアクティブにする。",
                "【雙方回合】［每回合1次］其他的數碼寶貝/馴獸師因效果休息時，將我方1隻擁有「獸龍型」/「數對」特徵的數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当其它的数码宝贝/驯兽师因效果而转换为休息状态时，将我方1只拥有“兽龙型”/“数码部队”特征的数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When an effect suspends another Digimon or Tamer, if a Tamer card with the [DigiPolice] trait is in this Digimon's digivolution cards, this Digimon may digivolve into a Digimon card with the [Beast Dragon] or [DigiPolice] trait in your hand without paying the cost.",
                "【お互いのターン】効果で他のデジモン/テイマーがレストしたとき、このデジモンの進化元に特徴に「デジ対」を持つテイマーカードがあるなら、このデジモンを手札の特徴に「獣竜型」/「デジ対」を持つデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】其他的數碼寶貝/馴獸師因效果休息時，若此數碼寶貝的進化元中有擁有「數對」特徵的馴獸師卡，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「獸龍型」/「數對」特徵的數碼寶貝卡。",
                "【双方的回合】当其它的数码宝贝/驯兽师因效果转换为休息状态时，若此数码宝贝的进化源中存在拥有“数码部队”特征的驯兽师卡牌，则可以不支付费用将此数码宝贝进化成手牌中的拥有“兽龙型”/“数码部队”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_effect_suspend_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static POLICE_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Policemon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    // A Lv.6 [Beast Dragon] in hand whose printed line accepts a Lv.5 source (the free digivolve target).
    static MEGA_BD: CardDef = CardDef {
        number: "T-MBD",
        name: "MegaBeast",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::BEAST_DRAGON],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // p0's effect-suspend driver (suspends iid 20 — an opponent — by effect).
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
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
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [All Turns]: an effect suspends another (opponent) Digimon → with a [DigiPolice] Tamer under
    // Hisyaryumon, it digivolves into a [Beast Dragon] in hand for free.
    #[test]
    fn effect_suspend_triggers_free_digivolve() {
        let reg = Registry::new(vec![&CARD, &POLICE_TAMER, &MEGA_BD, &DRIVER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // Hisyaryumon (iid 1) over a [DigiPolice] Tamer (so the Tamer is among its digivolution cards).
        g.players[0]
            .battle
            .push(inst(1, &["T-PT", "BT15-063"], false));
        g.players[0].battle.push(inst(2, &["T-DRV"], false)); // p0's effect-suspend driver
        g.players[0].hand = vec!["T-MBD".into()];
        g.players[0].deck = vec!["T-OPP".into()]; // §8-1-3 draw source for the digivolve
        g.players[1].battle.push(inst(20, &["T-OPP"], false)); // the opponent the driver suspends
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-MBD"),
            "Hisyaryumon digivolved into the [Beast Dragon]"
        );
    }

    // Without a [DigiPolice] Tamer under it → the digivolve box does nothing.
    #[test]
    fn no_police_tamer_no_digivolve() {
        let reg = Registry::new(vec![&CARD, &MEGA_BD, &DRIVER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-063"], false)); // no Tamer under it
        g.players[0].battle.push(inst(2, &["T-DRV"], false));
        g.players[0].hand = vec!["T-MBD".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT15-063"),
            "no [DigiPolice] Tamer → no digivolve"
        );
    }

    /// A [Beast Dragon] printing whose only line wants a RED Lv.5 — this black/green Hisyaryumon
    /// never meets it.
    static MEGA_BD_RED: CardDef = CardDef {
        number: "T-MBDR",
        name: "MegaBeastRed",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::BEAST_DRAGON],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements". With only
    // the red printing in hand there is nothing to ask about — no gate.
    #[test]
    fn no_hand_card_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &POLICE_TAMER, &MEGA_BD_RED, &DRIVER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-PT", "BT15-063"], false));
        g.players[0].battle.push(inst(2, &["T-DRV"], false));
        g.players[0].hand = vec!["T-MBDR".into()];
        g.players[0].deck = vec!["T-OPP".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DIGIVOLVE_GATE) {
                saw_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(!saw_gate, "no hand card it can reach → no gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT15-063"),
            "the red line refuses this source"
        );
        assert_eq!(c.players[0].hand, ["T-MBDR"]);
        assert_eq!(c.memory, 5);
    }

    // With BOTH printings in hand only the one whose line accepts this Hisyaryumon is offered.
    #[test]
    fn the_target_pick_offers_only_the_card_the_line_accepts() {
        let reg = Registry::new(vec![
            &CARD,
            &POLICE_TAMER,
            &MEGA_BD,
            &MEGA_BD_RED,
            &DRIVER,
            &OPP,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-PT", "BT15-063"], false));
        g.players[0].battle.push(inst(2, &["T-DRV"], false));
        g.players[0].hand = vec!["T-MBDR".into(), "T-MBD".into()];
        g.players[0].deck = vec!["T-OPP".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut offered: Option<Vec<CardId>> = None;
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_target_pick = d.prompt.label.as_ref() == Some(&DIGIVOLVE_TARGET);
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    if is_target_pick {
                        offered = Some(options);
                    }
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            offered,
            Some(vec!["T-MBD".to_string()]),
            "the red printing is not a legal destination"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-MBD"),
        );
    }

    // Inherited [All Turns][OPT]: an effect suspends another → unsuspend a friendly [Beast Dragon].
    #[test]
    fn inherited_unsuspends_beast_dragon() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static FRIENDLY_BD: CardDef = CardDef {
            number: "T-FBD",
            name: "FriendlyBeast",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::BEAST_DRAGON],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &FRIENDLY_BD, &DRIVER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // Hisyaryumon buried under a carrier → its inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT15-063", "T-CAR"], false));
        g.players[0].battle.push(inst(2, &["T-DRV"], false));
        g.players[0].battle.push(inst(3, &["T-FBD"], true)); // a suspended friendly Beast Dragon
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .map(|i| i.suspended)
                .unwrap_or(true),
            "the friendly [Beast Dragon] was unsuspended"
        );
    }

    #[test]
    fn blocker_and_digivolve_lines() {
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
    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_inherited_keeps_active_beast_dragon_and_spends_opt()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for rested in [false, true] {
            // Trusted snapshot: Ouryumon carries Hisyaryumon's inherited box; all recipients are Beast Dragons.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].battle = vec![
                inst(1, &[CARD.number, "BT15-067"], false),
                inst(2, &[CARD.number], rested),
                inst(3, &[CARD.number], true),
            ];
            game.players[0].hand = vec!["BT1-110".into()];
            game.players[1].battle =
                vec![inst(10, &["ST1-03"], false), inst(11, &["ST1-03"], false)];
            let action = Action::UseOption {
                player: 0,
                hand_idx: 0,
            };
            assert!(
                crate::legal_actions(&game, &registry)
                    .map_err(|fault| format!("{fault:?}"))?
                    .contains(&action)
            );
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                crate::state_selection_test_support::input(&mut engine, &registry, Ok(action)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                state_selection_answer(&mut engine, &registry, Answer::Iids(vec![10]))?,
                StepResult::AwaitDecision
            );
            let mut step = StepResult::AwaitDecision;
            let mut saw_inherited = false;
            for _ in 0..12 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine
                    .decision()
                    .ok_or("inherited or simultaneous decision")?;
                let answer = match d.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        let index = options
                            .iter()
                            .position(|effect| {
                                effect.iid == Some(1)
                                    && effect.inherited_from.as_deref() == Some(CARD.number)
                            })
                            .or_else(|| (!options.is_empty()).then_some(0))
                            .ok_or("an offered pending effect")?;
                        Answer::Number(i32::try_from(index)?)
                    }
                    DecisionKind::ChooseDigimon {
                        options, min, max, ..
                    } => {
                        assert_eq!(d.prompt.label.as_ref(), Some(&*UNSUSPEND_PICK));
                        assert_eq!(options, &vec![1, 2, 3]);
                        assert_eq!((*min, *max), (1, 1));
                        saw_inherited = true;
                        Answer::Iids(vec![2])
                    }
                    _ => return Err("unexpected inherited question".into()),
                };
                step = state_selection_answer(&mut engine, &registry, answer)?;
            }
            assert!(saw_inherited);
            assert_eq!(step, StepResult::Idle);
            assert_eq!(engine.committed().memory, 8);
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .map(|i| i.suspended),
                Some(false)
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .map(|i| i.suspended),
                Some(true)
            );
            assert_eq!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 11)
                    .map(|i| i.suspended),
                Some(false)
            );
            assert_eq!(
                engine
                    .committed()
                    .used_counts()
                    .iter()
                    .filter(|((_, card, _), _)| card == CARD.number)
                    .map(|(_, count)| *count)
                    .sum::<u8>(),
                1
            );
        }
        Ok(())
    }
}
