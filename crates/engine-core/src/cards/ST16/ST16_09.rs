//! ST16-09 Pumpkinmon（パンプモン） — Purple Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Puppet], Data.
//! Digivolve: cost 3 from a Lv.4 Purple.
//! Effect: [On Play] You may play 1 purple level 3 Digimon card from your trash without paying the
//!         cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - [On Play] (§7-1): A0c — the optional ("you may") free play of 1 purple Lv.3 Digimon card from
//!   the trash. Delegated to the shared `play_one_card_from_zones` helper (which owns the optional
//!   pick and the `Op::PlayCardFromZone { free: true }` emission); the `purple_lv3_digimon`
//!   predicate restricts the candidates.

use crate::cards::prelude::*;

fn purple_lv3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Purple)
        && d.printed_level().equal_to(3)
}

use crate::decision::prompt::catalog::st16_09::PLAY_GATE;

fn on_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_lv3_digimon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "ST16-09",
    name: "パンプモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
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
    traits: &[crate::TypeTrait::PUPPET],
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
            "[On Play] You may play 1 purple level 3 Digimon card from your trash without paying the cost.",
            "【登場時】自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
            "【登場時】從我方廢卡區中，1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
            "【登场时】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。",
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

    // A purple Lv.3 Digimon in the trash — a valid free-play target.
    static PLV3: CardDef = CardDef {
        number: "T-PLV3",
        name: "PurpleLv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A non-matching trash card (wrong colour) — never offered.
    static BLUE3: CardDef = CardDef {
        number: "T-BLU3",
        name: "BlueLv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn on_play_plays_a_purple_lv3_from_trash_for_free() {
        let reg = Registry::new(vec![&CARD, &PLV3, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6; // enough to hard-play Pumpkinmon (cost 6)
        g.next_iid = 100; // the played Lv.3 gets a fresh iid (≠ Pumpkinmon's)
        g.players[0].hand = vec!["ST16-09".into()];
        // Trash holds a matching purple Lv.3 (offered) and a blue Lv.3 (never offered).
        g.players[0].trash = vec!["T-BLU3".into(), "T-PLV3".into()];
        let mut e = Engine::new(g, &reg);
        // Play Pumpkinmon → [On Play] offers the optional free play (one match ⇒ a 0-or-1 pick).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Gate: "play 1 purple Lv.3 from trash for free?" → yes.

        // Take the offered purple Lv.3 (candidate index 0 of the match list).
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        // The purple Lv.3 is now on the field; the blue Lv.3 stayed in the trash.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PLV3"))
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-BLU3"));
        assert!(!c.players[0].trash.iter().any(|x| x == "T-PLV3"));
    }

    #[test]
    fn on_play_may_decline_the_free_play() {
        let reg = Registry::new(vec![&CARD, &PLV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].hand = vec!["ST16-09".into()];
        g.players[0].trash = vec!["T-PLV3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Gate: "play 1 purple Lv.3 from trash for free?" → decline.
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLV3"),
            "declined ⇒ stays in trash"
        );
    }

    #[test]
    fn on_play_with_no_purple_lv3_in_trash_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].hand = vec!["ST16-09".into()];
        g.players[0].trash = vec!["T-BLU3".into()]; // no purple Lv.3 → no candidate
        let mut e = Engine::new(g, &reg);
        // No match ⇒ the [On Play] auto-resolves with no decision.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(e.committed().players[0].trash.iter().any(|x| x == "T-BLU3"));
    }
}
