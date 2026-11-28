//! BT5-072 Fake Agumon Expert（ニセアグモン博士） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Dinosaur],
//! Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [On Deletion] You may return 1 level 3 Digimon card with an [On Deletion] effect other
//!         than [Fake Agumon Expert] from your trash to your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! M1 (`When::OnDeletion`, self-trigger): an optional "you may return 1 …" — a labeled yes/no gate
//! then the mandatory pick (decision-UX rule). Candidates = the controller's TRASH filtered to:
//! Digimon, level 3, name != "ニセアグモン博士", with a PRINTED `[On Deletion]` effect
//! (`common::has_on_deletion_top` — top-box reading; Q1349: a card with ONLY an inherited
//! `[On Deletion]` does NOT qualify). The pick maps back to a trash position → `Op::MoveToHand
//! { Trash }`. The "printed [On Deletion]" predicate is a run-side scan (not a `CardFilter` field),
//! so `pick_from_cards` over the manually-built candidate list.

use crate::card_query::catalog::bt5_072 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_072::RETURN_GATE;
use crate::decision::prompt::catalog::bt5_072::RETURN_PICK;

fn on_deletion_return(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Candidates in the trash: Digimon, level 3, NOT "ニセアグモン博士", with a PRINTED
    // [On Deletion] (Q1349 — `has_on_deletion_top`, the top-box reading).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().equal_to(3)
                    && !query::NAME_EXACT_1.matches(&d)
                    && has_on_deletion_top(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(j).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![index],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-072",
    name: "ニセアグモン博士",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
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
            "[On Deletion] You may return 1 level 3 Digimon card with an [On Deletion] effect other than [Fake Agumon Expert] from your trash to your hand.",
            "【消滅時】自分のトラッシュから、「ニセアグモン博士」以外の【消滅時】効果を持つLv.3のデジモンカード1枚を手札に戻せる。",
            "【消滅時】從我方廢卡區中，除了「偽亞古獸博士」以外，可將1張持有【消滅時】效果的Lv.3數碼寶貝卡放回手牌。",
            "【消灭时】可以从我方的废弃区中，将“伪亚古兽博士”以外的1张拥有【消灭时】效果的Lv.3数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_return(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A level-3 Digimon WITH a printed [On Deletion] — a valid candidate.
    static PRINTED_OD: CardDef = CardDef {
        number: "T-POD",
        name: "Printedodmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A level-3 Digimon whose ONLY [On Deletion] is INHERITED (Q1349 — does NOT qualify).
    static INHERITED_OD: CardDef = CardDef {
        number: "T-IOD",
        name: "Inheritedodmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Deletion]: a deleted Fake Agumon Expert returns a printed-[On Deletion] lv3 Digimon from
    // trash; the inherited-only one and another Fake Agumon Expert are NOT candidates.
    #[test]
    fn returns_a_printed_on_deletion_lv3_from_trash() {
        let reg = Registry::new(vec![&CARD, &PRINTED_OD, &INHERITED_OD, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 deletes p0's Fake Agumon Expert in battle
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.players[0].battle.push(stack_of(1, &["BT5-072"], true)); // suspended ⇒ attackable
        // Trash: a printed-OD candidate, an inherited-only non-candidate, and a Fake Agumon Expert
        // (excluded by name).
        g.players[0].trash = vec!["T-IOD".into(), "BT5-072".into(), "T-POD".into()];
        g.players[1].battle.push(stack_of(10, &["T-BIG"], false)); // 15000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the return
                DecisionKind::ChooseCards { options, .. } => {
                    // The only candidate is the printed-OD card.
                    assert_eq!(options, vec!["T-POD".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-POD".to_string()),
            "printed-OD card returned to hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-IOD".to_string()),
            "inherited-only stayed in trash"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT5-072".to_string()),
            "Fake Agumon Expert excluded by name"
        );
    }

    // No valid candidate (only an inherited-OD card and Fake Agumon Experts in trash) ⇒ no prompt.
    #[test]
    fn no_candidate_means_no_prompt() {
        let reg = Registry::new(vec![&CARD, &INHERITED_OD, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.players[0].battle.push(stack_of(1, &["BT5-072"], true));
        g.players[0].trash = vec!["T-IOD".into(), "BT5-072".into()]; // neither qualifies
        g.players[1].battle.push(stack_of(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        // The deletion resolves with no [On Deletion] prompt (the candidate set is empty).
        assert_eq!(
            e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle
        );
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 1)); // it was still deleted
    }
}
