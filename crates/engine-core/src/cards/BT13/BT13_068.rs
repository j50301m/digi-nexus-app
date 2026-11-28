//! BT13-068 KnightChessmon（ナイトチェスモン） — Digimon / Black·Yellow / Lv.4 / DP 4000 / play 5 / digivolve
//!   Black·Yellow Lv.3 cost 3 · [Special Digivolution Condition] 2 from Lv.3 w/[Chessmon] in name.
//! Traits: Puppet · Form Champion · Attribute Virus
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!   opponent to attack it instead.)
//!   [On Deletion] If it's your opponent's turn, you may play 1 level 4 or lower Digimon card with
//!   [Chessmon] in its name from your hand without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - printed ＜Blocker＞ = `Property::Blocker`.
//! - digivolve: printed Black·Yellow Lv.3 cost 3 line + the special name-scoped "2 from Lv.3
//!   w/[Chessmon] in name" line (cost 2, `name: Some("チェスモン")` contains/alias-aware).
//! - `[On Deletion]` on the OPPONENT'S turn (the BT13-064 opp-turn body; cap 4, no +2 clause printed):
//!   a labeled yes/no gate then a mandatory labeled pick of a Lv≤4 [Chessmon] Digimon from hand,
//!   played for free (skipped when no candidate).

use crate::cards::card_bt13_035::chessmon_digimon;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_068::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_068::PLAY_PICK;

/// `[On Deletion]` on the opponent's turn: play 1 Lv ≤ `cap` [Chessmon] Digimon from hand free.
fn chessmon_opp_turn_play(ctx: &ActivationCtx, cap: u8) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your OPPONENT's turn" only
    }
    let p = ctx.controller;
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

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    chessmon_opp_turn_play(ctx, 4)
}

pub static CARD: CardDef = CardDef {
    number: "BT13-068",
    name: "ナイトチェスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] 2 from a Lv.3 w/[Chessmon] in name.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("チェスモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If it's your opponent's turn, you may play 1 level 4 or lower Digimon card with [Chessmon] in its name from your hand without paying the cost.",
            "【消滅時】相手のターンなら、自分の手札から、名称に「チェスモン」を含むLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
            "【消滅時】若是對方回合，從我方手牌中，1張名稱包含「棋獸」Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
            "【消灭时】若在对方的回合中，则可以从我方的手牌中，不支付费用登场1张名称中包含“棋兽”且等级不高于Lv.4的数码宝贝卡牌。",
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

    static PAWN: CardDef = CardDef {
        number: "T-PAWN",
        name: "ポーンチェスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static KNIGHT: CardDef = CardDef {
        number: "T-KNIGHT",
        name: "ナイトチェスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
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
    fn has_printed_blocker_and_special_line() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT13-068"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("チェスモン") && r.cost == 2),
            "name-scoped special digivolve line"
        );
    }

    // [On Deletion] on the OPPONENT's turn: play a Lv.4 [Chessmon] from hand free.
    #[test]
    fn on_deletion_plays_lv4_chessmon_on_opp_turn() {
        let reg = Registry::new(vec![&CARD, &PAWN, &KNIGHT, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-068"])); // the dying KnightChessmon (p0)
        g.players[1].battle.push(inst(2, &["T-DEL"])); // p1's [Main] deletes iid 1
        g.players[0].hand = vec!["T-KNIGHT".into()]; // a Lv.4 [Chessmon] to play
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
                .any(|i| i.iid != 2 && i.stack_top().map(String::as_str) == Some("T-KNIGHT")),
            "a Lv.4 [Chessmon] entered the battle area on the opponent's turn"
        );
    }

    // On YOUR turn → the [On Deletion] does nothing.
    #[test]
    fn on_deletion_inactive_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &KNIGHT, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-068"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-KNIGHT".into()];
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
