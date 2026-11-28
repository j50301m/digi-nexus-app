//! BT10-018 Gaossmon（ガオスモン） — Blue Digimon, Lv.3, DP 1000, play cost 3, Rookie, Virus, [Reptile]/[Blue Flare].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [On Deletion] You may play 1 level 4 Digimon card with [Blue Flare] in its traits from your
//!         hand suspended without paying its play cost.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]` (`When::OnDeletion`, top-box, self-trigger): an optional "you may play 1 …" — a
//! labeled yes/no gate (offered only when a Lv.4 [Blue Flare] Digimon is in hand), then the
//! mandatory labeled pick, played FREE and ENTERING SUSPENDED (`Op::PlayCardFromZone{Hand, free,
//! enters_suspended:true}`). No candidate ⇒ the whole box skips silently.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_018::PLAY_GATE;
use crate::decision::prompt::catalog::bt10_018::PLAY_PICK;

/// A Lv.4 Digimon with [Blue Flare] in its traits (the §A7 rule-trait view).
fn lv4_blue_flare(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(4)
        && crate::card_query::catalog::bt10_018::TRAIT_EXACT_1.matches(&d)
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(lv4_blue_flare))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pick) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: true,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-018",
    name: "ガオスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::BLUE_FLARE],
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
            "[On Deletion] You may play 1 level 4 Digimon card with [Blue Flare] in its traits from your hand suspended without paying its play cost.",
            "【消滅時】自分の手札から、特徴に「ブルーフレア」を持つLv.4のデジモンカード1枚をコストを支払わずにレスト状態で登場できる。",
            "【消滅時】從我方手牌中，1張擁有「Blue Flare」特徵Lv.4的數碼寶貝卡不需耗費消耗值即可以休息狀態登場。",
            "【消灭时】可以从我方的手牌中，不支付费用以休息状态登场1张拥有“蓝色闪耀”特征的Lv.4数码宝贝卡牌。",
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

    static BF4: CardDef = CardDef {
        number: "T-BF4",
        name: "BlueFlare4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plain4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Main]-activated card that deletes iid 1 (drives the real OnDeletion trigger).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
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
    fn on_deletion_plays_lv4_blue_flare_suspended_free() {
        let reg = Registry::new(vec![&CARD, &BF4, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT10-018"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-BF4".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-BF4"));
        assert!(played.is_some(), "Lv.4 [Blue Flare] played");
        assert!(played.is_some_and(|i| i.suspended), "entered suspended");
        assert_eq!(
            before, c.memory,
            "played for free (Activate Main pays nothing here)"
        );
    }

    #[test]
    fn no_blue_flare_in_hand_no_gate() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT10-018"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-P4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "no gate without a Lv.4 [Blue Flare]"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-P4".to_string()),
            "plain Lv.4 not played"
        );
    }
}
