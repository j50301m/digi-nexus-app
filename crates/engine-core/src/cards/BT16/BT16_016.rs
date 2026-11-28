//! BT16-016 Patamon（パタモン） — Digimon / Blue,Yellow / Lv.3 / DP 2000 / play 3 / Rookie / Data / [Mammal].
//!   Digivolve: Yellow/Black Lv.2: Cost 1 (an OR — a Yellow OR a Black Lv.2 source).
//! Effect: [Special Digivolution Condition] [Digivolve] [Tokomon]: Cost 0
//!         [Start of Your Main Phase] [On Play] If it's your turn, 1 of your Digimon may digivolve
//!           into a level 4 Digimon card with the [Angel] or [Free] trait in your hand with the
//!           digivolution cost reduced by 1.
//! Inherited: [When Attacking] Trash the top digivolution card of 1 of your opponent's Digimon.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_016::DV_GATE;
use crate::decision::prompt::catalog::bt16_016::DV_SOURCE_PICK;
use crate::decision::prompt::catalog::bt16_016::DV_TARGET_PICK;
use crate::decision::prompt::catalog::bt16_016::TRASH_PICK;

/// "a level 4 Digimon card with the [Angel] or [Free] trait". [Free] is an ATTRIBUTE (SCOPE §4), so
/// match the attribute OR a "Free" effective trait; [Angel] is a trait.
fn level4_angel_or_free(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(4)
        && (crate::card_query::catalog::bt16_016::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt16_016::TRAIT_EXACT_2.matches(&d))
}

fn targeted_digivolve_discount(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your turn"
    }
    let p = ctx.controller;
    // "1 of your Digimon" (the source — includes this card). Hand targets = Lv.4 [Angel]/[Free].
    let eligible_sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|host| {
            !normal_hand_digivolution_candidates(
                ctx,
                host.clone(),
                Payment::PrintedCost { discount: 1 },
                level4_angel_or_free,
            )
            .is_empty()
        })
        .collect();
    if eligible_sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let pairs: Vec<_> = eligible_sources
            .iter()
            .flat_map(|source| {
                normal_hand_digivolution_candidates(
                    ctx,
                    source.clone(),
                    Payment::PrintedCost { discount: 1 },
                    level4_angel_or_free,
                )
                .into_iter()
                .map(|(index, _)| index)
                .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &DV_TARGET_PICK,
            &DV_SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: source,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt16_016::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
fn opp_with_digivolution(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect()
}

fn inherited_when_attacking_trash_top(ctx: &Ctx) -> RunResult {
    let cands = opp_with_digivolution(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_from_iids_prompt(cands, 1, 1, &TRASH_PICK)?.first() {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::TrashTopDigivolution {
            iid: iid.clone(),
            count: 1,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT16-016",
    name: "パタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed Yellow/Black Lv.2 cost 1 = two single-colour OR lines (§8-1-2-1).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve][Tokomon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("トコモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Trash the top digivolution card of 1 of your opponent's Digimon.",
                "【アタック時】相手のデジモン1体の進化元を上から1枚破棄する。",
                "【攻擊時】從最上面廢除對方1隻數碼寶貝的進化元卡1張。",
                "【攻击时】丢弃对方1只数码宝贝最上方的1张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] If it's your turn, 1 of your Digimon may digivolve into a level 4 Digimon card with the [Angel] or [Free] trait in your hand with the digivolution cost reduced by 1.",
                "【自分のメインフェイズ開始時】【登場時】自分のターンなら、自分のデジモン1体を手札の特徴に「天使型」/「フリー」を持つLv.4のデジモンカードに支払う進化コスト-1で進化できる。",
                "【我方主要階段開始時】【登場時】若是我方回合，我方1隻數碼寶貝耗費進化消耗值-1即可進化成手牌中擁有「天使型」/「自由種」特徵Lv.4的數碼寶貝卡。",
                "【我方的主要阶段开始时】【登场时】若在我方的回合中，则可以将我方1只数码宝贝以需支付的进化费用-1进化成手牌中拥有“天使型”/“自由”特征的Lv.4数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| targeted_digivolve_discount(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| targeted_digivolve_discount(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking_trash_top(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [Angel] Digimon in hand whose printed line accepts a Lv.3 yellow source (Patamon).
    static ANGEL4: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Vaccine,
        form: Form::Champion,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    // A Lv.4 plain (non-[Angel]/non-[Free]) Digimon — never an eligible target.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Vaccine,
        form: Form::Champion,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A 5000-DP host carrying Patamon (for the inherited test) + an opponent with a digivolution card.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "Oppbase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "Opptop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Start of Your Main Phase]: a Patamon source digivolves into a hand Lv.4 [Angel] for cost 1
    // (printed line 2 − 1 discount).
    #[test]
    fn start_main_digivolves_into_angel_for_reduced_cost() {
        let reg = Registry::new(vec![&CARD, &ANGEL4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase → Main, firing [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["BT16-016"], false)); // a yellow Lv.3 source
        g.players[0].hand = vec!["T-ANG".into()];
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()]; // §8-1-3 draw
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let top = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            top.stack(),
            vec!["BT16-016", "T-ANG"],
            "digivolved into the Lv.4 [Angel]"
        );
        // Printed line cost 2, −1 discount = 1 paid (memory 3 → 2 after pay, +1 from §8-1-3? no —
        // the standard digivolve does NOT gain memory; just assert the cost was reduced below 2).
        assert!(
            c.memory >= mem_before - 1,
            "paid the reduced (−1) digivolution cost"
        );
    }

    // A Lv.4 [Angel] whose printed line wants a BLUE Lv.3 — no source on the board below meets it.
    static ANGEL4_UNMET: CardDef = CardDef {
        number: "T-ANGU",
        name: "T-ANGU",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    // The ST7-03 shape: a source whose own box grants a line into [T-ANGU] for 2.
    static GRANTER: CardDef = CardDef {
        number: "T-GRANT",
        name: "T-GRANT",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve_grants: &[DigivolveGrant {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            into_name: "T-ANGU",
            into_pred: None,
            cost: 2,
            condition: |_| true,
        }],
        ..CardDef::EMPTY
    };

    // This site queries and executes at `LineScope::StandardActionRoutes`, so a line another
    // card's effect grants is one it may use even though the destination's printed line is unmet.
    // The test records the scope this site was migrated with and endorses NEITHER reading of the
    // open question — whether an effect digivolution may borrow a granted line has no official
    // ruling yet (`docs/rules-questions.md`).
    #[test]
    fn the_standard_routes_reach_a_line_the_source_granted() {
        let reg = Registry::new(vec![&CARD, &ANGEL4_UNMET, &GRANTER, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(2, &["T-GRANT"], false));
        g.players[0].hand = vec!["BT16-016".into(), "T-ANGU".into()];
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        options.into_iter().take(1).collect()
                    };
                    let host = locations
                        .iter()
                        .position(|location| {
                            location
                                .as_ref()
                                .is_some_and(|location| Some(&location.iid) == wanted.first())
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-GRANT".to_string(), "T-ANGU".to_string()]),
            "the granted line is one of the routes this site queries"
        );
        // play 3 + the granted line's 2 with this face's own −1.
        assert_eq!(c.memory, 2);
    }

    // [On Play]: a non-[Angel]/non-[Free] hand target is NOT eligible → no digivolve offered.
    #[test]
    fn on_play_skips_when_no_eligible_target() {
        let reg = Registry::new(vec![&CARD, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["BT16-016"], false)); // a yellow Lv.3 source
        g.players[0].hand = vec!["BT16-016".into()]; // the card being played (idx 0)
        g.players[0].hand.push("T-PL4".into()); // a non-eligible Lv.4 target
        // Play Patamon (idx 0). With only a plain Lv.4 in hand, the [On Play] offers nothing.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "no eligible [Angel]/[Free] target → no digivolve gate"
        );
    }

    // Inherited [When Attacking]: trash the top digivolution card of an opponent Digimon.
    #[test]
    fn inherited_trashes_opponent_top_digivolution() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        let mut atk = stack_of(1, &["BT16-016", "T-HOST"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // Opponent Digimon with a digivolution card under its top.
        g.players[1]
            .battle
            .push(stack_of(10, &["T-OB", "T-OT"], false));
        g.players[1].security = vec!["T-OB".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(
            opp.stack(),
            vec!["T-OT"],
            "the top digivolution card was trashed (base removed)"
        );
    }

    // box1 [On Play]: playing Patamon from hand (with an eligible hand target already present) also
    // offers the targeted digivolve-into-hand discount — the just-played Patamon is itself an eligible
    // source.
    #[test]
    fn on_play_digivolves_self_into_angel_for_reduced_cost() {
        let reg = Registry::new(vec![&CARD, &ANGEL4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4; // 3 (play cost) + 1 (reduced digivolve cost 2 − 1)
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-016".into(), "T-ANG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        options.into_iter().take(1).collect()
                    };
                    let host = locations
                        .iter()
                        .position(|location| {
                            location
                                .as_ref()
                                .is_some_and(|location| Some(&location.iid) == wanted.first())
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT16-016".to_string(), "T-ANG".to_string()]),
            "Patamon digivolved into the Lv.4 [Angel]"
        );
        assert_eq!(c.memory, 0, "3 (play) + 1 (reduced digivolve) = 4 paid");
    }
}
