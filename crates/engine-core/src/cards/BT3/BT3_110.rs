//! BT3-110 Necrophobia（ネクロフォビア） — Purple Option, play cost 5.
//! Effect: [Main] Play 1 level 5 purple Digimon card from your trash without paying its memory
//!         cost. Any [On Play] effects on Digimon played with this effect don't activate.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]`: a MANDATORY pick of 1 level-5 purple Digimon card in the trash (do-what-you-can: no
//!   candidate ⇒ no-op), played free via `Op::PlayCardFromZone{zone: Trash, free: true,
//!   trigger_on_play: false}` — the `trigger_on_play: false` suppresses its `[On Play]` ("Any [On
//!   Play] effects … don't activate", the ＜Fortitude＞ / ST6-16 Nail Bone path).
//! - `[Security]` "Activate this card's [Main] effect": the same body runs in the `[Security]` box.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_110::PLAY_PICK;

/// Shared [Main]/[Security] body: play 1 level-5 purple Digimon card from the trash for free,
/// its [On Play] suppressed.
fn necrophobia(ctx: &Ctx) -> RunResult {
    let picks = ctx.for_play(
        ctx.controller,
        CardZone::Trash,
        ctx.pick_zone_cards_prompt(
            ctx.controller,
            CardZone::Trash,
            CardFilter::any()
                .card_type(CardType::Digimon)
                .color(Color::Purple)
                .max_level(5)
                .min_level(5),
            1,
            1,
            &PLAY_PICK,
        ),
    )?;
    let Some(&index) = picks.first() else {
        return Ok(Outcome::Nothing); // no level-5 purple Digimon in the trash
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: ctx.controller,
        zone: Zone::Trash,
        index,
        trigger_on_play: false,
        then_grant: None,
        enters_suspended: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-110",
    name: "ネクロフォビア",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(5),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Play 1 level 5 purple Digimon card from your trash without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate.",
                "【メイン】自分のトラッシュから、紫のLv.5のデジモンカード1枚をコストを支払わずに登場させる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【主要】從我方廢卡區中，使1張紫色Lv.5的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。」的效果。",
                "【主要】从我方的废弃区中，不支付费用登场1张Lv.5的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| necrophobia(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| necrophobia(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A level-5 purple Digimon with an [On Play] that, if it fired, would gain 3 memory — we assert
    // it does NOT fire (trigger_on_play: false).
    static LV5_PURPLE: CardDef = CardDef {
        number: "T-LV5P",
        name: "Lv5Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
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
                            delta: 3,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A level-4 purple Digimon — NOT a candidate (wrong level).
    static LV4_PURPLE: CardDef = CardDef {
        number: "T-LV4P",
        name: "Lv4Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A purple source on p0's field satisfies the §4-22 colour requirement.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: plays the level-5 purple Digimon from trash for free; its [On Play] does NOT fire.
    #[test]
    fn plays_level5_purple_from_trash_without_on_play() {
        let reg = Registry::new(vec![&CARD, &LV5_PURPLE, &LV4_PURPLE, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT3-110".into()];
        g.players[0].trash = vec!["T-LV4P".into(), "T-LV5P".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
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
                DecisionKind::ChooseCards { options, .. } => {
                    // pick the level-5 purple Digimon (T-LV5P) among the trash candidates.
                    let idx = options
                        .iter()
                        .position(|o| o.as_str() == "T-LV5P")
                        .expect("T-LV5P offered");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LV5P")),
            "the level-5 purple Digimon entered the battle area"
        );
        // Its [On Play] +3 memory did NOT fire — using the Option cost 5 left memory at +1 on p0's
        // side (6 starting − 5 cost = 1). A fired [On Play] would have pushed it to +4.
        assert_eq!(
            c.memory, 1,
            "the played Digimon's [On Play] did not activate"
        );
    }

    // [Security] activates the [Main] effect (plays from trash too).
    #[test]
    fn security_plays_from_trash() {
        let reg = Registry::new(vec![&CARD, &LV5_PURPLE, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[1].security = vec!["BT3-110".into()];
        g.players[1].trash = vec!["T-LV5P".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().map(|d| d.kind.selection_kind().clone());
            r = match kind {
                Some(DecisionKind::ChooseCards { options, .. }) => {
                    let idx = options
                        .iter()
                        .position(|o| o.as_str() == "T-LV5P")
                        .expect("T-LV5P offered");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LV5P")),
            "the [Security] played the level-5 purple Digimon from the defender's trash"
        );
    }
}
