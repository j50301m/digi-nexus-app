//! BT2-080 Piedmon（ピエモン） — Purple Digimon, Lv.6, DP 10000, play cost 12, Mega, [Wizard], Virus.
//! Digivolve: Purple Lv.5: Cost 3.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon
//!         it was battling.)
//!         [On Play] You may play up to 2 level 4 or lower purple Digimon cards from your trash
//!         without paying their memory costs. Any [On Play] effects on Digimon played with this
//!         effect don't activate.
//! Inherited: (none)
//! Security: (none)
//!
//! - printed ＜Retaliation＞ → `properties: &[Property::Retaliation]` (ST16-05 / ST10-13 idiom).
//! - `[On Play]` "up to 2" = a MASS pick (label only, no gate —), 0..=2 of the purple
//!   Lv≤4 trash candidates. Both picks index the SAME pre-op trash, so the play ops are emitted in
//!   **descending index order** (`Op::PlayCardFromZone` removes from the live trash at apply time,
//!   so removing the higher index first keeps the lower index valid — the ST6-16 precedent).
//!   `trigger_on_play: false` suppresses each played Digimon's `[On Play]`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_080::PLAY_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    let picks = ctx.for_play(
        ctx.controller,
        CardZone::Trash,
        ctx.pick_zone_cards_prompt(
            ctx.controller,
            CardZone::Trash,
            CardFilter::any()
                .card_type(CardType::Digimon)
                .color(Color::Purple)
                .max_level(4),
            0,
            2,
            &PLAY_PICK,
        ),
    )?;
    // Both indices point at the pre-op trash; play high→low so the first removal can't shift the
    // second index (the live-trash `remove(index)` is resolved at apply time).
    let mut idxs: Vec<usize> = picks;
    idxs.sort_unstable_by(|a, b| b.cmp(a));
    Ok(Outcome::Sequence(
        Simultaneous::PlayWithoutPaying {
            sources: idxs
                .into_iter()
                .map(|index| PlaySource::Zone {
                    player: ctx.controller,
                    zone: Zone::Trash,
                    index,
                })
                .collect(),
            trigger_on_play: false,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-080",
    name: "ピエモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Mega,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(12),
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
    traits: &[crate::TypeTrait::WIZARD],
    properties: &[Property::Retaliation],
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
            "[On Play] You may play up to 2 level 4 or lower purple Digimon cards from your trash without paying their memory costs. Any [On Play] effects on Digimon played with this effect don't activate.",
            "【登場時】自分のトラッシュから、紫のLv.4以下のデジモンカード2枚までをコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
            "【登場時】從我方廢卡區中，使至多2張紫色Lv.4以下的數碼寶貝不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
            "【登场时】可以从我方的废弃区中，不支付费用登场最多2张等级不高于Lv.4的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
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
    static PURPLE_LV5: CardDef = CardDef {
        number: "T-PL5",
        name: "Pl5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_retaliation() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT2-080"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    #[test]
    fn on_play_plays_two_from_trash_high_to_low_index() {
        let reg = Registry::new(vec![&CARD, &ON_PLAY_LV3, &PURPLE_LV4, &PURPLE_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 12; // hard-play Piedmon (cost 12); 12 − 12 = 0 ⇒ turn doesn't end
        g.next_iid = 50;
        g.players[0].hand = vec!["BT2-080".into()];
        // Trash positions: 0 = purple Lv.3 (On Play), 1 = purple Lv.5 (NOT a candidate),
        // 2 = purple Lv.4. Candidates (offered indices) = 0 and 2.
        g.players[0].trash = vec!["T-OP3".into(), "T-PL5".into(), "T-PL4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Mass pick: candidates are the two purple Lv≤4 (trash indices 0 and 2).
        match e.decision().map(|d| d.kind.selection_kind().clone()) {
            Some(DecisionKind::ChooseCards { options, .. }) => {
                assert_eq!(options, vec!["T-OP3".to_string(), "T-PL4".to_string()])
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        // The answer indexes into the MATCHING (offered) list — both candidates = indices 0,1;
        // the helper maps them back to trash positions 0 and 2 for the play ops.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-OP3".to_string()]),
            "Lv.3 played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-PL4".to_string()]),
            "Lv.4 played"
        );
        assert_eq!(c.memory, 0, "the +5 [On Play] of the Lv.3 was suppressed");
        // The Lv.5 (a non-candidate) is left in the trash.
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PL5"),
            "Lv.5 untouched"
        );
    }
}
