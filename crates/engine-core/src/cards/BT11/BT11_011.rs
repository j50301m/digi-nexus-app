//! BT11-011 Birdramon（バードラモン） — Red Digimon, Lv.4, DP 5000, play cost 5, Champion, [Giant Bird], Vaccine.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!         opponent to attack it instead.)
//! Inherited: [On Deletion] You may play 1 red Tamer card with a play cost of 4 or less from your
//!            hand without paying the cost.
//! Security: (none)
//!
//! - ＜Blocker＞: printed icon (`Property::Blocker`).
//! - inherited `[On Deletion]`: a single optional "you may play 1 …" → a labeled yes/no gate, then a
//!   mandatory pick (offered only when a candidate exists), played free from hand. Candidate = a red
//!   Tamer with play cost ≤ 4. Shared `common::play_one_card_from_zones_gated` over `Zone::Hand`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_011::PLAY_GATE;

fn red_tamer_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors().contains(&Color::Red)
        && d.is_play_cost_at_most(4)
}

fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], red_tamer_le4, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT11-011",
    name: "バードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    properties: &[Property::Blocker],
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
            "[On Deletion] You may play 1 red Tamer card with a play cost of 4 or less from your hand without paying the cost.",
            "【消滅時】自分の手札から、登場コスト4以下の赤のテイマーカード1枚をコストを支払わずに登場できる。",
            "【消滅時】從我方手牌中，1張登場消耗值4以下的紅色馴獸師卡不需耗費消耗值即可登場。",
            "【消灭时】可以从我方的手牌中，不支付费用登场1张登场费用不高于4的红色驯兽师卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RED_TAMER4: CardDef = CardDef {
        number: "T-RT4",
        name: "RedTamer4",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A red Tamer with cost 5 → NOT eligible.
    static RED_TAMER5: CardDef = CardDef {
        number: "T-RT5",
        name: "RedTamer5",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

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

    // [On Deletion]: opt in → play the cost-4 red Tamer from hand for free.
    #[test]
    fn on_deletion_plays_red_tamer_le4_free() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RED_TAMER4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 deletes p0's carrier
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        // p0: a carrier over a buried Birdramon (inherited box live) + the Tamer in hand.
        g.players[0].battle.push(inst(1, &["BT11-011", "T-CAR"]));
        g.players[0].hand = vec!["T-RT4".into()];
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let before_mem = e.committed().memory;
        let mut r = e.act(Action::ActivateMain { iid: 3 });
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RT4")),
            "the red Tamer (cost 4) was played"
        );
        assert_eq!(c.memory, before_mem, "played for free (no memory paid)");
    }

    // A cost-5 red Tamer is NOT eligible → no gate offered.
    #[test]
    fn on_deletion_skips_when_no_eligible_tamer() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RED_TAMER5, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-011", "T-CAR"]));
        g.players[0].hand = vec!["T-RT5".into()];
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 3 });
        assert_eq!(r, StepResult::Idle, "no cost-≤4 red Tamer → no prompt");
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RT5")),
            "the cost-5 Tamer was not played"
        );
    }
}
