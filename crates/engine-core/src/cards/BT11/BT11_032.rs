//! BT11-032 UlforceVeedramon（アルフォースブイドラモン） — Blue Digimon, Lv.6, DP 12000, play cost 12, Mega, Vaccine,
//! [Holy Warrior]/[Royal Knight].
//! Digivolve: Blue Lv.5: Cost 4.
//! Effect: [When Digivolving] You may play 1 blue Tamer card from your hand without paying the cost.
//!         [Your Turn] When you play a blue Tamer, unsuspend this Digimon.
//!         [Your Turn][Once Per Turn] When this Digimon becomes unsuspended, return 1 of your
//!           opponent's level 3 or lower Digimon to its owner's hand. For every blue Tamer you have
//!           in play, add 1 to the max level of the Digimon you can choose with this effect.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_032::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt11_032::RETURN_PICK;

fn blue_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.has_color(Color::Blue)
}

/// The number of blue Tamers the controller has in play (battle-area instances whose top card is a
/// blue Tamer).
fn blue_tamers_in_play(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| blue_tamer(&d)))
        .count()
}

fn when_digivolving_play_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |card| (blue_tamer)(&card),
        &PLAY_TAMER_GATE,
    )
}

fn on_blue_tamer_unsuspend_self_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            player, ref iid, ..
        } = play.receipt();
        if player != ctx.controller || ctx.game.turn() != ctx.controller {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| blue_tamer(&d)) {
            return false;
        }
        true
    })
}

fn on_blue_tamer_unsuspend_self(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

fn when_unsuspended_return(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.iid == me && m.owner == ctx.controller)
    {
        return Ok(Outcome::Nothing);
    }
    // "level 3 or lower" PLUS "+1 to the max level for every blue Tamer you have in play".
    let cap = 3u8.saturating_add(blue_tamers_in_play(ctx) as u8);
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(cap),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-032",
    name: "アルフォースブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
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
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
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
                "[When Digivolving] You may play 1 blue Tamer card from your hand without paying the cost.",
                "【進化時】自分の手札から、青のテイマーカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張藍色馴獸師卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张蓝色驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play a blue Tamer, unsuspend this Digimon.",
                "【自分のターン】青の自分のテイマーが登場したとき、このデジモンをアクティブにする。",
                "【我方回合】我方藍色馴獸師登場時，此數碼寶貝置為活動狀態。",
                "【我方的回合】当我方的蓝色驯兽师登场时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon becomes unsuspended, return 1 of your opponent's level 3 or lower Digimon to its owner's hand. For every blue Tamer you have in play, add 1 to the max level of the Digimon you can choose with this effect.",
                "【自分のターン】[ターンに1回]このデジモンがアクティブになったとき、Lv.3以下の相手のデジモン1体を手札に戻す。青の自分のテイマー1体ごとに、この効果で選べるLv.+1。",
                "【我方回合】［每回合1次］此數碼寶貝為活動狀態時，將對方1隻Lv.3的數碼寶貝放回手牌。我方每有1隻藍色馴獸師，使用此效果可以選擇的Lv.+1。",
                "【我方的回合】[每回合1次]当此数码宝贝转换为活跃状态时，将对方1只等级不高于Lv.3的数码宝贝放回到其手牌中。我方的场上每存在1张蓝色驯兽师，通过此效果可以选择的Lv.+1。",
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
                run: |ctx| when_digivolving_play_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    on_blue_tamer_unsuspend_self_trigger,
                )),
                run: |ctx| on_blue_tamer_unsuspend_self(ctx),
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_unsuspended_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // effect[0]: [When Digivolving] play a blue Tamer from hand for free.
    #[test]
    fn digivolving_plays_blue_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT11-032".into(), "T-BT".into()];
        g.players[0].deck = vec!["T-BASE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BT")),
            "a blue Tamer was played for free"
        );
    }

    // effect[1]+[2]: playing a blue Tamer unsuspends UlforceVeedramon → it returns an opponent
    // Digimon up to the level cap (3 + 1 per blue Tamer in play). With 1 blue Tamer afterwards, cap = 4.
    #[test]
    fn blue_tamer_unsuspends_then_returns_within_cap() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 50;
        // UlforceVeedramon on the field (iid 1), SUSPENDED.
        g.players[0].battle.push(inst(1, &["BT11-032"], true));
        g.players[0].hand = vec!["T-BT".into()];
        // An opponent Lv.5 Digimon — eligible only if the cap reaches 5 (needs 2 blue Tamers).
        g.players[1].battle.push(inst(10, &["T-L5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_choose = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    saw_choose = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // 1 blue Tamer in play → cap = 4 < 5, so the Lv.5 opponent is NOT a legal target → not returned.
        assert!(
            !saw_choose,
            "Lv.5 opponent exceeds the cap (3 + 1 blue Tamer = 4) → no pick"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.5 opponent stays"
        );
        // UlforceVeedramon WAS unsuspended by the blue-Tamer play.
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "unsuspended"
        );
    }

    // With 2 blue Tamers in play (cap = 5), the Lv.5 opponent becomes returnable.
    #[test]
    fn two_blue_tamers_raise_cap_to_return_lv5() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-032"], true));
        g.players[0].battle.push(inst(2, &["T-BT"], false)); // one blue Tamer already in play
        g.players[0].hand = vec!["T-BT".into()]; // play the SECOND → cap = 5
        g.players[1].battle.push(inst(10, &["T-L5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().all(|i| i.iid != 10),
            "with 2 blue Tamers (cap 5) the Lv.5 opponent is returned"
        );
    }

    // Regression: "every blue Tamer you have in play" counts CURRENT colour — a
    // printed-red Tamer an effect made blue (§2-2 gained colour, Q1728) is the second blue Tamer,
    // so the cap is 5 and the Lv.5 is returned. (The printed read counted 1 ⇒ cap 4 ⇒ no target.)
    #[test]
    fn a_tamer_that_is_blue_only_by_effect_raises_the_level_cap() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RT",
            name: "Redtamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &RED_TAMER, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-032"], true));
        let mut tamer = inst(2, &["T-RT"], false); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["T-BT".into()]; // the played blue Tamer = the unsuspend trigger
        g.players[1].battle.push(inst(10, &["T-L5"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            e.committed().players[1].battle.iter().all(|i| i.iid != 10),
            "the red-printed Tamer is blue NOW ⇒ 2 blue Tamers ⇒ cap 5 ⇒ Lv.5 returned"
        );
    }
}
