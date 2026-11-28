//! BT13-073 QueenChessmon（クイーンチェスモン） — Digimon / Black·Yellow / Lv.6 / DP 12000 / play 11 / digivolve
//!   Black·Yellow Lv.5 cost 4 · [Special Digivolution Condition] 3 from Lv.5 w/[Chessmon] in name.
//! Traits: Puppet · Form Mega · Attribute Virus
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!   opponent to attack it instead.)
//!   [All Turns] When one of your Digimon with [Chessmon] in its name is deleted, unsuspend this
//!   Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2311.

use crate::card_query::catalog::bt13_073 as query;
use crate::cards::prelude::*;

fn on_chessmon_deleted_unsuspend(ctx: &Ctx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && m.facts
                .as_ref()
                .is_some_and(|f| f.is_digimon && f.matches_name(&query::NAME_CONTAINS_CHESSMON))
    }) {
        return Ok(Outcome::Nothing);
    }

    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-073",
    name: "クイーンチェスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] 3 from a Lv.5 w/[Chessmon] in name.
        DigivolveReq {
            level: Some(5),
            cost: 3,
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
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When one of your Digimon with [Chessmon] in its name is deleted, unsuspend this Digimon.",
            "【お互いのターン】名称に「チェスモン」を含む自分のデジモンが消滅したとき、このデジモンをアクティブにする。",
            "【雙方回合】我方名稱包含「棋獸」的數碼寶貝消滅時，此數碼寶貝置為活動狀態。",
            "【双方的回合】当我方名称中包含“棋兽”的数码宝贝被消灭时，将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_chessmon_deleted_unsuspend(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CHESS: CardDef = CardDef {
        number: "T-CHESS",
        name: "ポーンチェスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        // deletes whatever iid 2 is.
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn has_printed_blocker_and_special_line() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT13-073"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("チェスモン") && r.cost == 3)
        );
    }

    // [All Turns]: when YOUR [Chessmon] is deleted, QueenChessmon unsuspends.
    #[test]
    fn unsuspends_when_your_chessmon_deleted() {
        let reg = Registry::new(vec![&CARD, &CHESS, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-073"], true)); // QueenChessmon, suspended
        g.players[0].battle.push(inst(2, &["T-CHESS"], false)); // a [Chessmon] to be deleted (iid 2)
        g.players[0].battle.push(inst(3, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let queen = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("QueenChessmon alive");
        assert!(
            !queen.suspended,
            "QueenChessmon unsuspended when a [Chessmon] was deleted"
        );
    }

    // A non-[Chessmon] deletion does NOT unsuspend QueenChessmon.
    #[test]
    fn no_unsuspend_on_non_chessmon_deletion() {
        let reg = Registry::new(vec![&CARD, &OTHER, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-073"], true)); // suspended
        g.players[0].battle.push(inst(2, &["T-OTH"], false)); // a non-[Chessmon]
        g.players[0].battle.push(inst(3, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let queen = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(
            queen.suspended,
            "no unsuspend — the deleted Digimon was not a [Chessmon]"
        );
    }
}
