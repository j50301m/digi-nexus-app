//! ST6-16 Nail Bone（ネイルボーン） — Purple Option, play cost 7.
//! Effect: [Main] You may play 1 purple level 3 Digimon card and 1 purple level 4 Digimon card
//!   from your trash without paying their memory costs. Any [On Play] effects on Digimon played
//!   with this effect don't activate.
//! Inherited: (none)
//! Security: [Security] You may play 1 purple level 4 or lower Digimon card from your trash
//!   without paying its memory cost. Any [On Play] effects on Digimon played with this effect
//!   don't activate.
//!
//! N-B play-without-`[On Play]`: `Op::PlayCardFromZone{trigger_on_play: false}` plays from the
//! trash for free while muting `Event::Played`. `[Main]` plays up to one purple Lv.3 and one
//! purple Lv.4; the two trash positions are picked pre-op, so the two play ops are emitted in
//! **descending index order** (remove high→low) to keep the lower index valid.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st6_16::LV3_PICK;
use crate::decision::prompt::catalog::st6_16::LV4_PICK;
use crate::decision::prompt::catalog::st6_16::SEC_PICK;

fn play_no_trigger(player: Pid, index: usize) -> Op {
    Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player,
        zone: Zone::Trash,
        index,
        trigger_on_play: false,
        then_grant: None,
        enters_suspended: false,
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST6-16",
    name: "ネイルボーン",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(7),
    effect_texts: &[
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
                "[Main] You may play 1 purple level 3 Digimon card and 1 purple level 4 Digimon card from your trash without paying their memory costs. Any [On Play] effects on Digimon played with this effect don't activate.",
                "【メイン】自分のトラッシュから、紫のLv.3のデジモンカード1枚と紫のLv.4のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【主要】從我方廢卡區中，使1張紫色Lv.3的數碼寶貝卡和1張紫色Lv.4的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
                "【主要】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌和1张Lv.4的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 purple level 4 or lower Digimon card from your trash without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate.",
                "【セキュリティ】自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【安全區】從我方廢卡區中，使1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
                "【安防】可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                let lv3 = ctx.pick_zone_cards_prompt(
                    p,
                    CardZone::Trash,
                    CardFilter::any()
                        .card_type(CardType::Digimon)
                        .color(Color::Purple)
                        .min_level(3)
                        .max_level(3),
                    0,
                    1,
                    &LV3_PICK,
                )?;
                let lv4 = ctx.pick_zone_cards_prompt(
                    p,
                    CardZone::Trash,
                    CardFilter::any()
                        .card_type(CardType::Digimon)
                        .color(Color::Purple)
                        .min_level(4)
                        .max_level(4),
                    0,
                    1,
                    &LV4_PICK,
                )?;
                // Both picks index the SAME (pre-op) trash; play high→low so the first
                // removal doesn't shift the second index.
                let mut idxs: Vec<usize> = lv3.into_iter().chain(lv4).collect();
                idxs.sort_unstable_by(|a, b| b.cmp(a));
                Ok(Outcome::Sequence(
                    idxs.into_iter().map(|i| play_no_trigger(p, i)).collect(),
                ))
            },
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let picks = ctx.pick_zone_cards_prompt(
                        ctx.controller,
                        CardZone::Trash,
                        CardFilter::any()
                            .card_type(CardType::Digimon)
                            .color(Color::Purple)
                            .max_level(4),
                        0,
                        1,
                        &SEC_PICK,
                    )?;
                    Ok(Outcome::Sequence(
                        picks
                            .into_iter()
                            .map(|i| play_no_trigger(ctx.controller, i))
                            .collect(),
                    ))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.3 with an [On Play] that would gain 5 memory — used to prove the trigger
    // is suppressed when played by Nail Bone.
    static ON_PLAY_LV3: CardDef = CardDef {
        number: "T-OP3",
        name: "OnPlay3",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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
                            delta: 5,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static PURPLE_LV4: CardDef = CardDef {
        number: "T-PL4",
        name: "Pl4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FIELD: CardDef = CardDef {
        number: "T-FLD",
        name: "Fldmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_plays_two_from_trash_and_suppresses_on_play() {
        let reg = Registry::new(vec![&CARD, &ON_PLAY_LV3, &PURPLE_LV4, &FIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // 10 − 7 (Nail Bone cost) = 3 on p0's side ⇒ turn doesn't end
        g.players[0].hand = vec!["ST6-16".into()];
        g.players[0].battle.push(on_field(1, "T-FLD")); // purple field card (§4-22 color req)
        g.players[0].trash = vec!["T-OP3".into(), "T-PL4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        ); // Lv.3 = OnPlay3
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // Lv.4 = Pl4mon
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-OP3".to_string()])
        ); // Lv.3 played
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-PL4".to_string()])
        ); // Lv.4 played
        assert_eq!(c.memory, 3); // 10 − 7; the +5 [On Play] did NOT fire (suppressed)
        assert!(c.players[0].trash.iter().any(|x| x == "ST6-16")); // option trashed
    }

    #[test]
    fn security_plays_one_from_trash_suppressing_on_play() {
        let reg = Registry::new(vec![&CARD, &ON_PLAY_LV3, &FIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-FLD")); // p0 attacker
        g.players[1].security = vec!["ST6-16".into()];
        g.players[1].trash = vec!["T-OP3".into()]; // p1's trash has an [On Play] Lv.3
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // p1 plays OnPlay3 free
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-OP3".to_string()])
        ); // played
        assert_eq!(c.memory, 0); // p1's +5 [On Play] suppressed ⇒ memory unmoved
    }
}
