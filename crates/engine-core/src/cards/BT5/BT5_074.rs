//! BT5-074 Troopmon（トループモン） — Purple Digimon, Lv.4, DP 3000, play cost 4, Champion, [Undead], Data.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: [On Deletion] You may play 1 [Troopmon] from your hand without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! M1 (`When::OnDeletion`, self-trigger): an optional "you may play 1 [Troopmon] from your hand
//! without paying its memory cost" — `common::play_one_card_from_zones_gated` (hand-only, a labeled
//! yes/no gate then the mandatory card pick, decision-UX rule). The candidate predicate is "a card
//! named [Troopmon]" (`name_is`, alias-aware). No "[On Play] don't activate" text, so the played
//! Troopmon fires its [On Play] normally (the helper plays with `trigger_on_play: true`).

use crate::card_query::catalog::bt5_074 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_074::PLAY_TROOPMON_GATE;

fn is_troopmon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT5-074",
    name: "トループモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::UNDEAD],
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
            "[On Deletion] You may play 1 [Troopmon] from your hand without paying its memory cost.",
            "【消滅時】自分の手札から、「トループモン」1枚をコストを支払わずに登場できる。",
            "【消滅時】從我方手牌中，1張「兵卒獸」不需耗費消耗值即可登場。",
            "【消灭时】可以从我方的手牌中，不支付费用登场1张“兵卒兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_troopmon, &PLAY_TROOPMON_GATE)
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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

    // p1 deletes p0's Troopmon by effect; its [On Deletion] then plays another Troopmon from p0's
    // hand for free.
    #[test]
    fn on_deletion_plays_a_troopmon_from_hand_for_free() {
        let reg = Registry::new(vec![&CARD, &BIG, &EFFKILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["BT5-074"])); // p0's Troopmon (to be deleted)
        g.players[0].hand = vec!["BT5-074".into()]; // another Troopmon in hand
        g.players[1].battle.push(stack_of(11, &["T-BIG"])); // p1 red source (§4-22)
        g.players[1].hand = vec!["T-EFK".into()];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // delete Troopmon
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the free play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the hand Troopmon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The original Troopmon (iid 1) was deleted; a new Troopmon entered p0's battle area free,
        // and the hand is now empty.
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT5-074")),
            "a Troopmon was played from hand"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "the hand Troopmon left the hand"
        );
    }
}
