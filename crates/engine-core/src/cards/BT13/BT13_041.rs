//! BT13-041 Chirinmon（チィリンモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Vaccine, [Holy Beast].
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing the top card of
//!         your security stack, prevent that deletion.)
//! Inherited: [On Deletion] You may play 1 [Kudamon] from your hand or trash suspended without
//!            paying the cost.
//! Security: (none)
//!
//! - printed ＜Barrier＞ via `Property::Barrier` (the engine-fixed §16-25 keyword).
//! - inherited `[On Deletion]`: optionally play 1 [Kudamon] from hand or trash SUSPENDED for free.
//!   A labeled yes/no gate then a mandatory labeled pick over the hand+trash candidates (skipped
//!   when none); the played Digimon enters suspended (`enters_suspended: true`).

use crate::card_query::catalog::bt13_041 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_041::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_041::PLAY_PICK;

/// "[Kudamon]" — exactly named (alias-aware). The (BT13-034) Kudamon-line base.
fn kudamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
}

/// Inherited `[On Deletion]`: play 1 [Kudamon] from hand/trash suspended free. A bespoke gated
/// play (the shared `play_one_card_from_zones_gated` enters UN-suspended; here it must be
/// `enters_suspended`).
fn play_kudamon_suspended(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(kudamon) {
            cands.push((Zone::Hand, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(kudamon) {
            cands.push((Zone::Trash, i, c.clone()));
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|(z, _, _)| match z {
                Zone::Trash => CardZone::Trash,
                _ => CardZone::Hand,
            })
            .collect();
        let Some((zone, index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_zoned_prompt(opts, zones, 1, 1, &PLAY_PICK),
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
            zone,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: true,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-041",
    name: "チィリンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    properties: &[Property::Barrier],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] You may play 1 [Kudamon] from your hand or trash suspended without paying the cost.",
            "【消滅時】自分の手札かトラッシュから、「クダモン」1枚をコストを支払わずにレスト状態で登場できる。",
            "【消滅時】從我方的手牌或廢卡區中，1張「管狐獸」不需耗費消耗值即可以休息狀態登場。",
            "【消灭时】可以从我方的手牌或废弃区中，不支付费用以休息状态登场1张“管狐兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| play_kudamon_suspended(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KUDAMON: CardDef = CardDef {
        number: "T-KUD",
        name: "クダモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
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

    #[test]
    fn has_printed_barrier() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT13-041"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
    }

    // inherited [On Deletion]: when the buried Chirinmon's carrier is deleted, play a [Kudamon]
    // from hand suspended for free.
    #[test]
    fn inherited_plays_kudamon_suspended() {
        let reg = Registry::new(vec![&CARD, &KUDAMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // iid 1: a top over a buried Chirinmon (inherited [On Deletion] live).
        g.players[0].battle.push(inst(1, &["BT13-041", "T-KUD"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-KUD".into()];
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
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["T-KUD".to_string()])
            .expect("Kudamon was played from hand");
        assert!(played.suspended, "the [Kudamon] entered suspended");
        assert!(c.players[0].hand.is_empty());
    }
}
