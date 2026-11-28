//! EX6-050 Feresmon（フェレスモン） — Digimon / Purple / Lv.5 / DP 6000 / play 6 / Ultimate / Virus / [Fallen Angel].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   ＜Blocker＞
//!   [When Digivolving] [On Deletion] If your opponent has 5 or fewer cards in their hand, gain 1
//!     memory. If they have 7 or more, they trash 1 card in their hand.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Your opponent may trash 1 card in their hand. If they didn't
//!     trash, you may play 1 level 3 purple Digimon card from your trash without paying the cost.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_050::OPP_TRASH_FORCED;
use crate::decision::prompt::catalog::ex6_050::OPP_TRASH_MAY;

fn hand_branch(ctx: &Ctx) -> RunResult {
    if ctx.game.hand_len(1 - ctx.controller) <= 5 {
        return Ok(Outcome::then_sequence(
            vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }],
            |ctx, _| trash_if_seven(ctx),
        ));
    }
    trash_if_seven(ctx)
}

fn trash_if_seven(ctx: &Ctx) -> RunResult {
    let opponent = 1 - ctx.controller;
    if ctx.game.hand_len(opponent) < 7 {
        return Ok(Outcome::Nothing);
    }
    let indices = ctx.pick_zone_cards_for_prompt(
        opponent,
        opponent,
        CardZone::Hand,
        CardFilter::any(),
        1,
        1,
        &OPP_TRASH_FORCED,
    )?;
    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
        player: opponent,
        indices,
    }]))
}

/// Inherited `[When Attacking][Once Per Turn]`: the opponent MAY trash 1 hand card; if they didn't,
/// YOU may play 1 Lv.3 purple Digimon from your trash for free.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    opponent_may_trash_else_play_purple_lv3(ctx, &OPP_TRASH_MAY)
}

pub static CARD: CardDef = CardDef {
    number: "EX6-050",
    name: "フェレスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [On Deletion] If your opponent has 5 or fewer cards in their hand, gain 1 memory. If they have 7 or more, they trash 1 card in their hand.",
                "【進化時】【消滅時】相手の手札が5枚以下なら、メモリー+1。相手の手札が7枚以上なら、相手は相手の手札を1枚破棄する。",
                "【進化時】【消滅時】若對方手牌在5張以下，記憶體+1。若對方手牌在7張以上，對方廢除對方手牌1張。",
                "【进化时】【消灭时】若对方持有的手牌不多于5张，则内存值+1。若对方持有7张或更多手牌，则对方丢弃其1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Your opponent may trash 1 card in their hand. If they didn't trash, you may play 1 level 3 purple Digimon card from your trash without paying the cost.",
                "【アタック時】[ターンに1回]相手は相手の手札を1枚破棄できる。破棄しなかったなら、自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】［每回合1次］對方可以廢除對方手牌1張。若沒有廢除，從我方廢卡區中，1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】[每回合1次]对方可以丢弃其1张手牌。若没有丢弃，则可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_branch(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_branch(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static P3: CardDef = CardDef {
        number: "T-P3",
        name: "Purplethree",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 Digimon Feresmon can digivolve over so its [When Digivolving] fires.
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.5 top so Feresmon's INHERITED [When Attacking] is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn structure_blocker() {
        assert!(
            CARD.properties.contains(&Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // [When Digivolving] with opponent at ≤5 hand: gain 1 memory.
    #[test]
    fn when_digivolving_le5_gains_memory() {
        let reg = Registry::new(vec![&CARD, &LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV4"]));
        g.players[0].hand = vec!["EX6-050".into()];
        g.players[1].hand = vec!["T-FILL".into(); 4]; // opponent ≤5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        // Digivolve cost 3 from memory 2 → -1, then +1 memory from the effect → 0.
        assert_eq!(e.committed().memory, 0, "gained 1 memory (≤5 branch)");
    }

    // [When Digivolving] with opponent at ≥7 hand: the OPPONENT trashes 1 of THEIR hand.
    #[test]
    fn when_digivolving_ge7_opponent_trashes() {
        let reg = Registry::new(vec![&CARD, &LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV4"]));
        g.players[0].hand = vec!["EX6-050".into()];
        g.players[1].hand = vec!["T-FILL".into(); 7]; // opponent ≥7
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            e.committed().players[1].hand.len(),
            6,
            "opponent trashed 1 (≥7 branch)"
        );
    }

    // A p0 [Main] Digimon whose effect deletes iid 1 — a Cause::Effect deletion that fires the
    // `[On Deletion]` box below.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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

    // effect[1] `[On Deletion]`: the SAME hand-size body as `[When Digivolving]`, but reached by the
    // deletion entry — the two tests above only ever enter through effect[0].
    #[test]
    fn on_deletion_le5_gains_memory() {
        let reg = Registry::new(vec![&CARD, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-050"])); // Feresmon — the deletion victim
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the [Main] deleter
        g.players[1].hand = vec!["T-FILL".into(); 4]; // opponent ≤5 → the gain-1-memory branch
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Feresmon was deleted"
        );
        assert_eq!(c.memory, 3, "the [On Deletion] ≤5 branch gained 1 memory");
    }

    // Inherited [When Attacking]: opponent DECLINES to trash → you play a Lv.3 purple from trash free.
    #[test]
    fn inherited_opponent_declines_you_play_from_trash() {
        let reg = Registry::new(vec![&CARD, &TOP, &P3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-050", "T-TOP"])); // Feresmon buried under a Lv.5 top
        g.players[0].trash = vec!["T-P3".into()]; // a Lv.3 purple in trash
        g.players[1].hand = vec!["T-FILL".into(); 2]; // opponent HAS a hand but will decline
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Opponent's may-trash: DECLINE (empty pick).
                DecisionKind::ChooseCards { min: 0, .. } if e.decision().unwrap().chooser == 1 => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "the Lv.3 purple was played from trash for free"
        );
    }

    // Inherited [When Attacking]: opponent TRASHES → the "if they didn't trash" play does NOT fire.
    #[test]
    fn inherited_opponent_trashes_no_play() {
        let reg = Registry::new(vec![&CARD, &TOP, &P3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-050", "T-TOP"]));
        g.players[0].trash = vec!["T-P3".into()];
        g.players[1].hand = vec!["T-FILL".into(); 2];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "opponent trashed 1 of their hand"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "no trash-play when the opponent trashed"
        );
    }
    #[test]
    fn inherited_fallback_reads_the_trash_report_for_both_cards() {
        let neo = crate::cards::card("EX6-051").unwrap();
        for (card, effect_index) in [(&CARD, 2), (neo, 3)] {
            for actual in [0, 1] {
                let reg = Registry::new(vec![card, &TOP, &P3, &FILL]);
                let mut g = Game::new();
                g.phase = Phase::Main;
                g.memory = 3;
                g.players[0]
                    .battle
                    .push(inst(1, &[card.number, TOP.number]));
                g.players[0].trash = vec![P3.number.into()];
                g.players[1].hand = vec![FILL.number.into()];
                let answers = [Answer::Indices(vec![0]), Answer::Indices(vec![0])];
                let ctx = (Ctx::test_new(
                    &g,
                    &reg,
                    Some(1),
                    Some(card.number.into()),
                    0,
                    crate::LiveEvent::TurnEnded,
                    When::WhenAttacking,
                    None,
                    None,
                    None,
                    &answers,
                    0,
                ))
                .test_activation();
                let crate::OutcomeData::ThenSequence { then, .. } =
                    card.effects[effect_index].test_run(&ctx).unwrap()
                else {
                    panic!("the selected trash must resolve before deciding the fallback");
                };
                let result = then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::counted(
                        crate::CountSubjectData::Cards,
                        actual,
                        actual == 1,
                    )]),
                )
                .unwrap();
                if actual == 0 {
                    assert!(
                        matches!(result, crate::OutcomeData::Sequence(ref ops)
                        if matches!(ops.as_slice(), [crate::OpData::PlayCardFromZone { .. }])),
                        "{}: no actual trash offers the fallback: {result:?}",
                        card.number
                    );
                } else {
                    assert!(matches!(result, crate::OutcomeData::Nothing));
                }
            }
        }
    }
}
