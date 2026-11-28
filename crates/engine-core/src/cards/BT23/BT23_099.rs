//! BT23-099 The Sistermon Sisters Training Gym（シスタモン姉妹のトレーニングジム） — Option / White / play cost 2 / [CS].
//! [Effect]
//!   While you have a Digimon with [Huckmon] in its name on the field, you can ignore this card's
//!     color requirements.
//!   [Main] ＜Draw 1＞. Then, place this card in the battle area.
//!   [Your Turn] When any of your Digimon digivolve into a Digimon with [Huckmon] or [Jesmon] in its
//!     name, ＜Delay＞.
//!     ・You may play 1 card with [Sistermon] in its name from your hand or trash without paying
//!       the cost.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] You may play 1 card with [Sistermon] in its name from your hand or trash
//!   without paying the cost. Then, place this card in the battle area.
//! Q&A: Q5387.

use crate::card_query::catalog::bt23_099 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_099::DELAY_GATE;
use crate::decision::prompt::catalog::bt23_099::SEC_GATE;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    card.is_digimon() && card.matches_name(&query::NAME_CONTAINS_HUCKMON)
}

/// "1 card with [Sistermon] in its name" — the free-play target (any card type).
fn sistermon_card(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// effect[0] `[Main]`: ＜Draw 1＞, then place this Option in battle.
fn main_draw_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// effect[1] `[Your Turn]` triggered ＜Delay＞: your Digimon digivolved into a [Huckmon]/[Jesmon]
/// name → trash this Option, then optionally play 1 [Sistermon]-name card free.
const DELAY_PLAY_SISTERMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        // "any of YOUR Digimon digivolve into a Digimon with [Huckmon] or [Jesmon] in its name".
        if crate::find_instance(ctx.game, &iid).is_none_or(|(owner, _)| owner != ctx.controller) {
            return false;
        }
        if !(ctx.matches_name(&iid, &query::NAME_CONTAINS_HUCKMON)
            || ctx.matches_name(&iid, &query::NAME_CONTAINS_JESMON))
        {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|i| i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // §16-17: this gate chooses the trash cost. The optional play is chosen after payment.
        // §15-7-5 leaves the [Sistermon] pool to the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            play_one_card_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], sistermon_card)
        }),
    }),
};

/// effect[2] `[Security]`: optionally play 1 [Sistermon]-name card from hand or trash for free,
/// then place this Option in battle.
fn security_play_place(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        sistermon_card,
        &SEC_GATE,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-099",
    name: "シスタモン姉妹のトレーニングジム",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::CS],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Draw 1＞. Then, place this card in the battle area.",
                "【メイン】≪1ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】《1抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】《抽1张卡》。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 card with [Sistermon] in its name from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【セキュリティ】自分の手札/トラッシュから、名称に「シスタモン」を含むカード1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方手牌/廢卡區中，1張名稱包含「修女獸」的卡片不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张名称中包含“修女兽”的卡牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon digivolve into a Digimon with [Huckmon] or [Jesmon] in its name, ＜Delay＞.・You may play 1 card with [Sistermon] in its name from your hand or trash without paying the cost.",
                "【自分のターン】自分のデジモンが名称に「ハックモン」/「ジエスモン」を含むデジモンに進化したとき、≪ディレイ≫。・自分の手札/トラッシュから、名称に「シスタモン」を含むカード1枚をコストを支払わずに登場できる。",
                "【我方回合】我方數碼寶貝進化成名稱包含「哈克獸」/「傑斯獸」的數碼寶貝時，《延遲》。・從我方手牌/廢卡區中，1張名稱包含「修女獸」的卡片不需耗費消耗值即可登場。",
                "【我方的回合】当我方数码宝贝进化成名称中包含“哈克兽”/“杰斯兽”的数码宝贝时，《延迟》。\n·可以从我方的手牌/废弃区中，不支付费用登场1张名称中包含“修女兽”的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_place(ctx),
        }),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PLAY_SISTERMON_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUCK_FIELD: CardDef = CardDef {
        number: "T-SHK",
        name: "セイバーハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SISTER: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "ThreeMon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 with [Huckmon] in its name (digivolves from a red Lv.3, cost 2).
    static HUCK4: CardDef = CardDef {
        number: "T-HK4",
        name: "バオハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] with the colour waiver: no white card in play, but a [Huckmon]-named Digimon → the use
    // is legal; ＜Draw 1＞ and the Option is placed.
    #[test]
    fn main_draws_and_places_with_huckmon_waiver() {
        let reg = Registry::new(vec![&CARD, &HUCK_FIELD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SHK"])); // [Huckmon] name → waiver (no white card)
        g.players[0].hand = vec!["BT23-099".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let use_opt = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&use_opt),
            "the [Huckmon]-name waiver satisfies the colour requirement"
        );
        let mut r = e.act(use_opt);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 1＞ took a deck card");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "used the Option (-1), drew 1 (+1)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-099")),
            "the Option placed in battle"
        );
    }

    // [Your Turn] ＜Delay＞: digivolving into a [Huckmon]-named Digimon → trash the Option, play a
    // [Sistermon] card from the trash for free.
    #[test]
    fn delay_plays_sistermon_on_huckmon_digivolve() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &SISTER, &L3, &HUCK4, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 10;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(1, &["BT23-099"]).with_effect_placement()); // placed a previous turn (lock clear)
            g.players[0].battle.push(inst(2, &["T-L3"])); // the digivolve source
            g.players[0].hand = vec!["T-HK4".into()];
            g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
            g.players[0].trash = vec!["T-SIS".into()];
            let mut e = Engine::new(g, &reg);
            let mut saw_benefit = false;
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            });
            let mut saw_gate = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                let d = e.decision().expect("d");
                if crate::card_test_choices::has_offered_selection(&e)
                    && (d
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE))
                {
                    saw_gate = true;
                }
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&DELAY_GATE) =>
                    {
                        saw_gate = true;
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        saw_benefit = true;
                        assert!(e.game().players[0].trash.iter().any(|x| x == "BT23-099"));
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert!(
                saw_gate,
                "the ＜Delay＞ gate was offered on the [Huckmon] digivolve"
            );
            assert_eq!(r, StepResult::Idle);
            assert!(
                saw_benefit,
                "the optional benefit was offered after payment"
            );
            let c = e.committed();
            assert!(c.players[0].trash.iter().any(|x| x == "BT23-099"));
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. }))
            );
            if accept {
                assert!(
                    c.players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().map(String::as_str) == Some("T-SIS")),
                    "the [Sistermon] card was played from the trash"
                );
                assert!(
                    c.players[0]
                        .trash
                        .iter()
                        .any(|card| card.number() == &"BT23-099".to_string()),
                    "the ＜Delay＞ trashed the Option"
                );
            } else {
                assert!(c.players[0].trash.iter().any(|x| x == "T-SIS"));
                assert!(
                    !c.players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == "T-SIS"))
                );
            }
        }
    }

    // §15-7-5 + Q3663: the pool is read on the board the §16-17 trash left, so "no [Sistermon] in
    // hand or trash" at trigger time is not a reason to withhold the offer — this Option's own name
    // contains [Sistermon], so paying puts the candidate into the trash the play then reads.
    #[test]
    fn the_delay_gate_is_offered_with_no_sistermon() {
        let reg = Registry::new(vec![&CARD, &SISTER, &L3, &HUCK4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-099"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-L3"]));
        g.players[0].hand = vec!["T-HK4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["BT23-099".to_string()],
                        "the card the §16-17 cost just trashed is the play candidate (Q3663)"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle, "the run finished");
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered with no [Sistermon] in hand or trash"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — the Option left the battle area"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Box coverage: the pure test below never applies its ops through the engine, so it
    // leaves no trace attribution — drive the box end-to-end via a real security check.
    #[test]
    fn security_body_plays_and_places_full_engine() {
        let reg = Registry::new(vec![&CARD, &SISTER, &L3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-L3"]));
        g.players[0].hand = vec!["T-SIS".into()];
        g.players[0].security = vec!["BT23-099".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIS")),
            "the [Sistermon] card was played from the hand for free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-099")),
            "the Option was placed in the battle area"
        );
    }

    // [Security] body: play a [Sistermon] from the hand for free, then place the Option in battle.
    #[test]
    fn security_body_plays_and_places() {
        let reg = Registry::new(vec![&CARD, &SISTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].hand = vec!["T-SIS".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("BT23-099".into()),
            0,
            // `security_play_place` ignores the event payload; a plain event keeps the test simple.
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::Security,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match security_play_place(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter().any(|op| matches!(
                        op,
                        crate::OpData::PlayCardFromZone {
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            ..
                        }
                    )),
                    "plays the [Sistermon] for free, got {ops:?}"
                );
                assert!(
                    ops.iter()
                        .any(|op| matches!(op, crate::OpData::PlaceThisOptionInBattle)),
                    "then places this Option in battle, got {ops:?}"
                );
            }
            _ => panic!("expected ops"),
        }
    }
}
