//! BT10-028 Cannondramon（キャノンドラモン） — Blue/Black Digimon, Lv.6, DP 12000, play cost 13, Mega, Data, [Cyborg].
//! Digivolve: Blue/Black Lv.5: Cost 4.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!         opponent to attack it instead.)
//!         [When Digivolving] Unsuspend this Digimon.
//!         [Opponent's Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle,
//!         unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - `[When Digivolving]`: unsuspend self.
//!
//! - digivolve: "Blue/Black Lv.5" = TWO single-colour OR lines (a Lv.5 of EITHER colour, cost 4).
//!
//! References: §16-5.

use crate::cards::prelude::*;

fn when_digivolving_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

fn opponent_turn_won_battle_unsuspend(ctx: &Ctx) -> RunResult {
    // [Opponent's Turn]: this box only fires on the opponent's turn.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-028",
    name: "キャノンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, unsuspend this Digimon.",
                "【相手のターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、このデジモンをアクティブにする。",
                "【對方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，此數碼寶貝置為活動狀態。",
                "【对方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，将此数码宝贝转换为活跃状态。",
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
                "[When Digivolving] Unsuspend this Digimon.",
                "【進化時】このデジモンをアクティブにする。",
                "【進化時】此數碼寶貝置為活動狀態。",
                "【进化时】将此数码宝贝转换为活跃状态。",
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
                run: |ctx| when_digivolving_unsuspend(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opponent_turn_won_battle_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BB5: CardDef = CardDef {
        number: "T-BB5",
        name: "BlackBlue5",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A weak opponent attacker (so Cannondramon wins the block battle).
    static WEAK: CardDef = CardDef {
        number: "T-WK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: unsuspend self.
    #[test]
    fn digivolving_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &BB5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 20;
        let mut src = inst(1, &["T-BB5"]);
        src.suspended = true; // source suspended → after digivolve the box unsuspends it
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT10-028".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "unsuspended on digivolve"
        );
    }

    // [Opponent's Turn][OPT] WhenWinningBattle: blocking on the opponent's turn and winning the
    // battle unsuspends Cannondramon (so it can block again).
    #[test]
    fn opponent_turn_block_win_unsuspends() {
        let reg = Registry::new(vec![&CARD, &BB5, &WEAK, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 20;
        // Cannondramon (p0) — the blocker — over a Lv.5.
        g.players[0].battle.push(inst(1, &["T-BB5", "BT10-028"]));
        // p1's attacker.
        g.players[1].battle.push(inst(10, &["T-WK"]));
        g.players[0].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        // p1 attacks the player; p0 blocks with Cannondramon (Blocker), wins, and unsuspends.
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Blocker prompt: block with Cannondramon (iid 1).
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The opponent's attacker was deleted (Cannondramon 12000 > Weak 3000).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent attacker deleted in battle"
        );
        // Cannondramon unsuspended (it suspended to block, then the win unsuspended it).
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "unsuspended after winning the block battle"
        );
    }
}
