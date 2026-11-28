//! BT23-061 Ghostmon（ゴースモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Ghost]/[LIBERATOR].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   [On Play] [On Deletion] 1 of your Digimon with the [Ghost] trait gains ＜Blocker＞ until your
//!     opponent's turn ends.
//! [Inherited]
//!   [On Deletion] Gain 1 memory.
//! [Security] (none)
//! (no official Q&A)
//!
//! - the Purple Lv.2: Cost 0 digivolve line comes from the official card page (the QA oracle);
//!   the cards.jsonl dump drops it for this print (prior Ghostmon prints BT20-063/BT21-065 carry
//!   the identical line) — oracle over dump.
//! - `[On Play]`/`[On Deletion]` (shared body): a MANDATORY pick of 1 of your [Ghost]-trait
//!   Digimon → ＜Blocker＞ until your opponent's turn ends (`until_their_turn_end`); skipped only
//!   with no candidate (on deletion, this card itself is already gone).
//! - inherited `[On Deletion]`: gain 1 memory.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_061::BLOCKER_PICK;

/// `[On Play]`/`[On Deletion]`: 1 of your [Ghost] Digimon gains ＜Blocker＞ until their turn ends.
fn grant_blocker(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt23_061::TRAIT_EXACT_1),
        false,
        &BLOCKER_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![t],
        keyword: Kw::Blocker,
        duration: until_their_turn_end(ctx),
    }]))
}

/// Inherited `[On Deletion]`: gain 1 memory.
fn inherited_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-061",
    name: "ゴースモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 1 memory.",
                "【消滅時】メモリー+1。",
                "【消滅時】記憶體+1。",
                "【消灭时】内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] 1 of your Digimon with the [Ghost] trait gains ＜Blocker＞ until your opponent's turn ends.",
                "【登場時】【消滅時】相手のターン終了まで、特徴に「ゴースト型」を持つ自分のデジモン1体は≪ブロッカー≫を得る。",
                "【登場時】【消滅時】在對方回合結束前，我方1隻擁有「幽靈型」特徵的數碼寶貝獲得《格擋》。",
                "【登场时】【消灭时】直到对方的回合结束为止，我方1只拥有“幽灵型”特征的数码宝贝获得《阻挡者》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_blocker(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_blocker(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GHOST: CardDef = CardDef {
        number: "T-GHO",
        name: "Ghostymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p1 Main driver deleting the fixed iid 1 (fires the [On Deletion] boxes).
    static DEL1: CardDef = CardDef {
        number: "T-DEL1",
        name: "Del1mon",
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

    fn base(turn: Pid) -> Game {
        let mut g = Game::new();
        g.turn = turn;
        g.phase = Phase::Main;
        g.turn_count = 4;
        // Memory is from P0's view (`+` = toward p0): the acting side must be positive on
        // ITS axis or the turn flips right after the action and wipes ThisTurn buffs.
        g.memory = if turn == 0 { 5 } else { -5 };
        g.next_iid = 50;
        g
    }

    // [On Play]: only [Ghost]-trait Digimon are candidates; the pick gains ＜Blocker＞.
    #[test]
    fn on_play_grants_blocker_to_ghost_digimon() {
        let reg = Registry::new(vec![&CARD, &GHOST, &PLAIN]);
        let mut g = base(0);
        g.players[0].battle.push(inst(1, &["T-GHO"]));
        g.players[0].battle.push(inst(2, &["T-PLN"]));
        g.players[0].hand = vec!["BT23-061".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The just-played Ghostmon (iid 50) is itself a [Ghost] candidate too.
                    assert!(
                        options.contains(&1) && !options.contains(&2),
                        "[Ghost] trait only"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "the [Ghost] Digimon gained ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(c, &reg, 2, Property::Blocker),
            "the non-[Ghost] Digimon did not"
        );
    }

    // [On Deletion] (printed, this card the top): another [Ghost] Digimon still gains ＜Blocker＞.
    #[test]
    fn on_deletion_grants_blocker_to_surviving_ghost() {
        let reg = Registry::new(vec![&CARD, &GHOST, &DEL1]);
        let mut g = base(1);
        g.players[0].battle.push(inst(1, &["BT23-061"]));
        g.players[0].battle.push(inst(2, &["T-GHO"]));
        g.players[1].battle.push(inst(9, &["T-DEL1"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Ghostmon was deleted"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "the surviving [Ghost] Digimon gained ＜Blocker＞ (until the opponent's turn ends)"
        );
    }

    // Inherited [On Deletion]: the host stack carrying a buried Ghostmon dies → +1 memory.
    #[test]
    fn inherited_on_deletion_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TOP, &DEL1]);
        let mut g = base(1);
        g.players[0].battle.push(inst(1, &["BT23-061", "T-TOP"])); // Ghostmon buried
        g.players[1].battle.push(inst(9, &["T-DEL1"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host was deleted"
        );
        // `memory` is p0-signed and p0 owns the inherited box: +1 on p0's side.
        assert_eq!(
            c.memory,
            before + 1,
            "inherited [On Deletion] gained 1 memory"
        );
    }
}
