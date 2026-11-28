//! BT7-074 Antylamon（アンティラモン） — Purple Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Holy Beast], Virus.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: [When Digivolving] You may play 1 purple Tamer card with a play cost of 3 or less from
//!         your trash without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - `[When Digivolving]`: a single optional "you may play 1 …" from the trash — a labeled yes/no
//!   gate, then (if any purple-Tamer-≤3 candidate exists) the card pick, played free by its own card
//!   type (Tamer → a Tamer instance). Reuses `play_one_card_from_zones_gated` (the shared body that
//!   carries the gate→pick decision-UX). No candidate → the whole clause is skipped.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_074::PLAY_GATE;

/// "1 purple Tamer card with a play cost of 3 or less".
fn purple_tamer_le3(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors().contains(&Color::Purple)
        && d.is_play_cost_at_most(3)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_tamer_le3, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT7-074",
    name: "アンティラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may play 1 purple Tamer card with a play cost of 3 or less from your trash without paying its memory cost.",
            "【進化時】自分のトラッシュから、紫の登場コスト3以下のテイマーカード1枚をコストを支払わずに登場できる。",
            "【進化時】從我方廢卡區中，1張紫色登場消耗值3以下的馴獸師卡不需耗費消耗值即可登場。",
            "【进化时】可以从我方的废弃区中，不支付费用登场1张登场费用不高于3的紫色驯兽师卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PTAMER: CardDef = CardDef {
        number: "T-PTMR",
        name: "木村輝一",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A purple Tamer too expensive (cost 4) — never a candidate.
    static BIGTAMER: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g
    }

    // [When Digivolving]: digivolve onto a purple Lv.4 → opt in → play the purple Tamer (cost 3)
    // from the trash for free (memory unchanged by the play). The Tamer enters the battle area.
    #[test]
    fn plays_purple_tamer_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &BASE, &PTAMER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"])); // Lv.4 purple source
        g.players[0].hand = vec!["BT7-074".into()];
        g.players[0].deck = vec!["T-BASE".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-PTMR".into()]; // the purple Tamer to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the play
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
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PTMR".to_string()),
            "the Tamer left the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top() == Some(&"T-PTMR".to_string())),
            "the purple Tamer entered the battle area"
        );
        // memory: 5 − 3 (digivolve cost) + 0 (free play) = 2.
        assert_eq!(crate::memory_from(c, 0), 2, "free play costs no memory");
    }

    // Boundary: only a cost-4 purple Tamer in the trash → no candidate, the clause is skipped (no
    // gate, no panic).
    #[test]
    fn skips_when_no_eligible_tamer() {
        let reg = Registry::new(vec![&CARD, &BASE, &BIGTAMER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT7-074".into()];
        g.players[0].deck = vec!["T-BASE".into()];
        g.players[0].trash = vec!["T-BIG".into()]; // cost 4 → never eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-BIG".to_string()),
            "the cost-4 Tamer stays in the trash"
        );
    }
}
