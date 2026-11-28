//! BT2-108 Night Raid（ナイトレイド） — Purple Option, play cost 2.
//! Effect: [Main] Play 1 purple level 3 Digimon card from your trash without paying its memory
//!         cost. Any [On Play] effects on the Digimon played with this effect don't activate.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! [Main] is a MANDATORY single play-from-trash with `[On Play]` suppressed — modelled like
//! ST6-16's `Op::PlayCardFromZone{ free, trigger_on_play: false }` (the shared `play_one_card…`
//! helper plays WITH `[On Play]`, so it can't be used here). The pick auto-resolves to none with
//! an empty candidate set. `[Security]` runs the same body (factored into `play_lv3`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_108::LV3_PICK;

fn play_lv3(ctx: &Ctx) -> RunResult {
    let picks = ctx.for_play(
        ctx.controller,
        CardZone::Trash,
        ctx.pick_zone_cards_prompt(
            ctx.controller,
            CardZone::Trash,
            CardFilter::any()
                .card_type(CardType::Digimon)
                .color(Color::Purple)
                .min_level(3)
                .max_level(3),
            1,
            1,
            &LV3_PICK,
        ),
    )?;
    Ok(Outcome::Sequence(
        picks
            .into_iter()
            .map(|index| Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: ctx.controller,
                zone: Zone::Trash,
                index,
                trigger_on_play: false,
                then_grant: None,
                enters_suspended: false,
            })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-108",
    name: "ナイトレイド",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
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
                "[Main] Play 1 purple level 3 Digimon card from your trash without paying its memory cost. Any [On Play] effects on the Digimon played with this effect don't activate.",
                "【メイン】自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場させる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【主要】從我方廢卡區中，使1張紫色Lv.3的數碼寶貝不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
                "【主要】从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| play_lv3(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.3 with an [On Play] +5 memory — proves the trigger is suppressed.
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
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_plays_lv3_from_trash_suppressing_on_play() {
        let reg = Registry::new(vec![&CARD, &ON_PLAY_LV3, &FIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5; // 5 − 2 (Night Raid) = 3 on p0's side ⇒ turn doesn't end
        g.next_iid = 50;
        g.players[0].hand = vec!["BT2-108".into()];
        g.players[0].battle.push(on_field(1, "T-FLD")); // purple field card (§4-22 color req)
        g.players[0].trash = vec!["T-OP3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-OP3".to_string()])
        ); // played
        assert_eq!(c.memory, 3); // 5 − 2; the +5 [On Play] did NOT fire (suppressed)
        assert!(c.players[0].trash.iter().any(|x| x == "BT2-108")); // option trashed
    }

    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &FIELD, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "T-ATK")); // p0 attacker
        g.players[1].security = vec!["BT2-108".into()];
        g.players[1].trash = vec!["T-FLD".into()]; // p1's purple Lv.3 in trash
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // p1 plays the Lv.3 free
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-FLD".to_string()])
        );
    }
}
