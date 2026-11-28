//! BT24-054 Ryudamon（リュウダモン） — Digimon / Black·Green / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Beast]/[X Antibody]/[DigiPolice]/[SEEKERS].
//! Digivolve: Black/Green Lv.2: Cost 1 (§4-24 dual colour = two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Kyokyomon]/Lv.2 w/[DigiPolice]/[SEEKERS] trait:
//!   Cost 0
//! [Effect]
//!   [Your Turn] When any of your [Shuu Yulin]s are played, this Digimon may digivolve into
//!     [Hisyaryumon] in the hand for a digivolution cost of 3, ignoring digivolution requirements.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon suspends, suspend 1 of your opponent's Digimon
//!     or Tamers with as high or lower a play cost as this Digimon.
//! [Security] (none)
//! (no official Q&A)

use crate::card_query::catalog::bt24_054 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_054::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt24_054::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt24_054::SUSPEND_PICK;

/// `[Your Turn]` `When::WhenTamerPlayed`: when your [Shuu Yulin] is played, this Digimon may
/// digivolve into a hand [Hisyaryumon] for cost 3, ignoring requirements.
fn on_shuu_yulin_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "any of YOUR [Shuu Yulin]s" — own side + the played Tamer's (alias-aware) name.
        if player != ctx.controller || !ctx.matches_name(iid, &query::NAME_EXACT_1) {
            return false;
        }
        true
    })
}

fn on_shuu_yulin_played(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::bt24_054::IGNORE_ALL.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| query::NAME_EXACT_2.matches(&d),
        )
        .into_iter()
        .filter_map(|i| ctx.game.own_hand().get(i).cloned().map(|card| (i, card)))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&(hand_index, _)) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
            .and_then(|&j| cands.get(j))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::Specified(3),
            requirements: crate::effect_evolution::catalog::bt24_054::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[All Turns][OPT]` `When::WhenSuspended` (self): suspend 1 opponent Digimon-or-Tamer
/// with a play cost at most this Digimon's.
fn on_self_suspend(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing); // "this Digimon" — the broadcast scoped to self
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Ruling 56 / Q843: the yardstick and the candidates must both HAVE a play cost. With no
    // yardstick there is no "play cost N or less" to satisfy, and a cost-less candidate is outside
    // the play-cost order rather than at 0.
    let my_cost = ctx.game.effective_play_cost(ctx.registry, &me);
    if !my_cost.exists() {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<Iid> = opponent_digimon_or_tamer(ctx)
        .into_iter()
        .filter(|i| {
            ctx.game
                .effective_play_cost(ctx.registry, i)
                .matches(|c| c <= my_cost)
        })
        .collect();
    // Mandatory ("suspend 1 …") — an empty pool auto-resolves to nothing.
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-054",
    name: "リュウダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 dual colour = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "[Kyokyomon]/Lv.2 w/[DigiPolice]/[SEEKERS] trait: Cost 0"
        // — a bare-bracket exact-name line + two trait OR lines.
        DigivolveReq {
            cost: 0,
            name_exact: Some("キョキョモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["デジ対"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["シーカーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::DIGIPOLICE,
        crate::TypeTrait::SEEKERS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your [Shuu Yulin]s are played, this Digimon may digivolve into [Hisyaryumon] in the hand for a digivolution cost of 3, ignoring digivolution requirements.",
                "【自分のターン】自分の「徐月鈴」が登場したとき、このデジモンを手札の「ヒシャリュウモン」に進化条件を無視して進化コスト3で進化できる。",
                "【我方回合】我方的「徐月鈴」登場時，此數碼寶貝可無視進化條件耗費進化消耗值3進化成手牌中的「飛車龍獸」。",
                "【我方的回合】当我方的“徐月铃”登场时，可以将此数码宝贝无视进化条件且支付3费用进化成手牌中的“飞车龙兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, suspend 1 of your opponent's Digimon or Tamers with as high or lower a play cost as this Digimon.",
                "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、このデジモンの登場コスト以下の相手のデジモン/テイマー1体をレストさせる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，使對方1隻登場消耗值小於等於此數碼寶貝的數碼寶貝/馴獸師休息。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，将对方1只登场费用不高于此数码宝贝登场费用的数码宝贝/驯兽师转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(on_shuu_yulin_played_trigger)),
                run: |ctx| on_shuu_yulin_played(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_self_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_target_public_attack_keeps_the_inherited_cost_cap() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].battle = vec![witness::instance(1, &["BT24-054", "BT24-055"])];
            let mut expensive = witness::instance(12, &["BT21-101"]);
            expensive.suspended = true;
            game.players[1 - owner].battle.push(expensive);
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 1,
                        target: AttackTargetData::Player
                    }
                ),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, SUSPEND_PICK.text(), &[10, 11]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 12 && i.suspended)
            );
            assert_eq!(engine.committed().players[1 - owner].security.len(), 3);
        }
    }

    static SHUU: CardDef = CardDef {
        number: "T-SHU",
        name: "徐月鈴",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static HISYA: CardDef = CardDef {
        number: "T-HIS",
        name: "ヒシャリュウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TOP4: CardDef = CardDef {
        number: "T-TOP4",
        name: "Topfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static CHEAP_TAMER: CardDef = CardDef {
        number: "T-CTAM",
        name: "Cheaptamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PRICY: CardDef = CardDef {
        number: "T-PRC",
        name: "Pricymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p0 [Main] driver that suspends the carrier (iid 1) by effect.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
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

    // [Your Turn]: playing your [Shuu Yulin] lets Ryudamon digivolve into the hand [Hisyaryumon]
    // for cost 3 (requirements ignored).
    #[test]
    fn shuu_yulin_play_digivolves_into_hisyaryumon() {
        let reg = Registry::new(vec![&CARD, &SHUU, &HISYA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-054"]));
        g.players[0].hand = vec!["T-SHU".into(), "T-HIS".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play the Shuu Yulin
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("T-HIS")),
            "Ryudamon digivolved into the hand [Hisyaryumon]"
        );
        // Tamer play 2 + digivolve 3 (8 − 2 − 3 = 3).
        assert_eq!(c.memory, 3, "cost 3 paid on top of the Tamer's play cost");
    }

    // NOT your turn → the box does not fire (a [Security]-played opponent Tamer never triggers it
    // on their turn; approximated by playing the Tamer on p1's turn is impossible from p0 — so we
    // assert the gate directly: opponent's Shuu Yulin play does nothing).
    #[test]
    fn opponent_shuu_yulin_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &SHUU, &HISYA, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — the box is [Your Turn] + "any of YOUR [Shuu Yulin]s"
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-054"]));
        g.players[0].hand = vec!["T-HIS".into()];
        g.players[1].hand = vec!["T-SHU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT24-054")),
            "Ryudamon unchanged — the opponent's Tamer play never offers the digivolve"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HIS".to_string())
        );
    }

    // Inherited [All Turns][OPT]: when the carrier suspends (by an effect here), suspend 1
    // opponent Digimon/Tamer with play cost ≤ the carrier's — the cost-11 Digimon is NOT offered.
    #[test]
    fn inherited_self_suspend_suspends_cheap_opponent() {
        let reg = Registry::new(vec![&CARD, &TOP4, &CHEAP_TAMER, &PRICY, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // The carrier: Ryudamon buried under a play-cost-5 top (its play cost = the top's 5).
        g.players[0].battle.push(inst(1, &["BT24-054", "T-TOP4"]));
        g.players[0].battle.push(inst(2, &["T-SUS"]));
        g.players[1].battle.push(inst(10, &["T-CTAM"])); // cost 3 ≤ 5 — eligible
        g.players[1].battle.push(inst(11, &["T-PRC"])); // cost 11 > 5 — not eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ≤cost-5 Tamer is offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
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
                .any(|i| i.iid == 1 && i.suspended),
            "the carrier was suspended by the driver"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.suspended),
            "the cheap opponent Tamer was suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 11 && !i.suspended),
            "the cost-11 Digimon was untouched"
        );
    }
}
