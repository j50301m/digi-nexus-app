//! BT13-081 Porcupamon（ポキュパモン） — Digimon / Purple / Lv.4 / DP 3000 / play 4 / digivolve Purple 2 from Lv.3
//! Traits: Puppet · Form Champion · Attribute Virus
//! [Effect] [On Play][On Deletion] Delete 1 of your opponent's level 3 Digimon.
//! [Inherited] [End of Opponent’s Turn][Once Per Turn] ＜Draw 1＞. Then, trash 1 card in your hand.
//! [Security] (none)
//!
//! - `[On Play]` + `[On Deletion]` (one body, two `Effect`s): delete 1 chosen opponent Lv.3 Digimon
//!   (mandatory — a labeled pick; auto-confirm when a single candidate, none → skip).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_081::DELETE_PICK;

fn delete_opp_lv3(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().min_level(3).max_level(3));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-081",
    name: "ポキュパモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play][On Deletion] Delete 1 of your opponent's level 3 Digimon.",
                "【登場時】【消滅時】Lv.3の相手のデジモン1体を消滅させる。",
                "【登場時】【消滅時】消滅對方1隻Lv.3的數碼寶貝。",
                "【登场时】【消灭时】消灭对方1只Lv.3的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn][Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn][Once Per Turn] ＜Draw 1＞. Then, trash 1 card in your hand.",
                "【相手のターン終了時】[ターンに1回]≪1ドロー≫。その後、自分の手札を1枚破棄する。",
                "【對方回合結束時】［每回合1次］《1抽》。之後，廢除我方手牌1張。",
                "【对方的回合结束时】[每回合1次]《抽1张卡》。此后，丢弃我方的1张手牌。",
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
                run: |ctx| delete_opp_lv3(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_opp_lv3(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lvthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lvfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: delete an opponent's Lv.3 Digimon (a Lv.4 is not a valid target).
    #[test]
    fn on_play_deletes_opp_lv3() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-081".into()];
        g.players[1].battle.push(inst(10, &["T-LV3"]));
        g.players[1].battle.push(inst(11, &["T-LV4"])); // not a Lv.3 → never targeted
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.4 survived"
        );
    }

    // An opponent Option that deletes 1 of your Digimon (an effect-driven leave, drives On Deletion).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(t),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    // box1 [On Deletion]: Porcupamon being deleted also deletes an opponent's Lv.3 Digimon.
    #[test]
    fn on_deletion_deletes_opp_lv3() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's Deleter targets p0's Porcupamon
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-081"]));
        g.players[1].hand = vec!["T-DEL".into()];
        g.players[1].battle.push(inst(10, &["T-LV3"])); // the [On Deletion] target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // Deleter targets Porcupamon
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // On Deletion targets the opp Lv.3
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Porcupamon was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opp Lv.3 was deleted by the On Deletion box"
        );
    }

    // box2 [Inherited][End of Opponent's Turn]: Porcupamon buried under the stack top draws 1 then
    // trashes 1 when the opponent's turn ends.
    #[test]
    fn inherited_end_of_opponent_turn_draws_then_trashes() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV3, &TOP]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's (p1's) turn, about to end
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-081", "T-TOP"])); // buried under the top
        g.players[0].hand = vec!["T-LV3".into()]; // a hand card to trash
        g.players[0].deck = vec!["T-LV3".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // p1 passes → p1's turn ends
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Pass also crosses into p0's own turn start, which draws 1 more (the standard turn-start
        // draw) — so the net here is +1, not 0: hand_before +1(effect draw) −1(effect trash)
        // +1(turn-start draw) = hand_before + 1.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "the inherited box drew 1 then trashed 1, and p0's own turn then drew its usual 1"
        );
        assert!(
            !c.players[0].trash.is_empty(),
            "a hand card was trashed by the inherited box"
        );
    }
}
