//! EX4-022 ZeedGarurumon（ズィードガルルモン） — Digimon / Blue / Lv.6 / DP 12000 / play cost 12 / Mega / Data /
//!   [Cyborg]. Digivolve: Blue 4 from Lv.5.
//! [Effect]
//!   [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the hand. Then, if
//!     they have 8 or more cards in their hand, return 1 of their level 6 or higher Digimon to the
//!     hand.
//!   [All Turns] [Once Per Turn] When an effect adds cards to your opponent's hand, if you have a
//!     Tamer, return 1 of your opponent's level 3 Digimon to the hand.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3462 — the first return can itself push the opponent's hand to 8, and the "Then, if 8 or
//!   more" clause STILL activates (the count is read AFTER the first return applies).
//!
//! - digivolve: single printed Blue Lv.5 line.
//! - effect[0] `[When Digivolving]`: (1) bounce 1 opponent Lv.≤4 Digimon as step 1 of an
//!   `Outcome::then_sequence`; (2) "Then, if 8 or more" — Q3462 puts the check AFTER (1), so the continuation
//!   counts the REAL hand (§15-8-3-7 state at processing time). Adding +1 to the pre-op count instead
//!   assumed the return always lands: `<can't be returned by effects>`, an opponent-effect immunity,
//!   or a §15-8-5 would-leave prevention each leave the card on the field, and the projection then
//!   read "8 or more" for a hand still holding 7. If ≥8, bounce 1 opponent Lv.≥6.
//! - effect[1] `[All Turns][Once Per Turn]` = `When::OpponentCardAddedToHand` (M8 broadcast, scanned
//!   on the hand-grower's OPPONENT's field — i.e. ZeedGarurumon's controller): if you have a Tamer
//!   in play, bounce 1 opponent Lv.3 Digimon (mandatory). OPT-throttled (Q1998: one add at a time).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_022::BOUNCE_LV3;
use crate::decision::prompt::catalog::ex4_022::BOUNCE_LV4;
use crate::decision::prompt::catalog::ex4_022::BOUNCE_LV6;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // (1) bounce 1 opponent Lv.≤4 Digimon.
    let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &BOUNCE_LV4)?
    else {
        // No Lv.≤4 to return: nothing to wait for, so step 2 is the whole run (it still reads the
        // live hand, which is what it always was in this branch).
        return opp_hand_at_least_eight(ctx, opp);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ReturnToHand { iid }],
        move |ctx, _applied| opp_hand_at_least_eight(ctx, opp),
    ))
}

/// "Then, if they have 8 or more cards in their hand, return 1 of their level 6 or higher Digimon to
/// the hand" — counted on the hand the first return really produced (Q3462 puts the check after it;
/// §15-8-3-7 makes "they have 8 or more" the state at processing time, not the state this effect
/// intended). A blocked return never reaches the hand, and this clause must then read the smaller
/// number.
fn opp_hand_at_least_eight(ctx: &Ctx, opp: Pid) -> RunResult {
    let hand_len = ctx.game.hand_len(opp);
    if hand_len < 8 {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().min_level(6), false, &BOUNCE_LV6)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]))
}

/// Whether `ctx.controller` has a Tamer in the battle area.
fn controller_has_tamer(ctx: &Ctx) -> bool {
    ctx.game
        .battle(ctx.controller)
        .any(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
}

/// `[All Turns][Once Per Turn]`: an effect grew the opponent's hand → if you have a Tamer, bounce 1
/// opponent Lv.3 Digimon.
fn opponent_hand_grew(ctx: &Ctx) -> RunResult {
    if !controller_has_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &BOUNCE_LV3,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX4-022",
    name: "ズィードガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】［每回合1次］",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an effect adds cards to your opponent's hand, if you have a Tamer, return 1 of your opponent's level 3 Digimon to the hand.",
                "【お互いのターン】[ターンに1回]相手の手札が効果で増えたとき、自分のテイマーがいるなら、Lv.3の相手のデジモン1体を手札に戻す。",
                "【雙方回合】［每回合1次］對方的手牌因效果增加時，若場上存在我方馴獸師，將對方1隻Lv.3的數碼寶貝放回手牌。",
                "【双方的回合】［每回合1次］当对方的手牌因效果而增加时，若我方的场上存在驯兽师，则将对方1只Lv.3的数码宝贝放回到其手牌中。",
            ),
        },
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
                "[When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the hand. Then, if they have 8 or more cards in their hand, return 1 of their level 6 or higher Digimon to the hand.",
                "【進化時】Lv.4以下の相手のデジモン1体を手札に戻す。その後、相手の手札が8枚以上なら、Lv.6以上の相手のデジモン1体を手札に戻す。",
                "【進化時】將對方1隻Lv.4以下的數碼寶貝放回手牌。之後，若對方手牌8張以上時，將對方1隻Lv.6以上的數碼寶貝放回手牌。",
                "【进化时】将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。此后，若对方持有8张或更多手牌，则将对方1只Lv.6或更高等级的数码宝贝放回到其手牌中。",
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
        Effect::new(
            When::OpponentCardAddedToHand,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opponent_hand_grew(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Op4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.4 that can't be returned by effects (ST13-14 / BT3-105 family): `Op::ReturnToHand`
    // reports no move for it, so it never reaches the opponent's hand.
    static OPP4_UNRETURNABLE: CardDef = CardDef {
        number: "T-OPP4U",
        name: "Op4Unretmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_pctx| {
                vec![Modifier::Immune(Immunity::ReturnByEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Op6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Op3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: bounce a Lv.4; opponent then at 8 cards → the second clause bounces a Lv.6.
    #[test]
    fn digivolve_bounces_lv4_then_lv6_at_eight() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP4, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX4-022".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(inst(2, &["T-OPP4"]));
        g.players[1].battle.push(inst(3, &["T-OPP6"]));
        // Opponent has 7 in hand; the Lv.4 bounce makes 8 → Q3462: the Lv.6 clause activates.
        g.players[1].hand = vec!["T-OPP3".into(); 7];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // Lv.4
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3])) // Lv.6
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "Lv.4 bounced"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "Q3462: the Lv.6 clause fired after the Lv.4 return pushed the hand to 8"
        );
    }

    // Below 8 (even after the first return), the Lv.6 clause does NOT fire.
    #[test]
    fn digivolve_no_lv6_below_eight() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP4, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX4-022".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(inst(2, &["T-OPP4"]));
        g.players[1].battle.push(inst(3, &["T-OPP6"]));
        g.players[1].hand = vec!["T-OPP3".into(); 3]; // 3 → 4 after return, well below 8
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "Lv.6 stays (hand below 8)"
        );
    }

    // Blocked step 1: the only Lv.≤4 target can't be returned by effects (§15-1-3), so the
    // opponent's hand stays at 7 and the "8 or more" clause must NOT fire. The old run added
    // `usize::from(returned_one)` to the pre-op count and read 8 for a hand that never grew.
    #[test]
    fn a_blocked_return_is_not_counted_into_the_hand() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP4_UNRETURNABLE, &OPP6, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX4-022".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(inst(2, &["T-OPP4U"])); // the only Lv.≤4 — immune to the bounce
        g.players[1].battle.push(inst(3, &["T-OPP6"]));
        g.players[1].hand = vec!["T-OPP3".into(); 7]; // 7; +1 only if the return really lands
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // pick the immune Lv.4
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3])) // would bounce the Lv.6 — must never be asked
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the immune Lv.4 stayed on the field — otherwise the premise is wrong"
        );
        assert_eq!(c.players[1].hand.len(), 7, "the hand never grew");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "hand still at 7 ⇒ the 'if 8 or more' clause does not fire, so the Lv.6 stays"
        );
    }

    // [All Turns][OPT]: an effect grew the opponent's hand and you control a Tamer → bounce a Lv.3.
    // Driven directly through the effect (a p1 deck-search-style draw would also do it, but this is
    // the minimal end-to-end via the pure handler + the OpponentCardAddedToHand delivery).
    #[test]
    fn all_turns_bounces_lv3_when_opponent_hand_grows() {
        // A minimal opponent card whose [Main] draws itself 1 (growing the opponent's hand).
        static DRAWER: CardDef = CardDef {
            number: "T-DRAW",
            name: "Drawmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &OPP3, &TAMER, &DRAWER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p1 acts)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // p1's side (their turn)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-022"])); // ZeedGarurumon (p0)
        g.players[0].battle.push(inst(2, &["T-TM"])); // p0 Tamer (the gate)
        g.players[1].battle.push(inst(3, &["T-DRAW"])); // p1 Drawmon
        g.players[1].battle.push(inst(4, &["T-OPP3"])); // a p1 Lv.3 (the bounce target)
        g.players[1].deck = vec!["T-OPP3".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![4])), // bounce Lv.3
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 4),
            "the opponent's Lv.3 was returned when their hand grew (you had a Tamer)"
        );
    }
}
