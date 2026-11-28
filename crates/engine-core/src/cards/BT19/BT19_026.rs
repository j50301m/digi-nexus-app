//! BT19-026 ZeigGreymon（ジークグレイモン） — Digimon / Blue,Black / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Cyborg]/[Blue Flare].
//! Digivolve: Blue or Black 3 from Lv.5 (DUAL = two single-colour OR lines).
//! [Effect]
//!   [On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, if your
//!     opponent has 2 or more Digimon, return 1 of their level 4 or lower Digimon to the hand.
//!   [On Deletion] You may play 1 [Blue Flare] or [Xros Heart] trait Digimon card with a play cost of
//!     5 or less from under your Tamers without paying the cost. Then, ＜Save＞.
//! [Inherited] [All Turns] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: Q3079 — a target ＜De-Digivolve＞d down to a Digi-Egg card without DP STILL counts as a Digimon
//!   for the "2 or more Digimon" condition (it isn't trashed until the effect resolves). Q3080 — a
//!   target ＜De-Digivolve＞d into a Tamer does NOT count. Q3081 — the [On Deletion] play is "1 [Blue
//!   Flare] OR 1 [Xros Heart]" with play cost ≤5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_026::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt19_026::RETURN_PICK;

use crate::decision::prompt::catalog::bt19_026::PLAY_PICK;

/// A ≤cost5 Digimon card with the [Blue Flare] OR [Xros Heart] trait (Q3081: an OR, not AND).
fn blue_flare_or_xros_heart_le5(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.is_play_cost_at_most(5)
        && (crate::card_query::catalog::bt19_026::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt19_026::TRAIT_EXACT_2.matches(&d))
}

/// "Then, if your opponent has 2 or more Digimon, return 1 of their level 4 or lower Digimon to
/// the hand." — step 2, run on the POST-＜De-Digivolve＞ board.
///
/// This clause used to re-implement §16-12's peel to predict the target's post-level (so
/// the central combo "de-digivolve the big threat down to ≤Lv4, then bounce IT" would work). The
/// peel is now a player DECLARATION of 1..2, so no pre-op walk can be right — and reading the live
/// board also fixes the cases the old walk admitted it could not see (`Immunity::DeDigivolve`, a
/// BT10-084 redirect). Q3079: a target peeled down to a Digi-Egg card is still a Digimon here.
fn then_return_low_level(ctx: &Ctx) -> RunResult {
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    if opp.len() < 2 {
        return Ok(Outcome::Nothing);
    }
    let return_cands: Vec<Iid> = opp
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
                .matches(|l| l <= 4)
        })
        .collect();
    if return_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Mandatory return ("return 1 …", no "may") when an eligible target exists.
    let Some(pick) = ctx
        .pick_from_iids_prompt(return_cands, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: pick }]))
}

// [On Play]/[When Digivolving]: ＜De-Digivolve 2＞ 1 opp, then if opp has ≥2 Digimon, return 1 of
// their ≤Lv4 Digimon to hand.
fn dedigivolve2_then_return(ctx: &Ctx) -> RunResult {
    // ＜De-Digivolve 2＞ 1 of your opponent's Digimon (mandatory target when any exist).
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        // No target: nothing is peeled, so the "Then" clause reads the board as it stands (an
        // empty step 1 is not a legal `Outcome::then_sequence`).
        return then_return_low_level(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve {
            iid: target,
            max: 2,
        }],
        |ctx, _applied| then_return_low_level(ctx),
    ))
}

// [On Deletion]: optionally play 1 ≤cost5 [Blue Flare]/[Xros Heart] from under a Tamer free, then ＜Save＞.
fn on_deletion(ctx: &Ctx) -> RunResult {
    // Part 1: "You may play 1 ≤cost5 [Blue Flare]/[Xros Heart] from under your Tamers without paying."
    let mut ops: Vec<Op> = Vec::new();
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(ctx.controller) {
        let tamer_top =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !tamer_top {
            continue;
        }
        for (idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if blue_flare_or_xros_heart_le5(d) {
                cands.push((inst.iid(), idx, source_id.to_string()));
            }
        }
    }
    if !cands.is_empty()
        && let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::UnderTamer,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (0, 1),
                    &PLAY_PICK,
                ),
            )?
            .first()
            .cloned()
    {
        ops.push(Op::PlayUnderTamerCardAsDigimon { card });
    }
    if ops.is_empty() {
        return Ok(ops_or_nothing(
            save_on_deletion_step(ctx)?.into_iter().collect(),
        ));
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        Ok(ops_or_nothing(
            save_on_deletion_step(ctx)?.into_iter().collect(),
        ))
    }))
}
pub static CARD: CardDef = CardDef {
    number: "BT19-026",
    name: "ジークグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // DUAL: blue OR black Lv.5, cost 3 (two single-colour OR lines, §4-24).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::BLUE_FLARE],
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
                "[On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, if your opponent has 2 or more Digimon, return 1 of their level 4 or lower Digimon to the hand.",
                "【登場時】【進化時】相手のデジモン1体を≪退化2≫。その後、相手のデジモンが2体以上なら、Lv.4以下の相手のデジモン1体を手札に戻す。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化2》。之後，若對方的數碼寶貝2隻以上，將對方1隻Lv.4以下的數碼寶貝放回手牌。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化2》。此后，若对方的场上存在2只或更多数码宝贝，则将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Blue Flare] or [Xros Heart] trait Digimon card with a play cost of 5 or less from under your Tamers without paying the cost. Then, ＜Save＞.",
                "【消滅時】自分のテイマーの下から、特徴に「ブルーフレア」/「クロスハート」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場できる。その後、≪セーブ≫。",
                "【消滅時】從我方馴獸師下面，1張擁有「Blue Flare」/「Xros Heart」特徵登場消耗值5以下的數碼寶貝卡不需耗費消耗值即可登場。之後，《儲存》。",
                "【消灭时】可以从我方驯兽师的下方，不支付费用登场1张拥有“蓝色闪耀”/“Xros Heart”特征且登场费用不高于5的数码宝贝卡牌。此后，《保存》。",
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
                run: |ctx| dedigivolve2_then_return(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve2_then_return(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static OPP_E: CardDef = CardDef {
        number: "T-OE",
        name: "OppEgg",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_OTHER: CardDef = CardDef {
        number: "T-OO",
        name: "OppOther",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BF4: CardDef = CardDef {
        number: "T-BF4",
        name: "BlueFlare4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };

    // [On Play]: ＜De-Digivolve 2＞ a Lv.5 opp (3-card stack → Lv.3), then — opp has 2 Digimon — return
    // the now-Lv.3 de-digivolve target (post-de-digivolve ≤Lv4) to hand.
    #[test]
    fn dedigivolve_then_return_post_level_target() {
        let reg = Registry::new(vec![&CARD, &OPP_E, &OPP_4, &OPP_5, &OPP_OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-026".into()];
        // opp Lv.5 over Lv.4 over Lv.3 (3 cards) → de-digivolve 2 → Lv.3 top, AND a second opp Digimon.
        g.players[1]
            .battle
            .push(inst(10, &["T-OE", "T-O4", "T-O5"]));
        g.players[1].battle.push(inst(11, &["T-OO"])); // a 6-th-level second Digimon (the ≥2 count)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { ref options, .. } => {
                    // For the de-digivolve pick AND the return pick, choose iid 10 (the reduced one).
                    let pick = if options.contains(&10) {
                        10
                    } else {
                        *options.first().unwrap_or(&10)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                // Declare the full available peel.
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                // Preserve the default order of unrelated pending effects.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The de-digivolve target (reduced to Lv.3) was returned to hand.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the de-digivolved Lv.3 was returned"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-OE"),
            "its remaining top went to the hand"
        );
    }

    // The "Then, … return 1 of their level 4 or lower Digimon" clause reads the level the
    // target REALLY has after the declared peel. Declaring 1 of the printed 2 leaves the target at
    // Lv.5, so it is not a return candidate at all — the old `post_dedigivolve_level(ctx, iid, 2)`
    // forecast assumed both peels and offered a Lv.5 Digimon as a "≤Lv.4" target.
    #[test]
    fn declaring_fewer_peels_keeps_the_target_out_of_the_return_pool() {
        let reg = Registry::new(vec![&CARD, &OPP_E, &OPP_4, &OPP_5, &OPP_OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-026".into()];
        // Lv.6 over Lv.5 over Lv.4 over Lv.3: declaring 1 leaves a Lv.5 top, declaring 2 a Lv.4 one.
        g.players[1]
            .battle
            .push(inst(10, &["T-OE", "T-O4", "T-O5", "T-OO"]));
        g.players[1].battle.push(inst(11, &["T-O4"])); // the genuine ≤Lv.4 return candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Prefer iid 10 wherever it is offered — under the old forecast that included the
                // return pick, which is exactly the bug.
                DecisionKind::ChooseDigimon { ref options, .. } => {
                    let pick = if options.contains(&10) {
                        10
                    } else {
                        *options.first().unwrap_or(&11)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                // §16-12: declare the MINIMUM of the 1..2 range.
                DecisionKind::ChooseNumber { min, .. } => e.answer_choice(Answer::Number(min)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let i10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the de-digivolved Lv.5 is NOT a ≤Lv.4 return target");
        assert_eq!(
            i10.stack(),
            vec!["T-OE", "T-O4", "T-O5"],
            "only the declared 1 card came off"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the only real ≤Lv.4 Digimon was the one returned"
        );
    }

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: same de-digivolve-then-return body, driven by a real digivolve.
    #[test]
    fn when_digivolving_dedigivolves_then_returns_post_level_target() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_E, &OPP_4, &OPP_5, &OPP_OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"])); // Lv.5 blue digivolve source
        g.players[0].hand = vec!["BT19-026".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1]
            .battle
            .push(inst(10, &["T-OE", "T-O4", "T-O5"]));
        g.players[1].battle.push(inst(11, &["T-OO"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { ref options, .. } => {
                    let pick = if options.contains(&10) {
                        10
                    } else {
                        *options.first().unwrap_or(&10)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                // Preserve the default order of unrelated pending effects.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // Declare the full available peel.
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the de-digivolved Lv.3 was returned via [When Digivolving]"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-OE"),
            "its remaining top went to the hand"
        );
    }

    // The ≥2 gate: with only ONE opponent Digimon, ＜De-Digivolve＞ still fires but NO return happens.
    #[test]
    fn no_return_when_opponent_has_one_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP_E, &OPP_4, &OPP_5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-026".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-OE", "T-O4", "T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // Preserve the default order of unrelated pending effects.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // Declare the full available peel.
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert_eq!(opp.stack().len(), 1, "de-digivolved to Lv.3");
        assert!(
            c.players[1].hand.is_empty(),
            "no return — opponent had only 1 Digimon"
        );
    }

    // [On Deletion]: free-play a ≤cost5 [Blue Flare] from under a Tamer, then ＜Save＞ ZeigGreymon.
    #[test]
    fn on_deletion_plays_blue_flare_then_saves() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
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
        let reg = Registry::new(vec![&CARD, &TAMER, &BF4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn deletes p0's ZeigGreymon
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-026"])); // ZeigGreymon to be deleted
        g.players[0].battle.push(inst(2, &["T-BF4", "T-TAM"])); // BlueFlare4 stored under a Tamer
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseDigimon { min: 0, .. }
            ) {
                assert!(
                    e.game().players[0].battle.iter().any(|inst| inst
                        .stack()
                        .last()
                        .map(String::as_str)
                        == Some("T-BF4"))
                );
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                // Preserve the default order of unrelated pending effects.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // Declare the full available peel.
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-BF4".to_string()]),
            "the ≤cost5 [Blue Flare] was played from under the Tamer for free"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT19-026"),
            "ZeigGreymon ＜Save＞d under the Tamer"
        );
    }

    // inherited [All Turns] +2000 DP on the carrier.
    #[test]
    fn inherited_dp_buff() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(10000),
            play_cost: CardNumber::new(13),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-026", "T-TOP"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "10000 + 2000 inherited"
        );
    }

    #[test]
    fn dual_digivolve_is_or_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "single-colour OR lines (§4-24)"
        );
        assert_eq!(CARD.digivolve.len(), 2);
    }
}
