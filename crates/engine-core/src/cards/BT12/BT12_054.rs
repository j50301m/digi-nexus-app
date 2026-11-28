//! BT12-054 Jagamon（ジャガモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Vaccine, [Vegetation].
//! Digivolve: Green Lv.4: Cost 3.
//! [Effect] [On Deletion] You may play up to 2 [Yakiimon] and/or [Potamon] from your hand without
//!          paying the costs.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - `[On Deletion]`: an "up to 2" mass free-play from HAND of cards named [Yakiimon] OR [Potamon]
//!   (the cap of 2 is combined across the two names). An "up to N" mass pick is LABEL-ONLY (not a
//!   yes/no gate, per the decision-UX rule), min 0 → max min(eligible, 2). Played by `Op::PlayCardFromZone`
//!   (free), emitted in DESCENDING hand-index order so each removal keeps the lower indices valid
//!   (the BT11-086 idiom).

use crate::card_query::catalog::bt12_054 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_054::PLAY_PICK;

/// "[Yakiimon] and/or [Potamon]" — a Digimon named [Yakiimon] OR [Potamon] (alias-aware).
fn yakiimon_or_potamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_2.matches(&d))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(yakiimon_or_potamon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "up to 2" — label-only mass pick, 0..=min(eligible, 2).
    let max = (cands.len().min(2)) as u8;
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let picked = ctx.for_play(
        ctx.controller,
        CardZone::Hand,
        ctx.pick_from_cards_prompt(opts, 0, max, &PLAY_PICK),
    )?;
    if picked.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Map to hand indices; play each free, in DESCENDING index order (index-safe removal).
    let mut indices: Vec<usize> = picked
        .iter()
        .filter_map(|&j| cands.get(j).map(|(i, _)| *i))
        .collect();
    indices.sort_unstable_by(|a, b| b.cmp(a));
    let ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
        sources: indices
            .into_iter()
            .map(|index| PlaySource::Zone {
                player: p,
                zone: Zone::Hand,
                index,
            })
            .collect(),
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }
    .into_ops();
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-054",
    name: "ジャガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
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
            "[On Deletion] You may play up to 2 [Yakiimon] and/or [Potamon] from your hand without paying the costs.",
            "【消滅時】自分の手札から、「ヤキイモン」か「ポテモン」2枚までをコストを支払わずに登場できる。",
            "【消滅時】從我方手牌中，至多2張「烤地瓜獸」或「薯條獸」不需耗費消耗值即可登場。",
            "【消灭时】可以从我方的手牌中，不支付费用登场最多2张“烤薯兽”或“薯条兽”。",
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

    static YAKIIMON: CardDef = CardDef {
        number: "T-YAK",
        name: "ヤキイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static POTAMON: CardDef = CardDef {
        number: "T-POT",
        name: "ポテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: play both a [Yakiimon] and a [Potamon] from hand for free; a non-matching card stays.
    #[test]
    fn on_deletion_plays_up_to_two_named_free() {
        // A p1 [Main] that deletes Jagamon (iid 1).
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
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
        let reg = Registry::new(vec![&CARD, &YAKIIMON, &POTAMON, &OTHER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (deletion can happen any time)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-054"]));
        g.players[0].hand = vec!["T-YAK".into(), "T-OTH".into(), "T-POT".into()];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Pick both named cards (options preserve filtered order: [Yakiimon], [Potamon]).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let on_field = |name: &str| {
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(name))
        };
        assert!(on_field("T-YAK"), "[Yakiimon] played free");
        assert!(on_field("T-POT"), "[Potamon] played free");
        // The non-matching card stays in hand.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OTH".to_string()),
            "non-matching card untouched"
        );
    }
}
