//! BT1-011 Agumon Expert（アグモン博士） — Red Lv.3 Digimon, DP 1000, play cost 3, Rookie, [Dinosaur], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Red.
//! Effect: [On Play] Return 1 Digimon card with [Agumon] in its name from your recycle bin to
//!         your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! [On Play] tutor-from-trash: a MANDATORY (not "you may") return of 1 Digimon card whose name
//! contains "Agumon" from the trash to the hand — `pick_zone_cards_prompt(Trash, …, 1, 1)`
//! (forced when exactly one matches; skipped entirely when none do). `Op::MoveToHand`.

use crate::card_query::catalog::bt1_011 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_011::RETURN_AGUMON;

fn return_agumon(ctx: &Ctx) -> RunResult {
    let filter = CardFilter::any()
        .card_type(CardType::Digimon)
        .matches_name(&query::NAME_CONTAINS_AGUMON);
    let picks = ctx.pick_zone_cards_prompt(
        ctx.controller,
        CardZone::Trash,
        filter,
        1,
        1,
        &RETURN_AGUMON,
    )?;
    let Some(&idx) = picks.first() else {
        return Ok(Outcome::Nothing); // none in trash → nothing to return
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: ctx.controller,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-011",
    name: "アグモン博士",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DINOSAUR],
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
            "[On Play] Return 1 Digimon card with [Agumon] in its name from your recycle bin to your hand.",
            "【登場時】自分のトラッシュから、名称に「アグモン」を含むデジモンカード1枚を手札に戻す。",
            "【登場時】從我方廢卡區中，將1張名稱包含「亞古獸」的數碼寶貝卡放回手牌。",
            "【登场时】从我方的废弃区中，将1张名称中包含“亚古兽”的数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| return_agumon(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Other",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn returns_an_agumon_from_trash() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT1-011".into()];
        g.players[0].trash = vec!["T-OTH".into(), "T-AGU".into()];
        let mut e = Engine::new(g, &reg);
        // The return pauses to pick which [Agumon] in trash (§: a forced single match is
        // still shown/confirmed). The pick indexes into the MATCHING list (the lone Agumon = 0).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-AGU")); // returned to hand
        assert!(c.players[0].trash.iter().all(|x| x != "T-AGU")); // removed from trash
    }

    #[test]
    fn no_op_when_no_agumon_in_trash() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT1-011".into()];
        g.players[0].trash = vec!["T-OTH".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].trash, vec!["T-OTH"]); // untouched
    }
}
