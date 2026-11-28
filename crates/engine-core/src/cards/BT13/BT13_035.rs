//! BT13-035 PawnChessmon（ポーンチェスモン） — Yellow/Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, Virus, [Puppet].
//! Digivolve: Yellow/Black Lv.2: Cost 1.
//! Effect: [On Deletion] If it's your turn, you may play 1 level 3 or lower Digimon card with
//!         [Chessmon] in its name from your hand without paying the cost. If you have 8 or more
//!         Digimon cards with [Chessmon] in their names in your trash, add 2 to the maximum level of
//!         the card this effect can play.
//! Inherited: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase)
//! Security: (none)

use crate::card_query::catalog::bt13_035 as query;
use crate::cards::prelude::*;

/// A Digimon card with [Chessmon] in its name (alias-aware).
pub fn chessmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_CHESSMON.matches(&d)
}

/// The BT13 Chessmon chain shared `[On Deletion]` body (035/039/042): "If it's your turn, you may
/// play 1 level `base_cap` or lower [Chessmon] Digimon from your hand without paying the cost. (+2
/// to the cap when ≥8 [Chessmon] Digimon are in your trash — only 035 prints the +2 clause, so
/// callers pass `count_trash_bonus`.)"
pub fn chessmon_on_deletion_play(
    ctx: &ActivationCtx,
    base_cap: u8,
    count_trash_bonus: bool,
    gate: &PromptRef,
    pick: &PromptRef,
) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your turn" only
    }
    let p = ctx.controller;
    let cap = if count_trash_bonus {
        let in_trash = ctx
            .game
            .trash(p)
            .iter()
            .filter(|c| ctx.registry.get(c).is_some_and(chessmon_digimon))
            .count();
        if in_trash >= 8 {
            base_cap + 2
        } else {
            base_cap
        }
    } else {
        base_cap
    };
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
    ctx.activate_selection(gate, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, pick),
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

use crate::decision::prompt::catalog::bt13_035::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_035::PLAY_PICK;

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    chessmon_on_deletion_play(ctx, 3, true, &PLAY_GATE, &PLAY_PICK)
}

pub static CARD: CardDef = CardDef {
    number: "BT13-035",
    name: "ポーンチェスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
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
            "[On Deletion] If it's your turn, you may play 1 level 3 or lower Digimon card with [Chessmon] in its name from your hand without paying the cost. If you have 8 or more Digimon cards with [Chessmon] in their names in your trash, add 2 to the maximum level of the card this effect can play.",
            "【消滅時】自分のターンなら、自分の手札から、名称に「チェスモン」を含むLv.3以下のデジモンカード1枚をコストを支払わずに登場できる。自分のトラッシュの名称に「チェスモン」を含むデジモンカードが8枚以上なら、この効果で登場させるカードのLv.上限+2。",
            "【消滅時】若是我方回合，從我方手牌中，1張名稱包含「棋獸」Lv.3以下的數碼寶貝卡不需耗費消耗值即可登場。若我方廢卡區中名稱包含「棋獸」的數碼寶貝卡有8張以上時，以此效果可登場的卡片Lv.上限+2。",
            "【消灭时】若在我方的回合中，则可以从我方的手牌中，不支付费用登场1张名称中包含“棋兽”且等级不高于Lv.3的数码宝贝卡牌。若我方废弃区中有8张或更多名称中包含“棋兽”的数码宝贝卡牌，则通过此效果登场的卡牌Lv.上限+2。",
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
    // [Inherited] ＜Reboot＞ — a role-scoped persistent grant (printed-icon idiom).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KNIGHT: CardDef = CardDef {
        number: "T-KNIGHT",
        name: "ナイトチェスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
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

    // [On Deletion] on YOUR turn: play a Lv.3 [Chessmon] from hand free.
    #[test]
    fn on_deletion_plays_lv3_chessmon_free() {
        let reg = Registry::new(vec![&CARD, &KNIGHT, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-035"])); // the dying PawnChessmon
        g.players[0].battle.push(inst(2, &["T-DEL"])); // its [Main] deletes iid 1
        g.players[0].hand = vec!["BT13-035".into()]; // a Lv.3 [Chessmon] to replay
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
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
            c.players[0].hand.is_empty(),
            "the Lv.3 [Chessmon] was played from hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 2 && i.stack_top().map(String::as_str) == Some("BT13-035")),
            "a new PawnChessmon entered the battle area"
        );
    }

    // +2 cap with 8+ [Chessmon] Digimon in trash: a Lv.4 (KnightChessmon) becomes playable.
    #[test]
    fn trash_bonus_raises_cap_to_five() {
        let reg = Registry::new(vec![&CARD, &KNIGHT, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-035"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-KNIGHT".into()]; // Lv.4 — only playable with +2 cap
        g.players[0].trash = vec!["T-KNIGHT".into(); 8]; // 8 [Chessmon] Digimon in trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-KNIGHT")),
            "the Lv.4 [Chessmon] was playable with the +2 trash bonus"
        );
    }

    // Not your turn → the [On Deletion] does nothing.
    #[test]
    fn on_deletion_inactive_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p1)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-035"]));
        g.players[1].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["BT13-035".into()];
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
            "no free play on the opponent's turn"
        );
    }

    // ＜Reboot＞ is granted from the inherited box (when buried).
    #[test]
    fn inherited_grants_reboot() {
        let reg = Registry::new(vec![&CARD, &KNIGHT]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-035", "T-KNIGHT"])); // PawnChessmon buried
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
