//! ST6-04 Dracmon（ドラクモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Undead], Virus.
//! Digivolve: cost 0 from a Lv.2 Purple.
//! Effect: [On Play] You may return 1 purple Option card with a memory cost of 1 or 7 from
//!   your trash to your hand.
//! Inherited: (none)  /  Security: (none)
//!
//! The "memory cost of 1 or 7" is a disjoint set (= ST6 Death Claw cost 1 / Nail Bone cost 7),
//! which doesn't fit a min/max `CardFilter`, so the candidate list is built in-card and offered
//! via `Ctx::pick_from_cards_prompt` (optional 0-or-1); the chosen trash position feeds
//! `Op::MoveToHand` (Trash → hand, no shuffle).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st6_04::RETURN_GATE;
use crate::decision::prompt::catalog::st6_04::RETURN_PICK;

pub static CARD: CardDef = CardDef {
    number: "ST6-04",
    name: "ドラクモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Rookie,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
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
        id: "on-play",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] You may return 1 purple Option card with a memory cost of 1 or 7 from your trash to your hand.",
            "【登場時】自分のトラッシュから、紫の使用コスト1か7のオプションカード1枚を手札に戻せる。",
            "【登場時】可以從我方廢卡區中，將1張使用消耗值為1或7的紫色行動卡放回手牌。",
            "【登场时】可以从我方的废弃区中，将1张费用为1或7的紫色选项卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                let matching: Vec<(usize, CardId)> = ctx
                    .game
                    .trash(p)
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        ctx.registry.get(c).is_some_and(|d| {
                            d.is_option_card()
                                && d.printed_colors().contains(&Color::Purple)
                                && (ctx
                                    .option_use_cost(ctx.controller, CardZone::Trash, &d)
                                    .equal_to(1)
                                    || ctx
                                        .option_use_cost(ctx.controller, CardZone::Trash, &d)
                                        .equal_to(7))
                        })
                    })
                    .map(|(i, c)| (i, c.clone()))
                    .collect();
                if matching.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                let options: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
                let Some(chosen) = ctx.activate_selection(&RETURN_GATE, |ctx| {
                    ctx.pick_from_cards_prompt(options, 1, 1, &RETURN_PICK)
                })?
                else {
                    return Ok(Outcome::Nothing);
                };
                let indices: Vec<usize> = chosen
                    .iter()
                    .filter_map(|&j| matching.get(j).map(|(index, _)| *index))
                    .collect();
                if indices.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::MoveToHand {
                    player: p,
                    zone: CardZone::Trash,
                    indices,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPT1: CardDef = CardDef {
        number: "T-OP1",
        name: "Opt1",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static OPT7: CardDef = CardDef {
        number: "T-OP7",
        name: "Opt7",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPT4: CardDef = CardDef {
        number: "T-OP4",
        name: "Opt4",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4), // cost 4 ⇒ NOT eligible (only 1 or 7)
        ..CardDef::EMPTY
    };

    #[test]
    fn on_play_returns_a_cost_one_or_seven_purple_option() {
        let reg = Registry::new(vec![&CARD, &OPT1, &OPT7, &OPT4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["ST6-04".into()];
        // trash order: [OPT4 (ineligible), OPT1, OPT7]
        g.players[0].trash = vec!["T-OP4".into(), "T-OP1".into(), "T-OP7".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // "you may" gate: confirm intent.

        // Candidates = [OPT1, OPT7]; pick index 0 (OPT1).
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-OP1")); // returned to hand
        assert!(!c.players[0].trash.iter().any(|x| x == "T-OP1"));
        assert!(c.players[0].trash.iter().any(|x| x == "T-OP4")); // ineligible stays
        assert!(c.players[0].trash.iter().any(|x| x == "T-OP7")); // unchosen stays
    }

    #[test]
    fn on_play_may_decline() {
        let reg = Registry::new(vec![&CARD, &OPT1]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["ST6-04".into()];
        g.players[0].trash = vec!["T-OP1".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline
        assert!(e.committed().players[0].trash.iter().any(|x| x == "T-OP1")); // stayed in trash
    }
}
