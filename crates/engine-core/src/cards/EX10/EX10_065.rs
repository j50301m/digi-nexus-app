//! EX10-065 Yukio Oikawa（及川悠紀夫） — Tamer / Purple / play cost 4.
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When any of your Digimon with [Myotismon] in their names are played, by deleting this
//!     Tamer, 1 of those Digimon gains ＜Rush＞ for the turn. Then, gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5180 — the "Then, gain 1 memory" part rides the "by deleting this Tamer" cost: if you don't
//!   delete this Tamer, you can't gain the memory (the whole clause is one gated unit).
//!
//! References: §15-7, §6-2-1-1.

use crate::card_query::catalog::ex10_065 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex10_065::PLAYED_RUSH_PICK;

use crate::decision::prompt::catalog::ex10_065::DELETE_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// effect[1] `[All Turns]`: when your [Myotismon]-name Digimon is played, delete this Tamer to grant
/// it ＜Rush＞ for the turn and gain 1 memory.
fn on_myotismon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts { iid, player, .. } = play.receipt();
        // "one of YOUR Digimon with [Myotismon] in its name" — own side + the top name contains
        // [Myotismon] (field-name-override aware via `ctx.name_contains`, BT11-088 discipline).
        if *player != ctx.controller || !ctx.matches_name(iid, &query::NAME_CONTAINS_MYOTISMON) {
            return false;
        }
        true
    })
}

static ON_MYOTISMON_PLAYED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DELETE_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let subjects: Vec<Iid> = ctx
                .event
                .digimon_plays()
                .filter(|play| {
                    play.player == ctx.controller
                        && play.facts.as_ref().is_some_and(|facts| {
                            facts.matches_name(&query::NAME_CONTAINS_MYOTISMON)
                        })
                })
                .map(|play| play.iid.clone())
                .collect();
            let p = ctx.controller;

            let selected = pick_one_surviving_member(ctx, subjects, &PLAYED_RUSH_PICK)?;

            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: selected.into_iter().collect(),
                    keyword: Kw::Rush,
                    duration: Duration::ThisTurn,
                },
                Op::GainMemory {
                    player: p,
                    delta: 1,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-065",
    name: "及川悠紀夫",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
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
                "[All Turns] When any of your Digimon with [Myotismon] in their names are played, by deleting this Tamer, 1 of those Digimon gains ＜Rush＞ for the turn. Then, gain 1 memory.",
                "【お互いのターン】名称に「ヴァンデモン」を含む自分のデジモンが登場したとき、このテイマーを消滅させることで、ターン終了まで、そのデジモン1体は≪速攻≫を得る。その後、メモリー+1。",
                "【雙方回合】我方名稱包含「吸血魔獸」的數碼寶貝登場時，消滅此馴獸師，在回合結束前，其中1隻數碼寶貝獲得《速攻》。之後，記憶體+1。",
                "【双方的回合】当我方名称中包含“吸血魔兽”的数码宝贝登场时，可消灭此驯兽师，直到回合结束为止，其中的1只数码宝贝获得《速攻》效果。此后，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(on_myotismon_played_trigger)),
                stages: &ON_MYOTISMON_PLAYED_STAGES,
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

    // A [Myotismon]-name Digimon (arms the [All Turns] trigger + the ＜Rush＞ grant target).
    static MYOTISMON: CardDef = CardDef {
        number: "T-MYO",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A non-[Myotismon] Digimon (never triggers).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.card_type, CardType::Tamer);
        assert_eq!(CARD.play_cost, 4);
        assert_eq!(CARD.colors, &[Color::Purple]);
        assert_eq!(CARD.effects.len(), 3);
    }

    // [Start of Your Turn]: 2 memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["EX10-065"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // box #1 [All Turns] (real drive): actually playing a [Myotismon] from hand deletes this Tamer,
    // gives the played Digimon ＜Rush＞ for the turn, and gains 1 memory (Q5180 — all one gated unit).
    #[test]
    fn myotismon_played_real_deletes_tamer_grants_rush_and_memory() {
        let reg = Registry::new(vec![&CARD, &MYOTISMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6; // pays the play cost 6 → 0, then the effect's +1
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-065"])); // the Tamer
        g.players[0].hand = vec!["T-MYO".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)], // pay the delete-this-Tamer cost
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer was deleted as the cost"
        );
        assert!(
            crate::has_keyword(c, &reg, 100, Property::Rush),
            "the played [Myotismon] gained ＜Rush＞"
        );
        assert_eq!(c.memory, 1, "play cost 6 paid (6 → 0), then +1 memory");
    }

    // [All Turns]: your [Myotismon] played + yes gate → delete this Tamer, grant it ＜Rush＞, +1 memory.
    // Revert-proof: dropping the grant or the memory op fails the asserts.
    #[test]
    fn myotismon_played_deletes_tamer_grants_rush_and_memory() {
        let reg = Registry::new(vec![&CARD, &MYOTISMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-065"])); // the Tamer
        g.players[0].battle.push(stack_of(2, &["T-MYO"])); // the just-played [Myotismon]
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )]; // pay the delete cost
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-065".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 2,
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
            When::WhenPlayed,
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
                .any(|o| matches!(o, crate::OpData::Delete { iid: 1 })),
            "deletes this Tamer (the cost), got {ops:?}"
        );
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::GrantKeyword {
                    keyword: Kw::Rush,
                    ..
                }
            )),
            "grants the played [Myotismon] ＜Rush＞, got {ops:?}"
        );
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::GainMemory { delta: 1, .. })),
            "gains 1 memory, got {ops:?}"
        );
    }

    // [All Turns] Q5180: declining the delete cost → nothing (no memory, no grant; revert-proof gate).
    #[test]
    fn declining_delete_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &MYOTISMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-065"]));
        g.players[0].battle.push(stack_of(2, &["T-MYO"]));
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-065".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 2,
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
            When::WhenPlayed,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(matches!(
            CARD.effects[1].test_run(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // [All Turns] negative: a NON-[Myotismon] play never triggers (revert-proof name gate).
    #[test]
    fn non_myotismon_play_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-065"]));
        g.players[0].battle.push(stack_of(2, &["T-PLN"]));
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-065".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 2,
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
            When::WhenPlayed,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(matches!(
            {
                let effect = CARD
                    .effects
                    .iter()
                    .find(|effect| effect.when == When::WhenPlayed)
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
        ));
    }

    // [All Turns] negative: an OPPONENT's [Myotismon] play never triggers (own-side gate).
    #[test]
    fn opponent_myotismon_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &MYOTISMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-065"]));
        g.players[1].battle.push(stack_of(2, &["T-MYO"])); // opponent's [Myotismon]
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-065".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 2,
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
            When::WhenPlayed,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(matches!(
            {
                let effect = CARD
                    .effects
                    .iter()
                    .find(|effect| effect.when == When::WhenPlayed)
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
        ));
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-FOE"]));
        g.players[0].security = vec!["EX10-065".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-065")),
            "the Tamer played from security for free"
        );
    }
}
