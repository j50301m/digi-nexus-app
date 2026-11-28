//! BT13-064 PawnChessmon（ポーンチェスモン） — Black/Yellow Digimon / Lv.3 / DP 1000 / play 3 / digivolve Black/Yellow
//!   Lv.2 cost 1.
//! Traits: Puppet · Form Rookie · Attribute Virus.
//! [Effect] ＜Blocker＞[On Deletion] If it's your opponent's turn, you may play 1 level 3 or lower
//!   Digimon card with [Chessmon] in its name from your hand without paying the cost. If you have 8
//!   or more Digimon cards with [Chessmon] in their names in your trash, add 2 to the maximum level
//!   of the card this effect can play.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2306 — "Digimon card with [Chessmon] in its name in your trash" for the +2 cap INCLUDES this
//!   card itself (already in the trash when its [On Deletion] resolves).
//!
//! - printed ＜Blocker＞ via `Property::Blocker`.
//! - `[On Deletion]` on the OPPONENT'S turn (the black PawnChessmon variant — distinct from BT13-035's
//!   "if it's YOUR turn" body, so authored inline): optionally play 1 [Chessmon] Digimon (level ≤ cap,
//!   base 3, +2 when ≥8 [Chessmon] Digimon sit in the trash incl. this card per Q2306) from the hand
//!   for free. A labeled yes/no gate then a mandatory labeled pick (skipped when no candidate).

use crate::cards::card_bt13_035::chessmon_digimon;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_064::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_064::PLAY_PICK;

/// `[On Deletion]` on the opponent's turn: play 1 [Chessmon] Digimon (level ≤ cap) from hand free.
/// Cap = 3, +2 when ≥8 [Chessmon] Digimon are in the trash (Q2306 counts this card too).
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your OPPONENT's turn" only
    }
    let p = ctx.controller;
    let in_trash = ctx
        .game
        .trash(p)
        .iter()
        .filter(|c| ctx.registry.get(c).is_some_and(chessmon_digimon))
        .count();
    let cap: u8 = if in_trash >= 8 { 5 } else { 3 };
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| chessmon_digimon(d) && d.is_level_at_most(cap))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j))
            .cloned()
        else {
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

pub static CARD: CardDef = CardDef {
    number: "BT13-064",
    name: "ポーンチェスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If it's your opponent's turn, you may play 1 level 3 or lower Digimon card with [Chessmon] in its name from your hand without paying the cost. If you have 8 or more Digimon cards with [Chessmon] in their names in your trash, add 2 to the maximum level of the card this effect can play.",
            "【消滅時】相手のターンなら、自分の手札から、名称に「チェスモン」を含むLv.3以下のデジモンカード1枚をコストを支払わずに登場できる。自分のトラッシュの名称に「チェスモン」を含むデジモンカードが8枚以上なら、この効果で登場させるカードのLv.上限+2。",
            "【消滅時】若是對方回合，從我方手牌中，1張名稱包含「棋獸」Lv.3以下的數碼寶貝卡不需耗費消耗值即可登場。若我方廢卡區中名稱包含「棋獸」的數碼寶貝卡8張以上，以此效果可登場的卡片Lv.上限+2。",
            "【消灭时】若在对方的回合中，则可以从我方手牌中不支付费用登场1张名称中包含“棋兽”且等级不高于Lv.3的数码宝贝卡牌。若我方废弃区中有8张或更多名称中包含“棋兽”的数码宝贝卡牌，则通过此效果登场的卡牌Lv.上限+2。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ROOK: CardDef = CardDef {
        number: "T-ROOK",
        name: "ルークチェスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // An OPPONENT [Main] deleter (deletes p0's iid 1 on p1's turn).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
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

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT13-064"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [On Deletion] on the OPPONENT's turn: play a Lv.3 [Chessmon] from hand free.
    #[test]
    fn on_deletion_plays_lv3_chessmon_on_opp_turn() {
        let reg = Registry::new(vec![&CARD, &ROOK, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-064"])); // the dying PawnChessmon (controller p0)
        g.players[1].battle.push(inst(2, &["T-DEL"])); // p1's [Main] deletes iid 1
        g.players[0].hand = vec!["BT13-064".into()]; // a Lv.3 [Chessmon] to replay
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid != 2 && i.stack_top().map(String::as_str) == Some("BT13-064")),
            "a new PawnChessmon entered the battle area on the opponent's turn"
        );
    }

    // +2 cap (≥8 [Chessmon] in trash, Q2306 counts the deleted self): a Lv.5 becomes playable.
    #[test]
    fn trash_bonus_raises_cap_to_five() {
        let reg = Registry::new(vec![&CARD, &ROOK, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-064"]));
        g.players[1].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-ROOK".into()]; // Lv.5 — only playable with +2 cap
        g.players[0].trash = vec!["T-ROOK".into(); 8]; // 8 [Chessmon] Digimon in trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ROOK")),
            "Lv.5 [Chessmon] playable with the +2 trash bonus"
        );
    }

    // On YOUR turn → the [On Deletion] does nothing.
    #[test]
    fn on_deletion_inactive_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // your turn (controller p0)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-064"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["BT13-064".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            1,
            "no free play on your own turn"
        );
    }
}
