//! BT22-007 Mother Eater（マザー・イーター） — Digi-Egg / White / play 20 / Eater / [CS]/[Eater].
//! Digivolve: (none — a Digi-Egg).
//! [Effect]
//!   {Breeding} [Start of Your Main Phase] Look at your Digi-Egg deck's top card. Among them, you may
//!     place [Mother Eater]s as this Digimon's top digivolution cards. Then, if this Digimon has 10 or
//!     more digivolution cards, you may play 3 [Mother Eater]s from its digivolution cards without
//!     paying the costs.
//!   {Breeding} [All Turns] All of your [Mother Eater]s in the battle area are treated as having
//!     16000 DP.
//!   [On Play] Delete 1 of your opponent's Digimon.
//! [Inherited]
//!   {Breeding} [All Turns] [Once Per Turn] When any of your [Eater] trait Digimon would leave the
//!     battle area other than by your effects, you may place them as this Digimon's bottom digivolution
//!     cards.
//! [Security] (none)
//!
//! Q&A references: Q4855, Q4856, Q4857, Q4858, Q4859, Q4860, Q4862, Q4863, Q4864, Q4865.

use crate::card_query::catalog::bt22_007 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_007::PLAY_MOTHER_PICK;

use crate::decision::prompt::catalog::bt22_007::DELETE_PICK;
use crate::decision::prompt::catalog::bt22_007::INSPECT_EGG;
use crate::decision::prompt::catalog::bt22_007::PLACE_EGG_GATE;

use crate::decision::prompt::catalog::bt22_007::RESCUE_GATE;

fn is_mother_eater(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}
/// `[On Play]` Delete 1 of your opponent's Digimon (mandatory when a target exists).
fn on_play_delete(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

/// The digivolution-card count of a BREEDING-or-battle host (`common::digivolution_card_count` is
/// battle-only; Mother Eater sits in the breeding area). Face-up under-cards + face-down digivolution.
fn host_digivolution_count(ctx: &Ctx, host: Iid) -> usize {
    crate::find_field_instance(ctx.game, host)
        .map(|(p, zone, ix)| {
            match zone {
                FieldZone::Battle => ctx.game.battle(p).nth(ix),
                FieldZone::Breeding => ctx.game.breeding(p).nth(ix),
            }
            .map_or(0, |inst| inst.digivolution_len())
        })
        .unwrap_or(0)
}

/// `{Breeding}[Start of Your Main Phase]`: look at the Digi-Egg deck top (may place a [Mother Eater] as
/// the top digivolution card), then if ≥10 digivolution cards may play 3 [Mother Eater]s.
fn start_of_main_boss_loop(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // {Breeding}[Start of YOUR Main Phase]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::InspectOwnTop {
            zone: CardZone::EggDeck,
            prompt: INSPECT_EGG.clone(),
        }],
        move |ctx, applied| {
            if let Some(egg) = applied.inspected_egg(0)
                && ctx
                    .inspected_egg_card(&egg)
                    .is_some_and(|card| is_mother_eater(&card))
                && ctx.pick_yesno_prompt(&PLACE_EGG_GATE)?
            {
                Ok(Outcome::then_sequence(
                    vec![Op::PlaceEggDeckTopAsTopDigivolution {
                        host: me.clone(),
                        egg,
                    }],
                    move |ctx, _| play_mothers(ctx, me),
                ))
            } else {
                play_mothers(ctx, me)
            }
        },
    ))
}

fn play_mothers(ctx: &Ctx, me: Iid) -> RunResult {
    // Q4858: empty eggs or declined placement do not cancel this step.
    if host_digivolution_count(ctx, me.clone()) >= 10 {
        Ok(Outcome::Sequence(vec![
            Op::PlayUpToNNamedFromDigivolution {
                host: me,
                name: "マザー・イーター".into(),
                count: 3,
                optional: true,
                pick: PLAY_MOTHER_PICK.clone(),
            },
        ]))
    } else {
        Ok(Outcome::Nothing)
    }
}

/// INH `{Breeding}[All Turns][OPT]`: when one of your [Eater] Digimon would leave the battle area other
/// than by your effects, you may place it as this egg's bottom digivolution card (Q4863: prevents the leave).
fn inherited_would_leave_rescue(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let targets: Vec<Iid> = members
        .iter()
        .filter(|m| {
            m.by_player != Some(ctx.controller)
                && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller && d.is_digimon && d.matches_trait(&query::PRINTED_1)
                })
        })
        .map(|m| m.iid.clone())
        .collect();
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&RESCUE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::PlaceUnder { targets, host }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-007",
    name: "マザー・イーター",
    card_type: CardType::DigiEgg,
    form: Form::Eater,
    colors: &[Color::White],
    play_cost: CardNumber::new(20),
    traits: &[crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Delete 1 of your opponent's Digimon.",
                "【登場時】相手のデジモン1体を消滅させる。",
                "【登場時】消滅對方1隻數碼寶貝。",
                "【登场时】消灭对方的1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Breeding} [Start of Your Main Phase]",
                "{育成}【自分のメインフェイズ開始時】",
                "｛育成｝【我方主要階段開始時】",
                "{养成}【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "{Breeding} [Start of Your Main Phase] Look at your Digi-Egg deck's top card. Among them, you may place [Mother Eater]s as this Digimon's top digivolution cards. Then, if this Digimon has 10 or more digivolution cards, you may play 3 [Mother Eater]s from its digivolution cards without paying the costs.",
                "{育成}【自分のメインフェイズ開始時】自分のデジタマデッキを上から1枚確認する。その中の「マザー・イーター」をこのデジモンの進化元の上に置ける。その後、このデジモンの進化元が10枚以上なら、このデジモンの進化元から、「マザー・イーター」3枚をコストを支払わずに登場できる。",
                "｛育成｝【我方主要階段開始時】確認1張我方數碼蛋卡組上面的卡片。可將其中的「母體・侵蝕者」放置在此數碼寶貝的進化元上面。之後，若此數碼寶貝的進化元卡10張以上，從此數碼寶貝的進化元中，3張「母體・侵蝕者」不需耗費消耗值即可登場。",
                "{养成}【我方的主要阶段开始时】确认我方数码蛋卡组最上方的1张卡牌。可以将其中的“侵食者母体”置于此数码宝贝的进化源最上方。此后，若此数码宝贝持有10张或更多进化源，则可以从此数码宝贝的进化源中，不支付费用登场3张“侵食者母体”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "{Breeding} [All Turns] [Once Per Turn]",
                "{育成}【お互いのターン】[ターンに1回]",
                "｛育成｝【雙方回合】［每回合1次］",
                "{养成}【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "{Breeding} [All Turns] [Once Per Turn] When any of your [Eater] trait Digimon would leave the battle area other than by your effects, you may place them as this Digimon's bottom digivolution cards.",
                "{育成}【お互いのターン】[ターンに1回]特徴に「イーター」を持つ自分のデジモンが自分の効果以外でバトルエリアを離れるとき、そのデジモンをこのデジモンの進化元の下に置ける。",
                "｛育成｝【雙方回合】［每回合1次］我方擁有「侵蝕者」特徵的數碼寶貝因我方效果以外的原因離開戰鬥區時，可將該數碼寶貝放置在此數碼寶貝的進化元下面。",
                "{养成}【双方的回合】[每回合1次]当我方拥有“侵食者”特征的数码宝贝因我方效果以外的方式将要离开战斗区时，可以将该数码宝贝置于此数码宝贝的进化源最下方。",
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
                run: |ctx| on_play_delete(ctx),
            },
        ),
        // Printed `[Effect]` box: live only off the breeding stack's TOP card (§4-3-3 — the
        // [Mother Eater]s this places become digivolution cards and do not each re-fire it).
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::BreedingTop,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_boss_loop(ctx),
            },
        ),
        // INH {Breeding}[All Turns][OPT] would-leave rescue — a breeding-area board-prevent
        // (`poll_would_leave_board_prevent` scans breeding for `ActiveAt::Breeding` responders).
        Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Breeding,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_would_leave_rescue(ctx),
            },
        ),
    ],
    // {Breeding}[All Turns] treat your battle-area [Mother Eater]s as 16000 DP.
    persistent: &[Persistent {
        active_at: ActiveAt::BreedingTop,
        scope: Scope::YourMatching(|d| is_mother_eater(d)),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::treated_as_digimon(16000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A battle [Eater] Digimon (for the treat-16000 recipient + the INH rescue leaver).
    static EATER: CardDef = CardDef {
        number: "T-EATER",
        name: "マザー・イーター",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        play_cost: CardNumber::new(20),
        traits: &[crate::TypeTrait::CS],
        form: Form::Eater,
        ..CardDef::EMPTY
    };

    // Drivers for Q4864/Q4865 through the REAL ops. All target iid 2 (our battle [Mother Eater]),
    // hardcoded like the rescue drivers below so the script stays about the DP question.
    // `T-SHIELD` mirrors BT10-068 Gankoomon (X): "your Digimon can't have their DP reduced by your
    // opponent's effects" as an `Op::GrantImmunity`, which reaches a battle-area Digi-Egg.
    static DP_SHIELD: CardDef = CardDef {
        number: "T-SHIELD",
        name: "Shieldmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GrantImmunity {
                            targets: vec![_ctx.game.test_reference(2)],
                            immunity: Immunity::DpReduction,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A +4000 buff, so the base (16000, from the treat-as) and the effective DP (20000) disagree —
    // the only shape that can tell "is this override a REDUCTION of the base" apart from "is it
    // below the current effective DP".
    static DP_PLUS_4000: CardDef = CardDef {
        number: "T-DPUP",
        name: "Dpupmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: _ctx.game.test_reference(2),
                            delta: 4000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BASE_DP_18000: CardDef = CardDef {
        number: "T-BASE18",
        name: "Base18mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::SetBaseDp {
                            iid: _ctx.game.test_reference(2),
                            value: 18000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BASE_DP_16000: CardDef = CardDef {
        number: "T-BASE16",
        name: "Base16mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::SetBaseDp {
                            iid: _ctx.game.test_reference(2),
                            value: 16000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OVERRIDER_ZERO: CardDef = CardDef {
        number: "T-OVR0",
        name: "Overrider0mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::OverrideCardInfo {
                            targets: vec![_ctx.game.test_reference(2)],
                            name: None,
                            colors: Vec::new(),
                            base_dp: Some(0),
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // Drops the [Mother Eater] to an effective 0 and THEN overrides its base, in one resolution —
    // so at the moment the override applies the card is at 0 DP while still HAVING DP. That is the
    // only board on which "has DP" and "effective DP is above 0" give different answers.
    static ZERO_THEN_OVERRIDE: CardDef = CardDef {
        number: "T-ZOVR",
        name: "Zerooverridermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: _ctx.game.test_reference(2),
                            delta: -16000,
                            duration: crate::DurationData::ThisTurn,
                        },
                        crate::OpData::OverrideCardInfo {
                            targets: vec![_ctx.game.test_reference(2)],
                            name: None,
                            colors: Vec::new(),
                            base_dp: Some(3000),
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OVERRIDER: CardDef = CardDef {
        number: "T-OVR",
        name: "Overridermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::OverrideCardInfo {
                            targets: vec![_ctx.game.test_reference(2)],
                            name: None,
                            colors: Vec::new(),
                            base_dp: Some(3000),
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static DP_MINUS_3000: CardDef = CardDef {
        number: "T-DPMOD",
        name: "Dpmodmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: _ctx.game.test_reference(2),
                            delta: -3000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BASE_DP_3000: CardDef = CardDef {
        number: "T-BASEDP",
        name: "Basedpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::SetBaseDp {
                            iid: _ctx.game.test_reference(2),
                            value: 3000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Driver for the `WouldLeaveBoard` rescue: an opponent effect-play that deletes the highest-DP
    // Digimon on our side (deterministic, so the script stays about Mother Eater's own questions).
    static OPP_DELETER: CardDef = CardDef {
        number: "T-DELO",
        name: "Oppdeletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let best = ctx
                        .all_digimons(crate::FilterData::opponent_digimon())
                        .into_iter()
                        .max_by_key(|iid| ctx.game.dp(ctx.registry, iid).test_value());
                    Ok(match best {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // OUR OWN effect-play that deletes our own [Eater] (hardcoded iid 2) — the "other than by your
    // effects" clause's driver. Hardcoded rather than filtered so the script stays about the rescue.
    static OWN_DELETER: CardDef = CardDef {
        number: "T-DELS",
        name: "Selfdeletermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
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
        ..CardDef::EMPTY
    };
    // A NON-[Eater] Digimon of ours: the rescue must not reach for it.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &OPP,
            &EATER,
            card_registry().get("BT22-079").unwrap(),
            &OPP_DELETER,
            &OWN_DELETER,
            &PLAIN,
            &LV3,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 60;
        g.players[0].deck = vec!["T-OPP".into(); 4];
        g.players[1].deck = vec!["T-OPP".into(); 4];
        g
    }

    // {Breeding}[All Turns]: a battle-area [Mother Eater] is treated as 16000 DP (from a breeding-area
    // Mother Eater). §effective_dp reads `TreatedAsDigimon` as the DP-less card's base.
    #[test]
    fn breeding_treats_battle_mother_eater_as_16000() {
        let reg = Registry::new(vec![&CARD, &EATER]);
        let mut g = Game::new();
        g.players[0].breeding.push(inst(1, &["BT22-007"])); // Mother Eater in breeding (the source)
        g.players[0].battle.push(inst(2, &["T-EATER"])); // a battle [Mother Eater] (DP-less)
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            16000,
            "the breeding Mother Eater treats your battle [Mother Eater] as 16000 DP"
        );
        // Q4864: a −3000 delta stacks on top of the 16000 base.
        g.players[0].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::Dp(-3000),
            crate::DurationData::ThisTurn,
        ));
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            13000,
            "Q4864: −3000 → 13000"
        );
    }

    // The treat-as is a printed `[Effect]` box, so §4-3-3 turns it off the moment something
    // digivolves over the egg: the battle [Mother Eater] then prints no DP and has none at all.
    // REVERT-PROOF: author the persistent `ActiveAt::Breeding` and the buried egg keeps granting
    // 16000 (nothing else in the corpus distinguishes the two scopes for this box).
    #[test]
    fn the_treat_as_16000_is_off_once_something_digivolves_over_the_egg() {
        let reg = Registry::new(vec![&CARD, &EATER, &LV3]);
        let mut g = Game::new();
        g.players[0].breeding.push(inst(1, &["BT22-007"]));
        g.players[0].battle.push(inst(2, &["T-EATER"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            16000,
            "the un-hatched egg is the breeding stack's top card, so its printed box is live"
        );
        // Hatch a Lv.3 over it: the egg is now a digivolution card and its PRINTED box is off.
        g.players[0].breeding[0] = inst(1, &["BT22-007", "T-LV3"]);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            0,
            "buried, the printed treat-as is gone and a [Mother Eater] prints no DP"
        );
    }

    // The same two rulings through the REAL ops a card would emit. `Op::ModifyDp`/`Op::SetBaseDp`
    // gate on §2-5-3 "only a card that HAS DP can be modified", and a [Mother Eater] prints none —
    // so the gate has to consult the treat-as grant, exactly like the §17 sweeps do. Poking a
    // `Buff` onto the instance (as the test above does) never reaches that gate.
    // REVERT-PROOF: change either op's `has_dp` back to `.is_some_and(|d| d.dp.is_some())` and its
    // case here reads 16000 — the op was dropped on the floor.
    #[test]
    fn dp_ops_reach_a_mother_eater_that_only_has_dp_by_the_treat_as() {
        for (driver, want, why) in [
            ("T-DPMOD", 13000, "Q4864: −3000 off the 16000 treat-as"),
            ("T-BASEDP", 3000, "Q4865: an original-DP override wins"),
        ] {
            let c = play_drivers(&[driver]);
            assert!(
                c.0.players[0].battle.iter().any(|i| i.iid == 2),
                "{driver}: the [Mother Eater] is still on the field to read"
            );
            assert_eq!(c.dp(2), want, "{why}");
        }
    }

    /// The committed board after our side plays each `drivers` card in turn, on a board where a
    /// breeding [Mother Eater] treats the battle one (iid 2) as 16000 DP.
    struct Board(Game, Registry);
    impl Board {
        fn dp(&self, iid: crate::Iid) -> i32 {
            crate::effective_dp(&self.0, &self.1, iid)
        }
    }
    fn driver_reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &EATER,
            &DP_MINUS_3000,
            &BASE_DP_3000,
            &DP_SHIELD,
            &OVERRIDER,
            &OVERRIDER_ZERO,
            &DP_PLUS_4000,
            &BASE_DP_18000,
            &BASE_DP_16000,
            &ZERO_THEN_OVERRIDE,
        ])
    }
    fn driver_board(drivers: &[&str]) -> Game {
        let mut g = base_game();
        g.memory = 9;
        g.players[0].breeding.push(inst(1, &["BT22-007"]));
        g.players[0].battle.push(inst(2, &["T-EATER"]));
        g.players[0].hand = drivers
            .iter()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }
    fn play_drivers(drivers: &[&str]) -> Board {
        let reg = driver_reg();
        let mut e = Engine::new(driver_board(drivers), &reg);
        for _ in 0..drivers.len() {
            act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        }
        Board(e.committed().clone(), reg)
    }

    // §15-12-2: information changes also apply to DP supplied by a treat-as effect.
    #[test]
    fn original_dp_override_ignores_dp_immunity_on_a_treated_card() {
        assert_eq!(play_drivers(&["T-BASEDP"]).dp(2), 3000);
        assert_eq!(play_drivers(&["T-SHIELD", "T-BASEDP"]).dp(2), 3000);
    }

    // Q4864: additive DP modifiers stay separate from the original DP.
    #[test]
    fn original_dp_override_preserves_additive_dp() {
        assert_eq!(
            play_drivers(&["T-DPUP", "T-SHIELD", "T-BASE18"]).dp(2),
            22000
        );
    }

    #[test]
    fn an_override_equal_to_the_base_is_still_applied() {
        let b = play_drivers(&["T-SHIELD", "T-BASE16"]);
        assert_eq!(b.dp(2), 16000);
        assert!(crate::collect_modifiers(&b.0, &b.1, 2).contains(&Modifier::base_dp(16000)));
    }

    // `Op::OverrideCardInfo` emits the ONE event that tells the player the DP changed (its doc:
    // "no separate DpChanged"). It reports `None` for a card with no DP at all (Q2084) — but a card
    // whose DP comes from a treat-as grant HAS DP, and the player has to see it drop from 16000.
    // REVERT-PROOF: change that handler's `has_dp` back to reading the printed field and the event
    // carries `None` while the board says 3000.
    #[test]
    fn override_card_info_reports_the_dp_it_just_changed() {
        for (drivers, board, want, why) in [
            (
                &["T-OVR"][..],
                3000,
                vec![Some(3000)],
                "the treated card HAS DP, so the change is reported",
            ),
            (
                &["T-DPUP", "T-OVR"][..],
                3000 + 4000,
                vec![Some(3000 + 4000)],
                "the event carries the EFFECTIVE DP, not the bare override value",
            ),
        ] {
            let reg = driver_reg();
            let mut e = Engine::new(driver_board(drivers), &reg);
            for _ in 0..drivers.len() {
                act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
            }
            let reported: Vec<Option<i32>> = e
                .events()
                .iter()
                .filter_map(|ev| match ev {
                    ClientEvent::CardInfoChanged { dp, .. } => Some(*dp),
                    _ => None,
                })
                .collect();
            assert_eq!(
                crate::effective_dp(e.committed(), &reg, 2),
                board,
                "{why} (board)"
            );
            assert_eq!(reported, want, "{why} (event)");
        }
    }

    // An override TO 0 is a DP of 0, not an absence of DP: the event has to say `Some(0)` (a card
    // the player watched drop to 0), and §17-1-3-1 then deletes it — which a card with no DP would
    // NOT be, since that is §17-1-3-2's stray trash instead. Both halves read the same `has_dp`.
    // REVERT-PROOF: gate the event on `effective_dp(iid) > 0` instead of `has_dp` and it reports
    // `None`, telling the player nothing happened to a Digimon that is about to die of it.
    #[test]
    fn an_override_to_zero_reports_zero_and_then_kills_it() {
        let reg = driver_reg();
        let mut e = Engine::new(driver_board(&["T-OVR0"]), &reg);
        // No rescue gate to decline: the egg is the breeding stack's top card, so its INHERITED
        // box is not live (§4-3-3). Only the printed treat-as-16000 persistent is.
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let reported: Vec<Option<i32>> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::CardInfoChanged { dp, .. } => Some(*dp),
                _ => None,
            })
            .collect();
        assert_eq!(reported, vec![Some(0)], "the player was told it hit 0");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "§17-1-3-1 deleted it at 0 DP"
        );
    }

    // "Has DP" is not "is above 0 DP". A [Mother Eater] sitting at an effective 0 (debuffed by the
    // same effect, one op earlier) still HAS DP, so the override it is about to receive applies —
    // §2-5-3 asks whether the card has DP, not how much.
    // REVERT-PROOF: gate the push on `effective_dp(iid) > 0` instead of `has_dp` and the override
    // is dropped: no `Modifier::BaseDp`, and the event says `None`.
    #[test]
    fn an_override_applies_to_a_card_that_has_dp_but_is_at_zero() {
        let reg = driver_reg();
        let mut e = Engine::new(driver_board(&["T-ZOVR"]), &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let reported: Vec<Option<i32>> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::CardInfoChanged { dp, .. } => Some(*dp),
                _ => None,
            })
            .collect();
        assert_eq!(
            reported,
            vec![Some(0)],
            "the override applied; 3000 base − 16000 still floors at 0"
        );
    }

    // A card with NO DP at all gets none (Q2084) — and must not be left holding a dormant override
    // that would beat its real DP the moment something grants it one inside the same duration.
    // REVERT-PROOF: push `base_dp` unfiltered and `Modifier::BaseDp(3000)` shows up here.
    #[test]
    fn an_override_leaves_no_dp_behind_on_a_card_that_has_none() {
        let reg = Registry::new(vec![&CARD, &EATER, &OVERRIDER]);
        let mut g = base_game();
        g.memory = 3;
        // No breeding [Mother Eater] this time: iid 2 has no printed DP and no grant.
        g.players[0].battle.push(inst(2, &["T-EATER"]));
        g.players[0].hand = vec!["T-OVR".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            !crate::collect_modifiers(c, &reg, 2).contains(&Modifier::base_dp(3000)),
            "no DP was granted where none exists"
        );
    }

    // {Breeding}[Start of Your Main Phase] (1): the Digi-Egg deck's top [Mother Eater] is placed as
    // the TOP digivolution card. Below 10 digivolution cards the "play 3" half is not even offered.
    #[test]
    fn boss_loop_places_egg_top_and_no_play_below_ten() {
        let reg = reg();
        let mut g = base_game();
        g.phase = Phase::Breeding;
        g.players[0].breeding.push(inst(7, &["BT22-007"]));
        g.players[0].egg_deck = vec!["BT22-007".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            // The §6-4 breeding choice (index 0 = nothing), then the place gate.
            &[
                Answer::Number(0),
                Answer::Indices(vec![]),
                Answer::Bool(true),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].egg_deck.is_empty(),
            "the egg-deck top was taken"
        );
        assert_eq!(
            c.players[0].breeding.first().map(|i| i.stack()),
            Some(vec!["BT22-007".to_string(), "BT22-007".to_string()]),
            "placed as the TOP digivolution card"
        );
    }

    #[test]
    fn private_look_and_placement_finish_before_the_actual_ten_source_gate() {
        let reg = reg();
        for (sources, egg, place) in [
            (9, Some("BT22-007"), true),
            (9, Some("BT22-007"), false),
            (10, Some("T-PLAIN"), false),
            (10, None, false),
        ] {
            let mut g = base_game();
            g.phase = Phase::Breeding;
            g.memory = 3;
            g.players[0]
                .breeding
                .push(inst(7, &vec!["BT22-007"; sources + 1]));
            g.players[0].egg_deck = egg
                .into_iter()
                .map(str::to_string)
                .map(Into::into)
                .collect();
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut saw_look = false;
            let mut saw_place = false;
            let mut saw_play = false;
            for _ in 0..10 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseCards {
                        min: 0,
                        max: 0,
                        options,
                        ..
                    } => {
                        assert!(options.is_empty());
                        assert_eq!(
                            d.prompt.inspection.as_ref().unwrap().zone,
                            CardZone::EggDeck
                        );
                        assert_eq!(e.game().players[0].egg_deck.len(), 1);
                        assert_eq!(e.game().players[0].breeding[0].stack().len(), sources + 1);
                        assert!(
                            !e.events()
                                .iter()
                                .any(|ev| matches!(ev, ClientEvent::Revealed { .. }))
                        );
                        saw_look = true;
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Indices(vec![]))
                    }
                    DecisionKind::YesNo if d.prompt.label.as_ref() == Some(&PLACE_EGG_GATE) => {
                        assert!(saw_look);
                        assert_eq!(egg, Some("BT22-007"));
                        saw_place = true;
                        e.answer_choice(Answer::Bool(place))
                    }
                    DecisionKind::ChooseCards {
                        min: 3,
                        max: 3,
                        allow_none: true,
                        ..
                    } => {
                        saw_play = true;
                        assert_eq!(
                            e.game().players[0].breeding[0].stack().len(),
                            sources + 1 + usize::from(place)
                        );
                        assert_eq!(
                            e.game().players[0].egg_deck.len(),
                            usize::from(egg.is_some() && !place)
                        );
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Indices(vec![]))
                    }
                    other => panic!("unexpected {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(saw_look, egg.is_some());
            assert_eq!(saw_place, egg == Some("BT22-007"));
            assert_eq!(saw_play, sources + usize::from(place) >= 10);
            assert_eq!(
                e.committed().players[0].egg_deck.len(),
                usize::from(egg.is_some() && !place)
            );
        }
    }

    // {Breeding}[Start of Your Main Phase] (2) + [On Play]: with 10 digivolution cards the boss loop
    // plays 3 [Mother Eater]s out of them at once (Q4858 — no Digi-Egg deck needed; Q4860 "3 or as
    // many as possible"), so THREE [On Play] deletes become pending together and §15-4-3 has to
    // order them (Q4862 — a play out of the digivolution cards IS a play, so [On Play] fires).
    #[test]
    fn optional_play_requires_all_available_up_to_three_without_auto_selection() {
        for available in [1, 2, 3, 4] {
            for decline in [false, true] {
                let reg = reg();
                let mut g = base_game();
                g.phase = Phase::Breeding;
                g.memory = 3;
                let mut cards = vec!["BT22-007"; available];
                cards.extend(vec!["T-OPP"; 10 - available]);
                cards.push("BT22-007");
                g.players[0].breeding.push(inst(7, &cards));
                let mut e = Engine::new(g, &reg);
                let mut result = e.act(Action::AdvancePhase);
                for _ in 0..8 {
                    if !matches!(e.decision().map(|d| &d.kind), Some(DecisionKind::YesNo)) {
                        break;
                    }
                    result = e.answer_choice(Answer::Bool(true));
                }
                assert_eq!(result, StepResult::AwaitDecision);
                let required = available.min(3);
                assert!(matches!(&e.decision().unwrap().kind,
                    DecisionKind::ChooseCards { options, min, max, allow_none: true, .. }
                    if options.len() == available && usize::from(*min) == required && usize::from(*max) == required));
                e = Engine::restore(
                    serde_json::from_str(&serde_json::to_string(&e.snapshot()).unwrap()).unwrap(),
                    &reg,
                );
                if required > 1 {
                    let before = serde_json::to_value(e.snapshot()).unwrap();
                    assert!(matches!(
                        e.answer_choice(Answer::Indices(vec![0])),
                        StepResult::AwaitDecision
                    ));
                    assert_eq!(serde_json::to_value(e.snapshot()).unwrap(), before);
                }
                let chosen = if decline {
                    vec![]
                } else {
                    (0..required).collect()
                };
                let mut result = e.answer_choice(Answer::Indices(chosen));
                for _ in 0..4 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let DecisionKind::ChoosePendingEffect { options } = &e.decision().unwrap().kind
                    else {
                        panic!("unexpected decision: {:?}", e.decision());
                    };
                    result = e.answer_choice(Answer::Number(options.len() as i32));
                }
                assert_eq!(result, StepResult::Idle);
                let played = if decline { 0 } else { required };
                assert_eq!(e.committed().players[0].battle.len(), played);
                assert_eq!(
                    e.committed().players[0].breeding[0].stack().len(),
                    11 - played
                );
            }
        }
    }

    #[test]
    fn boss_loop_plays_three_and_each_deletes() {
        let reg = reg();
        let mut g = base_game();
        g.phase = Phase::Breeding;
        g.memory = 3;
        // 11 cards = a top + 10 digivolution cards, all [Mother Eater]. The Digi-Egg deck is empty,
        // so the "place the egg-deck top" half is skipped and only the "play 3" gate is asked.
        g.players[0].breeding.push(inst(7, &["BT22-007"; 11]));
        for k in 0..4 {
            g.players[1]
                .battle
                .push(inst(20 + k as crate::Iid, &["T-OPP"]));
        }
        let mut e = Engine::new(g, &reg);
        let mut pending: Vec<Option<crate::Iid>> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::AdvancePhase,
            &[
                Answer::Bool(true), // the "play 3" gate
                // §15-10: the three of the ten named digivolution cards the player takes.
                Answer::Indices(vec![0, 1, 2]),
                // The three [On Play]s land simultaneously. They are three copies of one card, but
                // they sit on three different instances, so §15-4-3 does raise the ordering picker
                // rather than resolving them silently. `options.len()` = the default queue order,
                // which is what this test wants.
                Answer::Number(3),
                Answer::Iids(vec![20]),
                Answer::Iids(vec![21]),
                Answer::Iids(vec![22]),
            ],
            |d| {
                if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                    pending = options.iter().map(|o| o.iid).collect();
                }
            },
        );
        assert_eq!(
            pending.len(),
            3,
            "one pending [On Play] per played [Mother Eater] — and nothing else: the printed
             {{Breeding}} box is one box on the top card, not one per buried copy: {pending:?}"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .breeding
                .first()
                .map(|i| i.stack().len())
                .unwrap_or(0),
            11 - 3,
            "3 [Mother Eater]s left the digivolution cards"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![23],
            "each [On Play] deleted one of the opponent's four Digimon"
        );
        assert_eq!(c.memory, 3, "played without paying the costs");
        // The three played [Mother Eater]s SURVIVE the field-clean sweep. They print no DP, so
        // §17-1-3-2-1 ("Digimon without DP" → trash) would take all three if it read the printed
        // dp; the breeding [Mother Eater]'s own {Breeding}[All Turns] treats them as 16000, and
        // §15-12-1 makes DP given to a DP-less card its original DP.
        // REVERT-PROOF: change `is_trash_target`'s DP test back to `def.dp.is_none()` and the
        // battle area is empty here.
        let played: Vec<crate::Iid> = c.players[0].battle.iter().map(|i| i.iid).collect();
        assert_eq!(
            played.len(),
            3,
            "all 3 stayed in the battle area: {played:?}"
        );
        for iid in played {
            assert_eq!(
                crate::effective_dp(c, &reg, iid),
                16000,
                "treated as 16000 DP by the breeding [Mother Eater]"
            );
        }
    }

    // The INHERITED rescue box is not live while the egg is the breeding stack's TOP card: §4-3-3
    // gives a Digimon the inherited effects of its DIGIVOLUTION cards, and the glossary's Inherited
    // Effect is "active only as a digivolution card". A freshly hatched Mother Eater therefore
    // rescues nothing until something digivolves over it — the same board buried
    // (`the_inherited_rescue_is_live_from_a_buried_egg`) does rescue.
    // REVERT-PROOF: read `ActiveAt::Breeding` as live from any breeding position and the gate is
    // offered here — an unscripted pause on an empty script.
    #[test]
    fn the_inherited_rescue_is_off_while_the_egg_is_the_breeding_top() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the opponent's turn — they play the deleter
        g.memory = -10;
        g.players[0].breeding.push(inst(7, &["BT22-007"]));
        g.players[0].battle.push(inst(2, &["BT22-079"]));
        g.players[1].hand = vec!["T-DELO".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 1, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["BT22-079".to_string()],
            "no rescue was offered — the deletion went through"
        );
        assert_eq!(
            c.players[0].breeding.first().map(|i| i.stack()),
            Some(vec!["BT22-007".to_string()]),
            "and nothing was placed under the egg"
        );
        assert!(
            e.events().iter().any(|event| matches!(event,
                ClientEvent::Deleted { card, cause: Cause::Effect, by, .. }
                    if card.iid == Some(2) && by.as_deref() == Some("T-DELO")
            )),
            "the Eater survived rule checks and left through the intended deletion effect"
        );
    }

    // "other than by YOUR effects" — the SAME [Eater] `the_inherited_rescue_is_live_from_a_buried_egg`
    // rescues is NOT rescued when the deletion comes from your own effect. Only the deleting player
    // differs from that test (same buried egg, same leaver, same trait), so this isolates the
    // by_player clause rather than stacking a second false condition.
    // REVERT-PROOF: delete the `if by_player == Some(ctx.controller)` early return and the rescue
    // gate is offered here — an unscripted pause on an empty script.
    #[test]
    fn inherited_rescue_skips_your_own_effect_leave() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 0; // YOUR turn — you play the deleter, so the leave is by YOUR effect
        g.memory = 5;
        g.players[0].breeding.push(inst(7, &["BT22-007", "T-LV3"]));
        g.players[0].battle.push(inst(2, &["BT22-079"]));
        g.players[0].hand = vec!["T-DELS".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "your own effect deleted the [Eater]"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["BT22-079".to_string()],
            "it went to the trash — the rescue did not prevent the leave"
        );
        assert_eq!(
            c.players[0].breeding.first().map(|i| i.stack()),
            Some(vec!["BT22-007".to_string(), "T-LV3".to_string()]),
            "nothing was placed under the breeding Digimon"
        );
        assert!(
            e.events().iter().any(|event| matches!(event,
                ClientEvent::Deleted { card, cause: Cause::Effect, by, .. }
                    if card.iid == Some(2) && by.as_deref() == Some("T-DELS")
            )),
            "the Eater survived rule checks and left through the intended deletion effect"
        );
    }

    // A NON-[Eater] Digimon of yours is not rescued: the gate is never offered and it is deleted.
    // The egg is buried so the rescue box is live — otherwise the trait clause is not what decides.
    #[test]
    fn inherited_rescue_ignores_non_eater() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].breeding.push(inst(7, &["BT22-007", "T-LV3"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        g.players[1].hand = vec!["T-DELO".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 1, idx: 0 }, &[]);
        let c = e.committed();
        assert!(c.players[0].battle.is_empty());
        assert_eq!(c.players[0].trash, vec!["T-PLAIN".to_string()]);
    }
    // A Lv.3 that can sit ON TOP of the egg in the breeding area, burying it.
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // The printed `{Breeding}[Start of Your Main Phase]` box belongs to ONE card — the breeding
    // stack's top card — however many copies of that card the boss loop has buried underneath it.
    // §4-3-3: a Digimon gains only the INHERITED effects of its digivolution cards.
    // REVERT-PROOF: put the box back on `ActiveAt::Breeding` and the breeding scan enqueues one
    // pending per DIGIVOLUTION card in the stack — 10 buried copies × 2 gates on top of the top
    // card's own run, and the script runs out at the third pause.
    #[test]
    fn the_printed_boss_loop_asks_once_per_turn_not_once_per_buried_copy() {
        let reg = Registry::new(vec![&CARD, &OPP, &EATER, &LV3]);
        let mut g = base_game();
        g.phase = Phase::Breeding;
        g.memory = 3;
        g.players[0].breeding.push(inst(7, &["BT22-007"; 11]));
        g.players[0].egg_deck = vec!["BT22-007".into()];
        act_scripted(
            &mut Engine::new(g, &reg),
            Action::AdvancePhase,
            // One private look, then decline placement and play.
            &[
                Answer::Indices(vec![]),
                Answer::Bool(false),
                Answer::Indices(vec![]),
            ],
        );
    }

    // Once something digivolves over the egg, its printed box is a digivolution card's printed box
    // and is off entirely (§4-3-3) — no gate at all, even with a [Mother Eater] on the egg deck.
    #[test]
    fn the_printed_boss_loop_is_off_once_something_digivolves_over_the_egg() {
        let reg = Registry::new(vec![&CARD, &OPP, &EATER, &LV3]);
        let mut g = base_game();
        g.phase = Phase::Breeding;
        g.memory = 3;
        g.players[0].breeding.push(inst(7, &["BT22-007", "T-LV3"]));
        g.players[0].egg_deck = vec!["BT22-007".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[Answer::Number(0)]);
        assert_eq!(
            e.committed().players[0].egg_deck.len(),
            1,
            "the egg-deck top was never taken — the buried printed box did not run"
        );
    }

    // The mirror: the INHERITED `{Breeding}` rescue box is live exactly where the printed one is
    // not — from a digivolution card. Same rescue as the sibling test above, with the egg buried.
    #[test]
    fn the_inherited_rescue_is_live_from_a_buried_egg() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].breeding.push(inst(7, &["BT22-007", "T-LV3"]));
        // Burying Mother Eater switches off its printed DP grant. This Eater has printed
        // 1000 DP, so it survives until the opponent's deletion offers the inherited rescue.
        g.players[0].battle.push(inst(2, &["BT22-079"]));
        g.players[1].hand = vec!["T-DELO".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 1, idx: 0 },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.is_empty(),
            "Q4863: the deletion was prevented"
        );
        assert_eq!(
            c.players[0].breeding.first().map(|i| i.stack()),
            Some(vec![
                "BT22-079".to_string(),
                "BT22-007".to_string(),
                "T-LV3".to_string()
            ]),
            "placed as the breeding Digimon's bottom digivolution card"
        );
    }

    // A SECOND [Mother Eater] printing with no effects — so a test can tell which cards went.
    static MOTHER2: CardDef = CardDef {
        number: "T-MOM2",
        name: "マザー・イーター",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: the COUNT stays what Q4859-Q4861 fix ("3, or as many as possible"), but
    // WHICH 3 of the four [Mother Eater] digivolution cards go is the player's choice. Slot 0 is a
    // non-qualifying filler, so a candidate's position in the list is not its slot.
    #[test]
    fn the_player_chooses_which_three_mother_eaters_are_played() {
        let reg = Registry::new(vec![
            &CARD,
            &OPP,
            &EATER,
            &OPP_DELETER,
            &OWN_DELETER,
            &PLAIN,
            &LV3,
            &MOTHER2,
        ]);
        let mut g = base_game();
        g.phase = Phase::Breeding;
        g.memory = 3;
        // 11 cards = a top + 10 digivolution cards: a filler at slot 0, three [Mother Eater] at
        // slots 1-3, the second printing at slot 4, then six fillers. Four candidates, three owed.
        g.players[0].breeding.push(inst(
            7,
            &[
                "T-PLAIN", "BT22-007", "BT22-007", "BT22-007", "T-MOM2", "T-PLAIN", "T-PLAIN",
                "T-PLAIN", "T-PLAIN", "T-PLAIN", "BT22-007",
            ],
        ));
        for k in 0..4 {
            g.players[1]
                .battle
                .push(inst(20 + k as crate::Iid, &["T-OPP"]));
        }
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut label: Option<PromptText> = None;
        act_scripted_with(
            &mut e,
            Action::AdvancePhase,
            &[
                Answer::Bool(true),             // the "play 3" gate
                Answer::Indices(vec![1, 2, 3]), // skip the FIRST candidate, take the other three
                Answer::Number(2),              // the two [On Play]s, default queue order
                Answer::Iids(vec![20]),
                Answer::Iids(vec![21]),
            ],
            |d| {
                if let DecisionKind::ChooseCards { options, .. } = &d.kind {
                    candidates = options.clone();
                    label = d.prompt.label.clone();
                }
            },
        );
        assert_eq!(
            label,
            Some(PLAY_MOTHER_PICK.text().clone()),
            "the window names the card it is asking about"
        );
        assert_eq!(
            candidates,
            vec![
                "BT22-007".to_string(),
                "BT22-007".to_string(),
                "BT22-007".to_string(),
                "T-MOM2".to_string()
            ],
            "every [Mother Eater] below the top was offered (the top one is not a digivolution card)"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-MOM2".to_string()]),
            "the second printing the player chose was played"
        );
        assert_eq!(
            c.players[0]
                .breeding
                .first()
                .map(|i| i.stack().len())
                .unwrap_or(0),
            11 - 3,
            "exactly 3 left the digivolution cards — the count Q4859-Q4861 fix, unchanged"
        );
        assert!(
            c.players[0].breeding.first().is_some_and(|i| i
                .stack()
                .iter()
                .filter(|x| *x == "BT22-007")
                .count()
                == 2),
            "the candidate the player left out stayed under (the host top is the other BT22-007)"
        );
    }

    #[test]
    fn mother_eater_entry_triggers_akemi_and_survives_every_pause_round_trip() {
        let registry = Registry::new(vec![&CARD, &crate::cards::card_bt22_095::CARD, &PLAIN]);
        let mut game = base_game();
        game.phase = Phase::Breeding;
        game.memory = 3;
        game.players[0].breeding.push(inst(7, &["BT22-007"; 11]));
        game.players[0].battle.push(inst(8, &["BT22-095"]));
        game.players[0].deck = vec!["T-PLAIN".into(); 8];
        let mut engine = Engine::new(game, &registry);
        let mut result = engine.act(Action::AdvancePhase);
        let mut pauses = 0;
        while result == StepResult::AwaitDecision && pauses < 64 {
            pauses += 1;
            let decision = engine.decision().expect("pending choice").clone();
            let serialized = serde_json::to_vec(&engine.snapshot()).expect("serialize");
            let restored = Engine::restore(
                serde_json::from_slice(&serialized).expect("deserialize"),
                &registry,
            );
            assert_eq!(restored.decision(), Some(&decision));
            let answer = match decision.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseCards { min, .. } => {
                    Answer::Indices((0..usize::from(min)).collect())
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected choice: {other:?}"),
            };
            let mut restored = restored;
            let resumed = restored.answer_choice(answer.clone());
            result = engine.answer_choice(answer);
            assert_eq!(resumed, result);
            assert_eq!(
                serde_json::to_value(restored.snapshot()).unwrap(),
                serde_json::to_value(engine.snapshot()).unwrap()
            );
            engine = restored;
        }
        assert_eq!(result, StepResult::Idle);
        assert!(pauses > 0);
        let board = engine.committed();
        assert_eq!(
            board.players[0]
                .battle
                .iter()
                .filter(|inst| inst.stack() == vec!["BT22-007".to_owned()])
                .count(),
            3
        );
        assert!(
            board.players[0]
                .battle
                .iter()
                .find(|inst| inst.iid == 8)
                .unwrap()
                .suspended
        );
        assert_eq!(board.memory, 4, "Akemi pays once for the played Digi-Eggs");
        assert_eq!(board.players[0].hand.len(), 1, "the paid effect draws once");
        assert_eq!(board.players[0].breeding[0].stack().len(), 8);
    }
}
