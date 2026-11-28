//! ST10-09 Witchmon（ウィッチモン） — Purple Digimon, Lv.4, DP 4000, play cost 6, Champion, [Wizard], Data.
//! Digivolve: 2 from a Lv.3 Purple.
//! Effect: [Security] At the end of the battle, play this card without paying its memory cost.
//!         [On Play] Return 1 purple level 5 or lower Digimon card from your trash to your hand.
//! Inherited: (none)
//!
//! - `[Security]` is the O3 mechanism (`Op::PlayThisSecurityCardEndOfBattle`): the revealed
//!   Witchmon fights its §13-1-8-3 Security-Digimon battle, then is played for free, firing its
//!   `[On Play]` (distinct from `Op::PlayThisSecurityCard`, which plays immediately).
//! - `[On Play]` returns a purple Lv.5-or-lower Digimon from the trash to hand — a `CardFilter`
//!   tutor via `pick_zone_cards` + `Op::MoveToHand{Trash}` (mandatory if one exists).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st10_09::RETURN_PURPLE_LE5;

fn play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

fn on_play_return_from_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let picks = ctx.pick_zone_cards_prompt(
        p,
        CardZone::Trash,
        CardFilter::any()
            .card_type(CardType::Digimon)
            .color(Color::Purple)
            .max_level(5),
        1,
        1,
        &RETURN_PURPLE_LE5,
    )?;
    if picks.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: picks,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST10-09",
    name: "ウィッチモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying its memory cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Return 1 purple level 5 or lower Digimon card from your trash to your hand.",
                "【登場時】自分のトラッシュから、紫のLv.5以下のデジモンカード1枚を手札に戻す。",
                "【登場時】從我方廢卡區，將1張紫色Lv.5以下的數碼寶貝卡放回手牌。",
                "【登场时】从我方的废弃区中，将1张等级不高于Lv.5的紫色数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_at_end_of_battle(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_return_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.5 Digimon in the trash (the return target).
    static P5: CardDef = CardDef {
        number: "T-P5",
        name: "Purple5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // Non-matches in the trash: a purple Lv.6 (too high) and a yellow Lv.4 (wrong color).
    static P6: CardDef = CardDef {
        number: "T-P6",
        name: "Purple6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &P5, &P6, &Y4])
    }

    #[test]
    fn on_play_returns_a_purple_le5_digimon_from_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].hand = vec!["ST10-09".into()];
        // Trash: one matching (purple Lv.5) + two non-matches ⇒ the match is forced.
        g.players[0].trash = vec!["T-P6".into(), "T-Y4".into(), "T-P5".into()];
        let mut e = Engine::new(g, &reg);
        // The sole matching trash card (T-P5) is confirmed via a forced single-option prompt
        // The answer indexes into the MATCHING list (only T-P5 ⇒ index 0).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-P5")); // returned to hand
        assert!(!c.players[0].trash.iter().any(|x| x == "T-P5"));
        // The non-matches stay in the trash.
        assert!(c.players[0].trash.iter().any(|x| x == "T-P6"));
        assert!(c.players[0].trash.iter().any(|x| x == "T-Y4"));
    }

    #[test]
    fn security_plays_witchmon_after_the_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 attacks the player; p1's revealed Witchmon ([Security]) fights then enters for free.
        g.players[0].battle.push(stack_of(1, &["T-Y4"])); // attacker (4000 DP); ties Witchmon
        g.players[1].security = vec!["ST10-09".into()];
        g.players[1].trash = vec!["T-P5".into()]; // for Witchmon's [On Play] after it enters
        let mut e = Engine::new(g, &reg);
        // Attacker (4000) vs Witchmon (4000) ⇒ tie ⇒ the checker (attacker) is deleted; Witchmon
        // is never deleted in a security battle (§14-2-3) and is then played for free.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision // Witchmon's [On Play] confirms the sole T-P5
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // attacker died in the tie
        // Witchmon entered p1's battle area and its [On Play] returned T-P5 to p1's hand.
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST10-09"))
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-P5"));
    }
}
