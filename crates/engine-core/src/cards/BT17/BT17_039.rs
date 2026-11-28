//! BT17-039 ShineGreymon（シャイングレイモン） — Digimon / Yellow / Lv.6 / DP 11000 / play 11 / digivolve Yellow 3 from
//!   Lv.5 / Mega / Vaccine / [Light Dragon].
//! Effect: [When Digivolving] You may play 1 [Marcus Damon] from your hand without paying the cost.
//!         [All Turns] [Once Per Turn] When this Digimon would leave the battle area by an
//!           opponent's effect, by returning 1 of your yellow Tamers to the hand, prevent it from
//!           leaving.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-7.

use crate::card_query::catalog::bt17_039 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_039::PLAY_MARCUS_GATE;
use crate::decision::prompt::catalog::bt17_039::PLAY_MARCUS_PICK;
use crate::decision::prompt::catalog::bt17_039::RETURN_TAMER_GATE;
use crate::decision::prompt::catalog::bt17_039::RETURN_TAMER_PICK;

// [When Digivolving]: you may play 1 [Marcus Damon] from your hand for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_MARCUS_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_MARCUS_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// The controller's yellow Tamers in play (the §15-7 cost candidates — returning to hand).
fn own_yellow_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
        })
        .map(|i| i.iid())
        .collect()
}

// W6 [All Turns][Once Per Turn] (When::WouldLeave): prevent an opponent-effect leave by returning
// 1 of your yellow Tamers to the hand.
static WOULD_LEAVE_BY_OPPONENT_EFFECT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave {
            iid,
            by_player,
            battle,
            ..
        } = ctx.event.clone()
        else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // SELF-replacement only
        }
        // "by an opponent's effect".
        if battle || by_player != Some(1 - ctx.controller) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_TAMER_GATE),
        payment: CostPlan::One(CostPart::ReturnFieldToHand {
            candidates: own_yellow_tamers,
            prompt: &RETURN_TAMER_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT17-039",
    name: "シャイングレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::LIGHT_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 [Marcus Damon] from your hand without paying the cost.",
                "【進化時】自分の手札から、「大門大」1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張「大門大」不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张“大门大”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area by an opponent's effect, by returning 1 of your yellow Tamers to the hand, prevent it from leaving.",
                "【お互いのターン】[ターンに1回]このデジモンが相手の効果でバトルエリアを離れるとき、黄の自分のテイマー1体を手札に戻すことで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因對方的效果即將離開戰鬥區時，將我方1隻黃色馴獸師放回手牌，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因对方的效果将要离开战斗区时，可将我方的1张黄色驯兽师放回到手牌中，并使此数码宝贝不会离开。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_LEAVE_BY_OPPONENT_EFFECT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "ライズグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static MARCUS: CardDef = CardDef {
        number: "T-MARC",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static YT: CardDef = CardDef {
        number: "T-YT",
        name: "Yellowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Option that bounces 1 of YOUR Digimon to hand (an opponent-effect leave).
    // Colourless ⇒ no §4-22 colour requirement to satisfy (the user has no field card here).
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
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
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(t),
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: yes → play [Marcus Damon] from hand for free.
    #[test]
    fn when_digivolving_plays_marcus_free() {
        let reg = Registry::new(vec![&CARD, &LV5, &MARCUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"])); // Lv.5 source
        g.players[0].hand = vec!["BT17-039".into(), "T-MARC".into()];
        g.players[0].deck = vec!["T-L5".into(); 3];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MARC")),
            "Marcus played for free"
        );
        assert_eq!(
            c.memory,
            5 - 3,
            "only the digivolve cost 3; the Marcus play was free"
        );
    }

    // W6: an opponent bounce is prevented by returning a yellow Tamer to the hand.
    #[test]
    fn prevents_opponent_effect_leave_by_returning_yellow_tamer() {
        let reg = Registry::new(vec![&CARD, &YT, &FILLER, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — they bounce
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-039"]));
        g.players[0].battle.push(inst(2, &["T-YT"])); // a yellow Tamer to return as cost
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the bounce target = ShineGreymon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // return the Tamer
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "ShineGreymon didn't leave (W6 paid)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the yellow Tamer was returned"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YT"),
            "the Tamer went to hand"
        );
    }

    // Regression: "1 of your yellow Tamers" is the Tamer's CURRENT colour. A printed-blue
    // Tamer an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Tamer — it can pay the
    // W6 cost and the leave is prevented. (The printed read answered "blue": unpayable, it left.)
    #[test]
    fn a_tamer_that_is_yellow_only_by_effect_can_pay_the_w6_cost() {
        static BT: CardDef = CardDef {
            number: "T-BT",
            name: "Bluetamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BT, &FILLER, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-039"]));
        let mut tamer = inst(2, &["T-BT"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer is yellow NOW ⇒ the W6 cost was payable ⇒ ShineGreymon stayed"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-BT"));
    }

    // W6 with no yellow Tamer: the cost is unpayable → the bounce goes through.
    #[test]
    fn no_yellow_tamer_leave_proceeds() {
        let reg = Registry::new(vec![&CARD, &FILLER, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-039"]));
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "ShineGreymon left — no Tamer to pay"
        );
    }
}
