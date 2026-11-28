//! EX1-063 VenomMyotismon（ヴェノムヴァンデモン） — Digimon / Purple / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Dark Animal].
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon
//!         it was battling.)
//!         [When Attacking][Once Per Turn] You may play 1 purple level 4 or lower Digimon card with
//!         ＜Retaliation＞ from your trash without paying its memory cost. Any [On Play] effects on
//!         Digimon played with this effect don't activate.
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q3249: the played card must have ＜Retaliation＞ as a PRINTED keyword (its own top box); a card
//!          that has ＜Retaliation＞ only as an INHERITED effect does NOT qualify.
//!
//! - printed ＜Retaliation＞ → `properties: &[Property::Retaliation]` (BT2-080 Piedmon idiom).
//! - `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Top`, `once_per_turn: true`):
//!   an OPTIONAL "you may play 1" — a labeled yes/no gate FIRST (offered only when the trash holds a
//!   candidate), then a mandatory single pick, then `Op::PlayCardFromZone { free: true,
//!   trigger_on_play: false }` (the §7-1 free play with the played Digimon's `[On Play]` suppressed).
//!   Q3249: the candidate predicate reads the card's PRINTED keyword list (`def.properties`) for
//!   `Property::Retaliation` — an inherited-effect ＜Retaliation＞ lives in the inherited box (a
//!   role-scoped grant), NOT in `properties`, so it is correctly excluded. `CardFilter` can't express
//!   a keyword criterion, so the candidate list is built by hand and picked with `pick_from_cards`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_063::PLAY_GATE;
use crate::decision::prompt::catalog::ex1_063::PLAY_PICK;

/// Q3249: a PRINTED ＜Retaliation＞ purple Lv.≤4 Digimon card (the trash candidate). The printed
/// keyword lives in `def.properties`; an inherited-only ＜Retaliation＞ never lands there.
fn purple_le4_printed_retaliation(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Purple)
        && d.is_level_at_most(4)
        && d.printed_properties()
            .iter()
            .any(|p| matches!(p, Property::Retaliation))
}

fn when_attacking_play_retaliation(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(purple_le4_printed_retaliation)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // Optional "you may": labeled gate first, offered only when a candidate exists.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let pick = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
        )?;
        let Some((index, _)) = pick.first().and_then(|&j| cands.get(j)).cloned() else {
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
    number: "EX1-063",
    name: "ヴェノムヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    properties: &[Property::Retaliation],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] You may play 1 purple level 4 or lower Digimon card with ＜Retaliation＞ from your trash without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate.",
            "【アタック時】［ターンに1回］自分のトラッシュから、≪道連れ≫を持つ紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
            "【攻擊時】［每回合1次］從我方廢卡區中，1張持有《同行》的紫色Lv.4以下數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
            "【攻击时】[每回合1次]可以从我方的废弃区中，不支付费用登场1张拥有《同归于尽》效果且等级不高于Lv.4的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_play_retaliation(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.4 with printed ＜Retaliation＞ AND an [On Play] +5 memory — proves suppression.
    static RETAL_LV4: CardDef = CardDef {
        number: "T-RET4",
        name: "Ret4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Retaliation],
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
                            delta: 5,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A purple Lv.4 WITHOUT ＜Retaliation＞ — not a candidate (Q3249 keyword gate).
    static PLAIN_LV4: CardDef = CardDef {
        number: "T-PL4",
        name: "Pl4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A small suspended opponent Digimon — a legal §11-2-7-1 attack target.
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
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

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &RETAL_LV4, &PLAIN_LV4, &SMALL])
    }

    // [When Attacking]: pay the gate → the purple Lv.4 ＜Retaliation＞ Digimon is free-played from the
    // trash and its [On Play] +5 is suppressed. The non-＜Retaliation＞ Lv.4 is never offered.
    #[test]
    fn when_attacking_plays_retaliation_from_trash_suppressing_on_play() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        g.phase = Phase::Main;
        g.memory = 3;
        g.next_iid = 40;
        let mut venom = inst(1, &["EX1-063"]);
        venom.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(venom);
        g.players[0].trash = vec!["T-PL4".into(), "T-RET4".into()]; // only T-RET4 is a candidate
        let mut opp = inst(9, &["T-SMALL"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut saw_gate = false;
        let mut saw_pick = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(PLAY_GATE.text()))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if d.prompt.label.as_ref() == Some(PLAY_GATE.text()) => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. }
                    if d.prompt.label.as_ref() == Some(&PLAY_PICK) =>
                {
                    // Only the ＜Retaliation＞ card is offered.
                    assert_eq!(options, vec!["T-RET4".to_string()]);
                    saw_pick = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate && saw_pick, "the gate + pick were offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-RET4".to_string()]),
            "the ＜Retaliation＞ Lv.4 was free-played from the trash"
        );
        assert_eq!(
            c.memory, 3,
            "the played Digimon's [On Play] +5 was suppressed"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-RET4"),
            "the played card left the trash"
        );
    }

    // No ＜Retaliation＞ candidate in the trash → the gate is never offered (the attack proceeds).
    #[test]
    fn no_candidate_never_prompts() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        g.phase = Phase::Main;
        g.memory = 3;
        g.next_iid = 40;
        let mut venom = inst(1, &["EX1-063"]);
        venom.entered_turn = 1;
        g.players[0].battle.push(venom);
        g.players[0].trash = vec!["T-PL4".into()]; // no ＜Retaliation＞ candidate
        let mut opp = inst(9, &["T-SMALL"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            assert_ne!(
                d.prompt.label.as_ref(),
                Some(PLAY_GATE.text()),
                "no gate offered"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-PL4".to_string()]),
            "nothing was played"
        );
    }

    #[test]
    fn has_printed_retaliation() {
        let reg = reg();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX1-063"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }
}
