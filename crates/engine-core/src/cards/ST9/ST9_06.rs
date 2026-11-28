//! ST9-06 Imperialdramon Dragon Mode（インペリアルドラモン：ドラゴンモード） — Blue/Green Digimon, Lv.6, DP 12000, play cost 13, Mega,
//! [Ancient Dragon], Free.
//! Digivolve: cost 4 from a Lv.5 Blue or Green.
//! Effect: [When Digivolving] You may play 1 level 4 or lower blue Digimon card and/or 1 level 4
//!         or lower green Digimon card from this Digimon's digivolution cards without paying
//!         their memory costs.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st9_06::PLAY_BLUE;
use crate::decision::prompt::catalog::st9_06::PLAY_GREEN;

fn under_qualifies(d: LiveCard<'_>, color: Color) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&color)
        && d.printed_level().matches(|l| l <= 4)
}

fn pick_one_optional(
    ctx: &Ctx,
    host: Iid,
    cands: &[(usize, CardId)],
    prompt: &PromptRef,
) -> Result<Option<SelectedUnderCard>, NeedDecision> {
    let locations: Vec<_> = cands
        .iter()
        .map(|&(position, _)| (host.clone(), position))
        .collect();
    Ok(ctx
        .for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_locations_prompt(&locations, (0, 1), prompt),
        )?
        .first()
        .cloned())
}

fn when_digivolving_play_from_under(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&host) else {
        return Ok(Outcome::Nothing);
    };
    // The digivolution cards with their stack index — the top is not in this index domain.
    let unders: Vec<_> = inst.under_cards_with_ids(ctx.registry).collect();
    let of_color = |color: Color, skip: Option<usize>| -> Vec<(usize, CardId)> {
        unders
            .iter()
            .filter(|(si, _, d)| Some(*si) != skip && under_qualifies(*d, color))
            .map(|(si, id, _)| (*si, id.to_string()))
            .collect()
    };
    let blue_pick = pick_one_optional(ctx, host.clone(), &of_color(Color::Blue, None), &PLAY_BLUE)?;
    let green_pick = pick_one_optional(
        ctx,
        host,
        &of_color(Color::Green, blue_pick.clone().map(|card| card.position())),
        &PLAY_GREEN,
    )?;
    // Emit the higher stack index first: removing a higher position doesn't shift a lower one.
    let mut picks: Vec<SelectedUnderCard> = [blue_pick, green_pick].into_iter().flatten().collect();
    picks.sort_unstable_by_key(|card| std::cmp::Reverse(card.position()));
    Ok(Outcome::Sequence(
        Simultaneous::PlayWithoutPaying {
            sources: picks
                .into_iter()
                .map(|card| PlaySource::Under { card })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST9-06",
    name: "インペリアルドラモン：ドラゴンモード",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_DRAGON],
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
            "[When Digivolving] You may play 1 level 4 or lower blue Digimon card and/or 1 level 4 or lower green Digimon card from this Digimon's digivolution cards without paying their memory costs.",
            "【進化時】このデジモンの進化元から、Lv.4以下の青と緑のデジモンカード1枚ずつをコストを支払わずに登場できる。",
            "【進化時】從此數碼寶貝的進化元中，Lv.4以下的藍色和綠色數碼寶貝卡各1張不需耗費消耗值即可登場。",
            "【进化时】可以从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4的蓝色数码宝贝卡牌和1张等级不高于Lv.4的绿色数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_play_from_under(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green-only Lv.5 base so Imperialdramon's digivolve matches exactly ONE line (no cost
    // line choice) — the under-cards drive the [When Digivolving] plays, not the base's colour.
    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plays_a_blue_and_a_green_under_card_for_free() {
        let reg = Registry::new(vec![&CARD, &BASE5, &BLUE4, &GREEN4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for the cost-4 digivolve (the under-plays are free)
        g.next_iid = 100; // avoid reusing the manual iids for engine-created instances
        // Base (Lv.5) with a blue Lv.4 and green Lv.4 already among its digivolution cards.
        g.players[0]
            .battle
            .push(stack_of(1, &["T-B4", "T-G4", "T-BASE5"]));
        g.players[0].hand = vec!["ST9-06".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        // Digivolve Imperialdramon on; [When Digivolving]: one blue + one green under-card are
        // each the sole candidate ⇒ pick_from_cards(0,1) over a single option pauses.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        ); // play the blue
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // play the green
        let c = e.committed();
        // Imperialdramon stack lost its two played under-cards (T-B4, T-G4 gone from under).
        let imp = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("imperialdramon");
        assert_eq!(imp.stack(), vec!["T-BASE5", "ST9-06"]); // only base5 remains under the top
        // Two new Digimon were played to the field.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-B4".to_string()])
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-G4".to_string()])
        );
    }

    #[test]
    fn declining_both_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE5, &BLUE4, &GREEN4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-B4", "T-G4", "T-BASE5"]));
        g.players[0].hand = vec!["ST9-06".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![])),
            StepResult::AwaitDecision
        ); // decline blue
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle); // decline green
        let c = e.committed();
        let imp = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("imperialdramon");
        assert_eq!(imp.stack(), vec!["T-B4", "T-G4", "T-BASE5", "ST9-06"]); // nothing removed
        assert_eq!(c.players[0].battle.len(), 1); // no new Digimon
    }
}
