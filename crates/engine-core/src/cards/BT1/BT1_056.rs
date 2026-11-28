//! BT1-056 Petermon（ピーターモン） — Yellow Lv.4 Digimon, DP 5000, play cost 5, Champion, [Fairy], Data.
//! Digivolve: Lv.3 Yellow: Cost 2.
//! Effect: [On Play] You may play 1 [Tinkermon] from your hand or recycle bin without paying its
//!         memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! `play_one_card_from_zones_gated` over hand + trash, accepting the exactly-named [Tinkermon]
//! Digimon card (§A7 alias-aware): a labeled yes/no gate then the mandatory card pick.

use crate::card_query::catalog::bt1_056 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_056::PLAY_TINKERMON_GATE;

fn is_tinkermon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        is_tinkermon,
        &PLAY_TINKERMON_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT1-056",
    name: "ピーターモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] You may play 1 [Tinkermon] from your hand or recycle bin without paying its memory cost.",
            "【登場時】自分の手札かトラッシュから、「ティンカーモン」1枚をコストを支払わずに登場できる。",
            "【登場時】從我方的手牌或廢卡區中，可不耗費消耗值使1張「叮克獸」登場。",
            "【登场时】可以从我方的手牌或废弃区中不支付费用登场1张“汀克兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TINKERMON: CardDef = CardDef {
        number: "BT1-047",
        name: "ティンカーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn on_play_plays_tinkermon_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &TINKERMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        // Petermon already on the field, drive its [On Play] via a re-played path: put it in hand.
        g.players[0].hand = vec!["BT1-056".into(), "BT1-047".into()];
        let mut e = Engine::new(g, &reg);
        // Play Petermon (cost 5, memory 5 → 0, stays p0's side).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Yes-gate, then the (forced single) Tinkermon pick — : a forced pick still prompts.

        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        // Both Petermon and Tinkermon are now on the field; the Tinkermon was free.
        assert_eq!(e.committed().players[0].battle.len(), 2);
        assert!(e.committed().players[0].hand.is_empty());
    }

    #[test]
    fn declining_the_gate_plays_nothing_extra() {
        let reg = Registry::new(vec![&CARD, &TINKERMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT1-056".into(), "BT1-047".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        // Only Petermon entered; Tinkermon stays in hand.
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert_eq!(e.committed().players[0].hand, vec!["BT1-047".to_string()]);
    }
}
