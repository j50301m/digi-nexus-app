//! BT6-079 Murmukusmon（ムルムクスモン） — Purple Digimon, Lv.6, DP 10000, play cost 11, Mega, [Demon Lord], Virus.
//! Digivolve: Purple Lv.5: Cost 3.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon
//!         it was battling.)
//!         [On Deletion] If you have 10 or more cards in your trash, you may play 1 [Ornismon] from
//!         your trash without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - printed ＜Retaliation＞ icon → `properties: &[Property::Retaliation]`.
//! - effect[0] `[On Deletion]` (`When::OnDeletion`): IF the controller has ≥10 trash cards (Q1468:
//!   the deleted card itself is already in the trash when this checks, so 9-then-deleted counts),
//!   "you may play 1 [Ornismon] from your trash without paying the cost" — gated yes/no then the
//!   pick (`play_one_card_from_zones_gated(&[Zone::Trash], ..)`). `[Ornismon]` = exact name.

use crate::card_query::catalog::bt6_079 as query;
use crate::cards::prelude::*;

fn ornismon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
}

use crate::decision::prompt::catalog::bt6_079::PLAY_GATE;

fn on_deletion_play_ornismon(ctx: &ActivationCtx) -> RunResult {
    // Q1468: the [On Deletion] checks the trash AFTER the card has moved there.
    if ctx.game.trash_len(ctx.controller) < 10 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], ornismon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT6-079",
    name: "ムルムクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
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
    traits: &[crate::TypeTrait::DEMON_LORD],
    properties: &[Property::Retaliation],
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
            "[On Deletion] If you have 10 or more cards in your trash, you may play 1 [Ornismon] from your trash without paying its memory cost.",
            "【消滅時】自分のトラッシュが10枚以上のとき、自分のトラッシュから、「オニスモン」1枚をコストを支払わずに登場できる。",
            "【消滅時】我方廢卡區有10張卡片以上時，從我方廢卡區中，1張「奧尼斯獸」不需耗費消耗值即可登場。",
            "【消灭时】当我方的废弃区中有10张或更多卡牌时，可以从我方的废弃区中，不支付费用登场1张“奥尼斯兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_play_ornismon(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ORNISMON: CardDef = CardDef {
        number: "T-ORN",
        name: "オニスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(t),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_retaliation() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-079"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    // [On Deletion] with trash ≥10 (after Murmukusmon hits the trash): opt in, play Ornismon free.
    #[test]
    fn on_deletion_plays_ornismon_when_trash_full() {
        let reg = Registry::new(vec![&CARD, &ORNISMON, &FILLER, &KILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's effect deletes Murmukusmon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.players[0].battle.push(stack_of(1, &["BT6-079"]));
        // 9 in trash now (Ornismon + 8 filler); +Murmukusmon on deletion = 10.
        g.players[0].trash = vec![
            "T-ORN".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
        ];
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![1])); // delete Murmukusmon
        while r == StepResult::AwaitDecision {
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ORN")),
            "Ornismon played from trash for free"
        );
    }

    // trash < 10 → no Ornismon play (the condition fails).
    #[test]
    fn no_play_when_trash_too_small() {
        let reg = Registry::new(vec![&CARD, &ORNISMON, &KILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.players[0].battle.push(stack_of(1, &["BT6-079"]));
        g.players[0].trash = vec!["T-ORN".into()]; // +Murmukusmon = 2, far below 10
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let r = e.answer_choice(Answer::Iids(vec![1])); // delete Murmukusmon → no further decision
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ORN"),
            "Ornismon stayed in the trash"
        );
    }
}
