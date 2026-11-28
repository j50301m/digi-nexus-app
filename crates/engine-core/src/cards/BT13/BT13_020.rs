//! BT13-020 ShineGreymon: Burst Mode（シャイングレイモン：バーストモード） — Digimon / Red,Yellow / Lv.7 / DP 15000 / play 15 /
//!   digivolve Red,Yellow 5 from Lv.6
//! Traits: Light Dragon · Form Mega · Attribute Vaccine
//! [Special Digivolution Condition]
//!   [Burst Digivolve] 0 from [ShineGreymon] by returning 1 [Marcus Damon] to hand
//!   At the end of the burst digivolution turn, trash this Digimon's top card
//! [Effect]
//!   [When Digivolving] You may play 1 [Marcus Damon] from your hand without paying the cost. For
//!     the turn, the Tamer played by this effect is also treated as a 12000 DP Digimon, can't
//!     digivolve, and gains ＜Rush＞.
//!   [Your Turn][Once Per Turn] When one of your Tamers becomes suspended, trash the top card of
//!     your opponent's security stack.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2278, Q5992-5996.

use crate::card_query::catalog::bt13_020 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_020::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_020::PLAY_PICK;

/// [When Digivolving]: optionally play 1 [Marcus Damon] from hand for free; the played Tamer is
/// then treated as a 12000 DP Digimon (can't digivolve) + ＜Rush＞ for the turn.
fn play_and_treat_marcus(ctx: &ActivationCtx) -> RunResult {
    let me = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Tamer && query::NAME_EXACT_1.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_idx) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        // Play the Marcus by its own type (Tamer); ＜Rush＞ is granted to the freshly-played instance
        // via `then_grant`. The treat-as-Digimon rides the SAME new instance, read from the play's own
        // report (`applied.played`): a Tamer play by effect answers to BT20-020's
        // `cant_play_tamer_by_effect` lock, and the forecast this replaces would have turned whichever
        // Tamer entered next into a 12000-DP Digimon.
        Ok(Outcome::then_sequence(
            vec![Op::PlayCardFromZone {
                player: me,
                zone: Zone::Hand,
                index: hand_idx,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: Some((Kw::Rush, Duration::ThisTurn)),
                enters_suspended: false,
            }],
            |_ctx, applied| {
                let Some(new_iid) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing); // the play was blocked — no Tamer to treat as a Digimon
                };
                Ok(Outcome::Sequence(vec![Op::TreatTamerAsDigimon {
                    iid: new_iid,
                    dp: 12000,
                    duration: Duration::ThisTurn,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// [Your Turn][Once Per Turn]: when one of your Tamers becomes suspended, trash the top of the
/// opponent's security stack.
fn your_tamer_suspended_trash_security(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner == ctx.controller && m.facts.is_tamer)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-020",
    name: "シャイングレイモン：バーストモード",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    burst: Some(BurstReq {
        from_name: "シャイングレイモン",
        return_tamer: "大門大",
        cost: 0,
    }),
    traits: &[crate::TypeTrait::LIGHT_DRAGON],
    effect_texts: &[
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
                "[When Digivolving] You may play 1 [Marcus Damon] from your hand without paying the cost. For the turn, the Tamer played by this effect is also treated as a 12000 DP Digimon, can't digivolve, and gains ＜Rush＞.",
                "【進化時】自分の手札から、「大門大」1枚をコストを支払わずに登場できる。このターンの間、この効果で登場したテイマーはデジモン・DP12000としても扱い、進化できず、≪速攻≫を得る。",
                "【進化時】從我方手牌中，1張「大門大」不需耗費消耗值即可登場。此回合內，以此效果登場的馴獸師可視為數碼寶貝・DP12000，無法進化，獲得《速攻》。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张“大门大”。本回合中，通过此效果登场的驯兽师也视为数码宝贝·DP12000，无法进化，并获得《速攻》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Tamers becomes suspended, trash the top card of your opponent’s security stack.",
                "【自分のターン】[ターンに1回]自分のテイマーがレストしたとき、相手のセキュリティを上から1枚破棄する。",
                "【我方回合】［每回合1次］我方馴獸師休息時，從對方安全區最上面廢除1張卡片。",
                "【我方的回合】[每回合1次]当我方的驯兽师转换为休息状态时，丢弃对方安防区最上方的1张卡牌。",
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
                run: |ctx| play_and_treat_marcus(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| your_tamer_suspended_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHINE: CardDef = CardDef {
        number: "T-SHINE",
        name: "シャイングレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static MARCUS: CardDef = CardDef {
        number: "T-MAR",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPPSEC: CardDef = CardDef {
        number: "T-OS",
        name: "OppSecmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [Burst Digivolve]: 0 from [ShineGreymon] by returning 1 [Marcus Damon] → then [When
    // Digivolving] plays a Marcus from hand treated as a 12000-DP ＜Rush＞ Digimon.
    #[test]
    fn burst_digivolve_plays_and_treats_marcus() {
        let reg = Registry::new(vec![&CARD, &SHINE, &MARCUS]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-020".into(), "T-MAR".into()];
        g.players[0].battle.push(inst(1, &["T-SHINE"])); // burst source (ShineGreymon)
        g.players[0].battle.push(inst(2, &["T-MAR"])); // the Marcus returned as the burst cost
        g.players[0].deck = vec!["T-MAR".into(); 3]; // §8-3-3 draw-1
        let mut e = Engine::new(g, &reg);
        // Burst digivolve BT13-020 (hand idx 0) onto the ShineGreymon (iid 1), returning Marcus (iid 2).
        let mut r = e.act(Action::BurstDigivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
            tamer: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the Marcus
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The ShineGreymon stack is now the Burst Mode.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT13-020")),
            "burst digivolved into Burst Mode"
        );
        // A new Marcus Tamer was played and treated as a 12000-DP Digimon with ＜Rush＞.
        let marcus = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-MAR"))
            .expect("the played Marcus");
        assert_eq!(
            crate::effective_dp(c, &reg, marcus.iid),
            12000,
            "treated as 12000 DP"
        );
        assert!(
            crate::has_keyword(c, &reg, marcus.iid, Property::Rush),
            "gains ＜Rush＞"
        );
        let mods = crate::collect_modifiers(c, &reg, marcus.iid);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Digivolve)),
            "can't digivolve"
        );
    }

    // [Your Turn][Once Per Turn]: a Tamer becomes suspended → trash top of opponent's security.
    #[test]
    fn your_tamer_suspended_trashes_opp_security_top() {
        let reg = Registry::new(vec![&CARD, &MARCUS, &SHINE, &SUSPENDER, &OPPSEC]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-MAR"])); // a Tamer (suspend target)
        g.players[0].battle.push(inst(2, &["T-SHINE", "BT13-020"])); // Burst Mode on top, carrying the reactor
        g.players[0].battle.push(inst(3, &["T-SUS"])); // the suspender
        g.players[1].security = vec!["T-OS".into(), "T-OS".into()];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[1].security.len(),
            sec_before - 1,
            "trashed top of opp security"
        );
    }

    // The Tamer play is BLOCKED (BT20-020's `cant_play_tamer_by_effect` lock), so no
    // Marcus enters and nothing may be treated as a 12000-DP Digimon. The forecast this replaces
    // would have aimed `Op::TreatTamerAsDigimon` at whichever instance took the free number.
    #[test]
    fn a_blocked_tamer_play_treats_nobody_as_a_digimon() {
        let reg = Registry::new(vec![&CARD, &SHINE, &MARCUS]);
        let mut g = game();
        g.cant_play_tamer_by_effect = Some(0);
        g.players[0].hand = vec!["BT13-020".into(), "T-MAR".into()];
        g.players[0].battle.push(inst(1, &["T-SHINE"]));
        g.players[0].battle.push(inst(2, &["T-MAR"]));
        g.players[0].deck = vec!["T-MAR".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::BurstDigivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
            tamer: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MAR"),
            "the Tamer lock blocked the play — the Marcus stayed in hand"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| crate::effective_dp(c, &reg, i.iid) == 12000),
            "no instance was treated as a 12000-DP Digimon"
        );
    }
}
