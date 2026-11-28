//! EX8-028 Skadimon（スカーディモン） — Digimon / Blue·Yellow / Lv.6 / DP 12000 / play cost 12 / Mega / Vaccine /
//!   [Ice-Snow]/[LIBERATOR].
//! Digivolve: Blue/Yellow Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Ice-Snow] trait: Cost 3.
//! [Effect]
//!   ＜Iceclad＞ ＜Barrier＞
//!   [When Digivolving] You may play 1 level 4 or lower [Ice-Snow] trait Digimon card from your hand
//!     without paying the cost. For each of your opponent's Digimon with no digivolution cards, add 1 to
//!     this effect's level maximum.
//!   [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 Digimon with no digivolution cards
//!     as the bottom security card, this Digimon unsuspends.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q3897 — the "place 1 Digimon with no digivolution cards as the bottom security card" cost may
//!           target EITHER player's Digimon (yours OR your opponent's).
//!
//! - digivolve: §4-24 printed Blue/Yellow Lv.5 = two single-colour OR lines; the special trait line
//!   "Lv.5 w/[Ice-Snow] trait: Cost 3" = a trait-scoped line, no colour gate.
//!
//! References: Q6042, §15-7, §15-7-2, §15-7-4, §15-7-5, §16-25, §16-35, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_028::PLAY_GATE;
use crate::decision::prompt::catalog::ex8_028::PLAY_PICK;
use crate::decision::prompt::catalog::ex8_028::SECURITY_PICK;
use crate::decision::prompt::catalog::ex8_028::UNSUSPEND_GATE;

/// The level maximum for effect[0]: base 4 + 1 per opponent battle-area Digimon with NO digivolution
/// cards (face-up field Digimon only).
fn play_level_cap(ctx: &Ctx) -> u8 {
    let opp = 1 - ctx.controller;
    let bonus = ctx
        .game
        .battle(opp)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
                && digivolution_card_count(ctx.game, inst.iid()) == 0
        })
        .count();
    4u8.saturating_add(u8::try_from(bonus).unwrap_or(u8::MAX))
}

/// `[When Digivolving]`: you may play 1 [Ice-Snow] Digimon from your hand free, level ≤ (4 + opp no-dv
/// Digimon count).
fn when_digivolving_play(ctx: &ActivationCtx) -> RunResult {
    let cap = play_level_cap(ctx);
    let p = ctx.controller;
    // Eligible hand cards: [Ice-Snow] Digimon with level ≤ cap.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().matches(|lv| lv <= cap)
                    && crate::card_query::catalog::ex8_028::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_idx, _)) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_idx,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[When Digivolving]`/`[When Attacking][OPT]`: by placing 1 no-dv Digimon (either side) as the bottom
/// security card, this Digimon unsuspends.
static PLACE_NO_DV_TO_SECURITY_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::FieldToSecurity {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(Filter::any_digimon())
                        .into_iter()
                        .filter(|iid| digivolution_card_count(ctx.game, iid) == 0)
                        .collect()
                },
                prompt: &SECURITY_PICK,
                auto_single: false,
            },
            top: false,
            face_up: false,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX8-028",
    name: "スカーディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24: the printed Blue/Yellow Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Ice-Snow] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["氷雪型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ICE_SNOW, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Iceclad, Property::Barrier],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By placing 1 Digimon with no digivolution cards as the bottom security card, this Digimon unsuspends.",
                "【進化時】【アタック時】[ターンに1回]進化元を持たないデジモン1体をセキュリティの下に置くことで、このデジモンをアクティブにする。",
                "【進化時】【攻擊時】［每回合1次］將1隻未持有進化元的數碼寶貝放置在安全區下面，並將此數碼寶貝置為活動狀態。",
                "【进化时】【攻击时】[每回合1次]可将1只没有进化源的数码宝贝置于安防区最下方，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 level 4 or lower [Ice-Snow] trait Digimon card from your hand without paying the cost. For each of your opponent's Digimon with no digivolution cards, add 1 to this effect's level maximum.",
                "【進化時】自分の手札から、特徴に「氷雪型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。進化元を持たない相手のデジモン1体ごとに、この効果のLv.上限+1。",
                "【進化時】從我方手牌中，1張擁有「冰雪型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。對方每有1隻未持有進化元的數碼寶貝，此效果的Lv.上限+1。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张拥有“冰雪型”特征且等级不高于Lv.4的数码宝贝卡牌。对方场上每存在1只没有进化源的数码宝贝，此效果的Lv.数值上限+1。",
            ),
        },
    ],
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &PLACE_NO_DV_TO_SECURITY_UNSUSPEND_STAGES,
        };
        &[
            // effect[0] [When Digivolving] play from hand with dynamic level cap.
            Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| when_digivolving_play(ctx),
                },
            ),
            // effect[1]/[2] [When Digivolving] / [When Attacking][OPT] place-to-security → unsuspend.
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Blue Lv.5 base to digivolve Skadimon from.
    static B5: CardDef = CardDef {
        number: "T-B5",
        name: "Bluefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An [Ice-Snow] Lv.4 Digimon (eligible for the base cap-4 play).
    static ICE4: CardDef = CardDef {
        number: "T-ICE4",
        name: "Icefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    // An [Ice-Snow] Lv.5 Digimon (eligible ONLY when the cap has risen to ≥5).
    static ICE5: CardDef = CardDef {
        number: "T-ICE5",
        name: "Icefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    // A NON-[Ice-Snow] Lv.3 (never eligible).
    static PLAIN3: CardDef = CardDef {
        number: "T-P3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 60;
        g
    }

    // effect[0] cap: base 4 (no opponent no-dv Digimon) → the Lv.4 is playable, the Lv.5 is NOT.
    #[test]
    fn play_cap_is_four_without_opp_no_dv() {
        let cap_seen = {
            let reg = Registry::new(vec![&CARD, &ICE4, &ICE5, &PLAIN3, &OPP, &UNDER]);
            let mut g = base_game();
            g.players[0].battle.push(inst(1, &["EX8-028"], false));
            g.players[0].hand = vec!["T-ICE5".into()]; // ONLY a Lv.5 → over the base cap 4
            // Opponent Digimon WITH a dv card → no cap bonus.
            g.players[1].battle.push(inst(10, &["T-U", "T-OPP"], false));
            let ctx = (Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("EX8-028".into()),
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
            ))
            .test_activation();
            let cap = play_level_cap(&ctx);
            // No eligible hand card (Lv.5 > cap 4) → the effect is a no-op (no prompt).
            assert!(
                matches!(
                    when_digivolving_play(&ctx).expect("no pause"),
                    crate::OutcomeData::Nothing
                ),
                "a Lv.5 hand card is over the base cap 4 → nothing playable"
            );
            cap
        };
        assert_eq!(cap_seen, 4, "cap is 4 with no opponent no-dv Digimon");
    }

    // effect[0] cap: TWO opponent Digimon with no dv cards → cap 4 + 2 = 6 → a Lv.5 [Ice-Snow] is now
    // playable. REVERT-PROOF for the +1-per-opp-no-dv computation and the free play.
    #[test]
    fn play_cap_rises_with_opp_no_dv() {
        let reg = Registry::new(vec![&CARD, &B5, &ICE5]);
        let mut g = base_game();
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["T-B5"], false)); // a Lv.5 base to digivolve onto
        g.players[0].hand = vec!["EX8-028".into(), "T-ICE5".into()];
        // TWO opponent Digimon with NO dv cards → cap 4 + 2 = 6.
        g.players[1].battle.push(inst(10, &["T-B5"], false));
        g.players[1].battle.push(inst(11, &["T-B5"], false));
        let mut e = Engine::new(g, &reg);
        // Digivolve Skadimon onto the Lv.5 base (hand idx 0) to fire [When Digivolving].
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut played_ice5 = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => {
                    played_ice5 = true;
                    e.answer_choice(Answer::Indices(vec![0])) // the lone eligible [Ice-Snow] Lv.5
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(played_ice5, "the Lv.5 [Ice-Snow] became eligible at cap 6");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ICE5".to_string()]),
            "the Lv.5 [Ice-Snow] was played for free"
        );
    }

    // effect[1] [When Digivolving]: placing a no-dv Digimon (either side) as the bottom security card
    // unsuspends Skadimon. REVERT-PROOF: the FieldToSecurity(bottom) + Unsuspend(self) both fire.
    #[test]
    fn place_no_dv_to_security_then_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-028"], true)); // suspended self
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // opponent no-dv Digimon (Q3897)
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-028".into()),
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
            &answers,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[1].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::FieldToSecurity {
                    iid: 10,
                    top: false,
                    ..
                }
            )),
            "the no-dv Digimon is placed as the BOTTOM security card, got {ops:?}"
        );
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::Unsuspend { iid: 1 })),
            "Skadimon unsuspends, got {ops:?}"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` driven through `Engine` — the sibling
    // builds a `Ctx` by hand, so the box never executed inside a run. Skadimon digivolves off a
    // SUSPENDED base (so it starts suspended and the payoff is real).
    #[test]
    fn when_digivolving_place_to_security_through_engine() {
        let reg = Registry::new(vec![&CARD, &B5, &PLAIN3, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-B5"], true)); // suspended Blue Lv.5 base
        g.players[0].hand = vec!["EX8-028".into()];
        g.players[0].deck = vec!["T-P3".into(); 2]; // §8-1-3 draw — NOT [Ice-Snow], so effect[0] idles
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // opponent no-dv Digimon (Q3897)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Optional(Some(Box::new(Answer::Iids(vec![10])))),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Skadimon unsuspended"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the no-dv Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].security.first().map(|s| s.card.as_str()),
            Some("T-OPP"),
            "…and became its owner's BOTTOM security card"
        );
    }

    // Box coverage: effect[2] `[When Attacking][OPT]` — the same body on the attack
    // trigger (declaring the attack suspends Skadimon, so the payoff applies).
    #[test]
    fn when_attacking_place_to_security_then_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-028"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the no-dv cost target
        g.players[1].security = vec!["T-U".into(), "T-U".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Skadimon unsuspended after declaring the attack"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the no-dv Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].security.first().map(|s| s.card.as_str()),
            Some("T-OPP"),
            "…and became its owner's BOTTOM security card"
        );
    }

    // §15-7-5: Skadimon being ALREADY unsuspended is the benefit's own precondition — it does not
    // close the offer. The gate is asked, and accepting it really pays the placement cost.
    #[test]
    fn the_gate_is_offered_when_already_unsuspended() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-028"], false)); // NOT suspended
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let no_answers: [Answer; 0] = [];
        let unanswered = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-028".into()),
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
            &no_answers,
            0,
        ))
        .test_activation();
        assert!(
            CARD.effects[1].test_run(&unanswered).is_err(),
            "the gate is still asked when the unsuspend would do nothing"
        );
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-028".into()),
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
            &answers,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[1].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::FieldToSecurity { iid: 10, .. })),
            "the cost really is paid, got {ops:?}"
        );
    }

    // effect[1] REVERT-PROOF: a no-dv candidate must EXIST — every field Digimon carrying dv cards → the
    // cost is unpayable → no-op (even though Skadimon is suspended).
    #[test]
    fn no_place_when_no_zero_dv_candidate() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-028"], true)); // suspended, but IT has 0 dv cards…
        // …however we exclude self implicitly? No — self IS a valid no-dv candidate target. To make the
        // pool empty, give Skadimon a dv card and the opponent a dv card.
        g.players[0].battle[0] = inst(1, &["T-U", "EX8-028"], true); // Skadimon now has 1 dv card
        g.players[1].battle.push(inst(10, &["T-U", "T-OPP"], false)); // opponent has 1 dv card
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-028".into()),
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
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no place-to-security when every field Digimon carries dv cards"
        );
    }
}
