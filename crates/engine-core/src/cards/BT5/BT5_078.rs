//! BT5-078 Jokermon（ジョーカーモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Wizard], Virus.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: [On Deletion] You may play 1 level 3 purple Digimon card from your trash without paying
//!         its memory cost. Any [On Play] effects on Digimon played with this effect don't
//!         activate.
//! Inherited: (none)
//! Security: (none)
//!
//! M1 (`When::OnDeletion`, self-trigger): an optional "you may play 1 level 3 purple Digimon card
//! from your trash without paying its memory cost; any [On Play] … don't activate". The "[On Play]
//! don't activate" suppression needs `Op::PlayCardFromZone { trigger_on_play: false }` (ST6-16 /
//! BT2-080 pattern), which `common::play_one_card_from_zones_gated` (plays with `trigger_on_play:
//! true`) can't express — so the clause is authored in this file: build the trash candidates
//! (Digimon, level 3, purple), labeled yes/no gate, then the mandatory labeled pick →
//! `Op::PlayCardFromZone { Zone::Trash, free: true, trigger_on_play: false }`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_078::PLAY_GATE;
use crate::decision::prompt::catalog::bt5_078::PLAY_PICK;

/// "[On Deletion] You may play 1 level 3 purple Digimon card from your trash without paying its
/// memory cost. Any [On Play] effects … don't activate." — the clause printed identically on
/// BT5-078/079/081. The candidate set is the controller's trash filtered to Digimon, level 3,
/// purple; a labeled yes/no gate then the mandatory pick → a free, `[On Play]`-suppressed play.
/// (Authored per-card rather than in `common.rs` per the chunk-3 file-only scope; the
/// three callers — BT5-078/079/081 — each own a copy, the only difference being which box `When`
/// they hang it on. Whole-card ownership: this copy is private to this file.)
fn play_lv3_purple_from_trash_no_onplay(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().equal_to(3)
                    && d.printed_colors().contains(&Color::Purple)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(j).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: false, // "Any [On Play] effects … don't activate"
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-078",
    name: "ジョーカーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::WIZARD],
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
            "[On Deletion] You may play 1 level 3 purple Digimon card from your trash without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate.",
            "【消滅時】自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
            "【消滅時】從我方廢卡區中，使1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
            "【消灭时】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| play_lv3_purple_from_trash_no_onplay(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A level-3 purple Digimon WITH an [On Play] that would gain memory — proves [On Play] is
    // suppressed when played by this effect.
    static LV3_PURPLE: CardDef = CardDef {
        number: "T-L3P",
        name: "Lv3purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 3,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    fn delete_one(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(iid),
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static EFFKILL: CardDef = CardDef {
        number: "T-EFK",
        name: "Effkillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // p1 deletes p0's Jokermon by effect; its [On Deletion] plays a lv3 purple Digimon from p0's
    // trash for free, with its [On Play] suppressed (no +3 memory).
    #[test]
    fn on_deletion_plays_lv3_purple_from_trash_without_on_play() {
        let reg = Registry::new(vec![&CARD, &LV3_PURPLE, &BIG, &EFFKILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["BT5-078"])); // p0's Jokermon (to be deleted)
        g.players[0].trash = vec!["T-L3P".into()]; // a lv3 purple in trash
        g.players[1].battle.push(stack_of(11, &["T-BIG"])); // p1 red source (§4-22)
        g.players[1].hand = vec!["T-EFK".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // delete Jokermon
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the free play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the trash card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // Jokermon deleted
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-L3P")),
            "the lv3 purple was played from trash"
        );
        assert!(
            c.players[0].trash.iter().all(|x| x != "T-L3P"),
            "it left the trash"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before,
            "[On Play] suppressed ⇒ no +3 memory"
        );
    }
}
