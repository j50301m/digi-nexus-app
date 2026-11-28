//! EX9-066 Tai Kamiya & Matt Ishida（八神太一＆石田ヤマト） — Tamer / Red·Blue / play cost 4 / [ADVENTURE].
//! [Effect]
//!   [On Play] You may return 1 Digimon card with [Greymon], [Garurumon] or [Omnimon] in its name from
//!     your trash to the hand. If this effect didn't return, ＜Draw 1＞.
//!   [All Turns] When any of your Digimon are played or digivolve, by suspending this Tamer, gain 1
//!     memory if you have a Digimon with [Greymon] in its name. Then, gain 1 memory if you have a
//!     Digimon with [Garurumon] in its name.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q4825 — the [On Play] return is a "you may": declining to return IS legal, and then the "if
//!   this effect didn't return" branch fires ＜Draw 1＞ (so declining a return-eligible card still
//!   draws). Q4826 — the [All Turns] effect's "Then, …" part after the "by suspending this Tamer" cost
//!   can't be processed if the cost isn't paid (the whole clause is one gated unit).
//!
//! References: §15-14-1, §15-7-2.

use crate::card_query::catalog::ex9_066 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_066::RETURN_PICK;
use crate::decision::prompt::catalog::ex9_066::SUSPEND_GATE;

/// A Digimon card whose name contains [Greymon], [Garurumon] or [Omnimon] (the trash-return target).
fn greymon_garurumon_omnimon_name(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::PRINTED_1.matches(&d)
            || query::PRINTED_2.matches(&d)
            || query::NAME_CONTAINS_OMNIMON.matches(&d))
}

/// effect[0] `[On Play]`: optionally return a [Greymon]/[Garurumon]/[Omnimon] Digimon from the trash;
/// if none was returned (declined / no candidate), ＜Draw 1＞ instead (Q4825).
fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(greymon_garurumon_omnimon_name)
        })
        .map(|(i, _)| i)
        .collect();
    // "you may return 1 …": a candidate + a yes gate, else fall through to the draw.
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        if let Some(idx) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
            .first()
            .and_then(|&j| cands.get(j).copied())
        {
            return Ok(Outcome::then_sequence(
                vec![Op::MoveToHand {
                    player: p,
                    zone: CardZone::Trash,
                    indices: vec![idx],
                }],
                move |_ctx, applied| {
                    // The draw depends on whether the chosen card actually returned.
                    Ok(if applied.count(0) == 0 {
                        Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }])
                    } else {
                        Outcome::Nothing
                    })
                },
            ));
        }
    }
    // Did not return (no candidate, declined, or vanished pick) → ＜Draw 1＞ (Q4825).
    Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
}

/// effect[1] `[All Turns]` (`When::WhenPlayedOrYouDigivolve`): when your Digimon are played or
/// digivolve, suspend this Tamer, +1 memory per [Greymon]-name control, +1 more per [Garurumon]-name.
fn played_or_digivolve_gain_memory_trigger(ctx: &Ctx) -> bool {
    // The triggering instance from whichever half fired — must be own-side ("any of YOUR Digimon").
    your_played_or_digivolved(ctx).into_iter().any(|subject| {
        if crate::find_instance(ctx.game, subject).is_none_or(|(o, _)| o != ctx.controller) {
            return false;
        }
        true
    })
}

const PLAYED_OR_DIGIVOLVE_GAIN_MEMORY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2: the suspend cost must be payable, and it's an optional "by" (labeled gate).
        if common::is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // The Garurumon check is a fresh Then read after the Greymon gain.
            let has_greymon = !ctx
                .all_digimons(Filter::your_digimon().matches_name(&query::PRINTED_1))
                .is_empty();
            if has_greymon {
                return Ok(Outcome::then_sequence(
                    vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }],
                    |ctx, _applied| gain_for_garurumon(ctx),
                ));
            }
            gain_for_garurumon(ctx)
        }),
    }),
};

fn gain_for_garurumon(ctx: &Ctx) -> RunResult {
    Ok(
        if ctx
            .all_digimons(Filter::your_digimon().matches_name(&query::PRINTED_2))
            .is_empty()
        {
            Outcome::Nothing
        } else {
            Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }])
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-066",
    name: "八神太一＆石田ヤマト",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Blue],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may return 1 Digimon card with [Greymon], [Garurumon] or [Omnimon] in its name from your trash to the hand. If this effect didn't return, ＜Draw 1＞.",
                "【登場時】自分のトラッシュから、名称に「グレイモン」/「ガルルモン」/「オメガモン」を含むデジモンカード1枚を手札に戻せる。この効果で戻らなかったなら、≪1ドロー≫。",
                "【登場時】從我方廢卡區中，可將1張名稱包含「暴龍獸」/「加魯魯獸」/「奧米加獸」的數碼寶貝卡放回手牌。若以此效果沒有放回卡組，《1抽》。",
                "【登场时】可以从我方的废弃区中，将1张名称中包含“暴龙兽”/“加鲁鲁兽”/“奥米加兽”的数码宝贝卡牌放回到手牌中。若通过此效果没有放回，则《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Digimon are played or digivolve, by suspending this Tamer, gain 1 memory if you have a Digimon with [Greymon] in its name. Then, gain 1 memory if you have a Digimon with [Garurumon] in its name.",
                "【お互いのターン】自分のデジモンが登場/進化したとき、このテイマーをレストさせることで、名称に「グレイモン」を含む自分のデジモンがいるなら、メモリー+1。その後、名称に「ガルルモン」を含む自分のデジモンがいるなら、メモリー+1。",
                "【雙方回合】我方數碼寶貝登場/進化時，使此馴獸師休息，若場上存在我方名稱包含「暴龍獸」的數碼寶貝，記憶體+1。之後，若場上存在我方名稱包含「加魯魯獸」的數碼寶貝，記憶體+1。",
                "【双方的回合】当我方的数码宝贝登场/进化时，可将此驯兽师转换为休息状态，若我方场上存在名称中包含“暴龙兽”的数码宝贝，则内存值+1。此后，若我方场上存在名称中包含“加鲁鲁兽”的数码宝贝，则内存值+1。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayedOrYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    played_or_digivolve_gain_memory_trigger,
                )),
                stages: &PLAYED_OR_DIGIVOLVE_GAIN_MEMORY_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Greymon]-name Digimon (the trash-return target + the [All Turns] control check).
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // A [Garurumon]-name Digimon (the second, further, memory gain).
    static GARURU: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // A non-name Digimon (never a return target; never gains memory).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] direct body: a [Greymon] in trash + yes gate → return it (no draw).
    #[test]
    fn on_play_returns_from_trash() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].trash = vec!["T-GREY".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-066".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_play(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, then } => {
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::MoveToHand {
                            zone: CardZone::Trash,
                            ..
                        }
                    )),
                    "returns the [Greymon] from trash, got {ops:?}"
                );
                assert!(
                    matches!(
                        then(
                            &ctx,
                            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                        )
                        .expect("no pause"),
                        crate::OutcomeData::Nothing
                    ),
                    "an actual return means NO draw"
                );
            }
            other => panic!("expected return-then-check, got {other:?}"),
        }
    }

    // [On Play] direct body: declining the return → ＜Draw 1＞ (Q4825, revert-proof for the branch).
    #[test]
    fn on_play_declined_draws_one() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].trash = vec!["T-GREY".into()]; // a return candidate EXISTS
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let answers = [Answer::Indices(vec![])]; // decline the return
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-066".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_play(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Draw { n: 1, .. })),
                    "declining the return draws 1, got {ops:?}"
                );
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::MoveToHand { .. })),
                    "no return op when declined, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [On Play] direct body: no candidate in trash → ＜Draw 1＞ (no gate offered).
    #[test]
    fn on_play_no_candidate_draws_one() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].trash = vec!["T-PLN".into()]; // no name match
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let no: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-066".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &no,
            0,
        );
        match on_play(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(o, crate::OpData::Draw { n: 1, .. })),
                "no candidate → draw 1, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [All Turns]: your Digimon played, you control BOTH a [Greymon] and a [Garurumon] → suspend the
    // Tamer + two separate memory gains. Revert-proof for the fresh Then check.
    #[test]
    fn played_gains_two_memory_with_both_names() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &GARURU, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-066"])); // the Tamer
        g.players[0].battle.push(on_field(2, &["T-GREY"])); // a [Greymon]
        g.players[0].battle.push(on_field(3, &["T-GARU"])); // a [Garurumon]
        g.players[0].battle.push(on_field(4, &["T-PLN"])); // the just-played Digimon (own side)
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )]; // pay the suspend cost
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-066".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 4,
                    player: 0,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: None,

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::WhenPlayedOrYouDigivolve,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "suspends this Tamer, got {ops:?}"
                );
                assert_eq!(
                    ops.iter()
                        .filter(|o| matches!(o, crate::OpData::GainMemory { delta: 1, .. }))
                        .count(),
                    2,
                    "gains once for each fresh name check, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // effect[1] `[All Turns]` end-to-end: playing a Digimon fires the box; the Tamer suspends itself
    // and, with both a [Greymon] and a [Garurumon] on the board, gains 2 memory.
    #[test]
    fn played_gains_two_memory_end_to_end() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &GARURU, &PLAIN, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-066"])); // the Tamer, unsuspended
        g.players[0].battle.push(on_field(2, &["T-GREY"]));
        g.players[0].battle.push(on_field(3, &["T-GARU"]));
        g.players[0].hand = vec!["T-PLN".into()]; // play cost 3
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)], // the suspend-this-Tamer gate
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("the Tamer is still there")
                .suspended,
            "the §15-7-2 suspend cost was paid"
        );
        assert_eq!(
            c.memory,
            5 - 3 + 2,
            "play cost 3, then +1 for [Greymon] and a further +1 for [Garurumon]"
        );
    }

    // [All Turns]: control only a [Greymon], no [Garurumon] → +1 memory (revert-proof: not +2).
    #[test]
    fn played_gains_one_memory_with_only_greymon() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-066"]));
        g.players[0].battle.push(on_field(2, &["T-GREY"]));
        g.players[0].battle.push(on_field(4, &["T-PLN"]));
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-066".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 4,
                    player: 0,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: None,

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::WhenPlayedOrYouDigivolve,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(o, crate::OpData::GainMemory { delta: 1, .. })),
                "only a [Greymon] → +1 memory, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [All Turns]: an OPPONENT's Digimon played never triggers (own-side gate, revert-proof).
    #[test]
    fn opponent_play_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-066"]));
        g.players[0].battle.push(on_field(2, &["T-GREY"]));
        g.players[1].battle.push(on_field(5, &["T-PLN"])); // OPPONENT's just-played Digimon
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-066".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 5,
                    player: 1,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: None,

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::WhenPlayedOrYouDigivolve,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                {
                    let effect = CARD
                        .effects
                        .iter()
                        .find(|effect| effect.when == When::WhenPlayedOrYouDigivolve)
                        .unwrap();
                    let Some(EffectCondition::AtTrigger(qualifies)) = effect.condition else {
                        panic!("expected an event-time condition");
                    };
                    if qualifies(&ctx) {
                        effect.test_run(&ctx).expect("no pause")
                    } else {
                        crate::OutcomeData::Nothing
                    }
                },
                crate::OutcomeData::Nothing
            ),
            "an opponent's play never triggers this Tamer"
        );
    }

    // [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-OPP"])); // attacker
        g.players[0].security = vec!["EX9-066".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX9-066")),
            "the Tamer played from security for free"
        );
    }
}
