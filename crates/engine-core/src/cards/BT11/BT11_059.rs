//! BT11-059 RustTyrannomon（ラストティラノモン） — Green/Black Digimon, Lv.6, DP 13000, play cost 13, Mega, [Cyborg],
//! Virus.
//! Digivolve: Green/Black Lv.5: Cost 5.
//! Effect: When one of your Digimon would digivolve into this card, reduce the digivolution cost by 1
//!           for each green or black Tamer you have in play.
//!         [All Turns][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle,
//!           unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: "Green/Black Lv.5 cost 5" = TWO single-colour OR lines.
//!
//! References: Q2092, §11.

use crate::cards::prelude::*;

/// "green or black Tamer you have in play" count (Q2092: distinct Tamer INSTANCES that are green OR
/// black — a 2-colour green+black Tamer is still 1 Tamer). `player` = the digivolving controller.
fn green_black_tamer_count(ctx: &Ctx, player: Pid) -> usize {
    ctx.game
        .battle(player)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                d.is_tamer() && (d.has_color(Color::Green) || d.has_color(Color::Black))
            })
        })
        .count()
}

fn would_digivolve_reduce(ctx: &IncomingDigivolutionCtx) -> RunResult {
    if !your_digimon_is_digivolving(ctx) {
        return Ok(Outcome::Nothing);
    }
    // "reduce the digivolution cost by 1 for each green or black Tamer you have in play" (Q2092).
    let n = green_black_tamer_count(ctx, ctx.controller) as i32;
    if n == 0 {
        return Ok(Outcome::Nothing); // no green/black Tamer → no reduction
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(n)))
}

fn inherited_win_unsuspend(ctx: &Ctx) -> RunResult {
    // The §11 battle winner is self (the When::WhenWinningBattle self-trigger), so "this Digimon
    // deletes an opponent's Digimon in battle" is satisfied. Unsuspend self.
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-059",
    name: "ラストティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "before-timing-header",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When one of your Digimon would digivolve into this card, reduce the digivolution cost by 1 for each green or black Tamer you have in play.",
                "自分のデジモンがこのカードに進化するとき、緑か黒の自分のテイマー1体ごとに支払う進化コスト-1。",
                "我方數碼寶貝進化成這張卡片時，我方每有1隻綠色或黑色馴獸師，耗費進化消耗值-1。",
                "当我方的数码宝贝将要进化成此卡牌时，我方的场上每存在1张绿色或黑色驯兽师，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::incoming_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_digivolve_reduce(ctx),
        }),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_win_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GB_TAMER: CardDef = CardDef {
        number: "T-GBT",
        name: "GBtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Black], // Q2092: still 1 Tamer
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GT",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q2092: a 2-colour green+black Tamer reduces the digivolution cost by 1 (NOT 2).
    #[test]
    fn two_colour_tamer_reduces_cost_by_one() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GB_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5"])); // green Lv.5 source
        g.players[0].battle.push(inst(2, &["T-GBT"])); // 1 green+black Tamer = 1 Tamer
        g.players[0].hand = vec!["BT11-059".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT11-059"),
            "digivolved into RustTyrannomon"
        );
        // green line cost 5 − 1 (1 Tamer) = 4 paid.
        assert_eq!(
            before - crate::memory_from(c, 0),
            5 - 1,
            "cost reduced by 1 (1 Tamer)"
        );
    }

    // Two single-colour Tamers reduce the cost by 2 (2 distinct Tamer instances).
    #[test]
    fn two_tamers_reduce_cost_by_two() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GREEN_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5"]));
        g.players[0].battle.push(inst(2, &["T-GT"]));
        g.players[0].battle.push(inst(3, &["T-GT"]));
        g.players[0].hand = vec!["BT11-059".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            before - crate::memory_from(e.committed(), 0),
            5 - 2,
            "cost reduced by 2 (2 Tamers)"
        );
    }

    // Regression: "each green or black Tamer you have in play" counts CURRENT colour — a
    // printed-red Tamer an effect made green (§2-2 gained colour, Q1728) IS a green Tamer, so the
    // digivolution cost drops by 1. (The printed read counted 0 and charged the full 5.)
    #[test]
    fn a_tamer_that_is_green_only_by_effect_reduces_cost() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RT",
            name: "Redtamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREEN5, &RED_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5"]));
        let mut tamer = inst(2, &["T-RT"]); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT11-059".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            before - crate::memory_from(e.committed(), 0),
            5 - 1,
            "the Tamer is green NOW ⇒ cost 5 − 1"
        );
    }

    // [All Turns][OPT] WhenWinningBattle: deleting an opponent Digimon in battle unsuspends self.
    #[test]
    fn battle_win_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // RustTyrannomon as a strong attacker (13000), played a prior turn so it can attack.
        let mut atk = inst(1, &["BT11-059"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // weak foe — dies in battle. §11-2-7-1: a Digimon attack target must be SUSPENDED to be legal.
        let mut foe = inst(10, &["T-FOE"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon deleted in battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "RustTyrannomon unsuspended after the battle win"
        );
    }

    #[test]
    fn two_single_colour_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 5)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 5)
        );
    }
}
