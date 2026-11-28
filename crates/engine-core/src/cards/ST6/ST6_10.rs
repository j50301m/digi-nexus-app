//! ST6-10 SkullSatamon（スカルサタモン） — Purple Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Undead], Virus.
//! Digivolve: cost 3 from a Lv.4 Purple.
//! Effect: [When Digivolving] You may return 1 purple Digimon card from your trash to your hand.
//! Inherited: (none)  /  Security: (none)
//!
//! `[When Digivolving]` tutors the trash for a purple Digimon (optional 0-or-1) via
//! `Ctx::pick_zone_cards` + `Op::MoveToHand` (Trash → hand, no shuffle).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st6_10::RETURN_GATE;
use crate::decision::prompt::catalog::st6_10::RETURN_PICK;

pub static CARD: CardDef = CardDef {
    number: "ST6-10",
    name: "スカルサタモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::UNDEAD],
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
            "[When Digivolving] You may return 1 purple Digimon card from your trash to your hand.",
            "【進化時】自分のトラッシュから、紫のデジモンカード1枚を手札に戻せる。",
            "【進化時】從我方廢卡區中，將1張紫色的數碼寶貝卡放回手牌。",
            "【进化时】可以从我方的废弃区中，将1张紫色数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let filter = CardFilter::any()
                    .card_type(CardType::Digimon)
                    .color(Color::Purple);
                // Check if there are any candidates before asking the "you may" gate.
                let has_candidates = ctx.game.trash(ctx.controller).iter().any(|c| {
                    ctx.registry.get(c).is_some_and(|d| {
                        d.printed_card_type() == CardType::Digimon
                            && d.printed_colors().contains(&Color::Purple)
                    })
                });
                if !has_candidates {
                    return Ok(Outcome::Nothing);
                }
                let Some(indices) = ctx.activate_selection(&RETURN_GATE, |ctx| {
                    ctx.pick_zone_cards_prompt(
                        ctx.controller,
                        CardZone::Trash,
                        filter,
                        1,
                        1,
                        &RETURN_PICK,
                    )
                })?
                else {
                    return Ok(Outcome::Nothing);
                };
                if indices.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::MoveToHand {
                    player: ctx.controller,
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

    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PURPLE_DIGI: CardDef = CardDef {
        number: "T-PUR",
        name: "Purmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_DIGI: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn when_digivolving_returns_a_purple_digimon_from_trash() {
        let reg = Registry::new(vec![&CARD, &LV4, &PURPLE_DIGI, &RED_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(on_field(1, "T-LV4"));
        g.players[0].hand.push("ST6-10".into());
        // trash has a purple Digimon (eligible) and a red one (not).
        g.players[0].trash = vec!["T-RED".into(), "T-PUR".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // "you may" gate: confirm intent.

        // Only T-PUR matches ⇒ candidate list = [T-PUR]; choose it (index 0).
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-PUR")); // returned
        assert!(!c.players[0].trash.iter().any(|x| x == "T-PUR"));
        assert!(c.players[0].trash.iter().any(|x| x == "T-RED")); // red stays
    }
}
