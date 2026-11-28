//! BT18-021 Penguinmon（ペンモン） — Digimon / Blue·Red / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine /
//!   [Avian].
//! Digivolve: Blue·Red Lv.2: Cost 1.
//! Effect: [Your Turn] [Once Per Turn] When this Digimon or any of your Tamers would digivolve into
//!         multicolor blue or red Digimon cards, reduce the digivolution costs by 1.
//! Inherited: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Security: (none)
//!
//! Q&A references: Q2932.

use crate::cards::prelude::*;

/// "into multicolor blue or red Digimon cards" — the target predicate: a Digimon with ≥2 printed
/// colours that include blue OR red.
fn into_multicolor_blue_or_red(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().len() >= 2
        && (d.printed_colors().contains(&Color::Blue) || d.printed_colors().contains(&Color::Red))
}

/// `[Your Turn][OPT]` `When::WouldDigivolve`: when this Digimon or one of your Tamers would digivolve
/// into a multicolour blue/red Digimon card, reduce the cost by 1.
fn would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // The SOURCE must be THIS Penguinmon OR one of the controller's Tamers.
    let source_ok = ctx.self_iid.clone() == Some(iid.clone()) || {
        ctx.game.battle(ctx.controller).any(|i| {
            i.iid() == *iid
                && top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
        })
    };
    if !source_ok {
        return Ok(Outcome::Nothing);
    }
    if !ctx
        .registry
        .get(into)
        .is_some_and(into_multicolor_blue_or_red)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-021",
    name: "ペンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed Blue·Red Lv.2 cost-1 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AVIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When this Digimon or any of your Tamers would digivolve into multicolor blue or red Digimon cards, reduce the digivolution costs by 1.",
            "【自分のターン】[ターンに1回]このデジモンか自分のテイマーが青/赤を含む多色のデジモンカードに進化するとき、支払う進化コスト-1。",
            "【我方回合】［每回合1次］此數碼寶貝或我方馴獸師進化為含有藍色/紅色的多色數碼寶貝卡時，耗費進化消耗值-1。",
            "【我方的回合】[每回合1次]当此数码宝贝或我方驯兽师将要进化成包含蓝色/红色的多色数码宝贝卡牌时，需支付的进化费用-1。",
        ),
    }],
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| would_digivolve_reduce(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A multicolour blue/red Lv.4 target (printed Blue·Red Lv.3 line cost 5).
    static BR4: CardDef = CardDef {
        number: "T-BR4",
        name: "BlueRed4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[
            DigivolveReq {
                colors: &[Color::Blue],
                level: Some(3),
                cost: 5,
                ..DigivolveReq::EMPTY
            },
            DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 5,
                ..DigivolveReq::EMPTY
            },
        ],
        ..CardDef::EMPTY
    };
    // A single-colour blue Lv.4 target (NOT multicolour → no reduction).
    static BLUE4: CardDef = CardDef {
        number: "T-BL4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.3 blue source carrying Penguinmon as the active top (so its [Your Turn] box is live).
    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: this Penguinmon (iid 1) digivolves into a multicolour blue/red card → cost 5 − 1 = 4.
    #[test]
    fn reduces_into_multicolor_blue_red() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BR4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        // Penguinmon ON TOP of a Lv.3 blue source (so the source digivolves into BR4, and Penguinmon's
        // own top box is live AND its iid is the digivolving source).
        g.players[0].battle.push(inst(1, &["T-B3", "BT18-021"]));
        g.players[0].hand = vec!["T-BR4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 6, "BR4 line cost 5 − 1 = 4 (10 → 6)");
    }

    // Into a SINGLE-colour blue card → not multicolour → no reduction (cost 5, 10 → 5).
    #[test]
    fn no_reduce_into_single_color() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3", "BT18-021"]));
        g.players[0].hand = vec!["T-BL4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(
            e.committed().memory,
            5,
            "single-colour target → full cost 5 (10 → 5)"
        );
    }

    // Inherited ＜Jamming＞ surfaces while Penguinmon is a digivolution card under a carrier.
    #[test]
    fn inherited_grants_jamming() {
        let reg = Registry::new(vec![&CARD, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-021", "T-BL4"]));
        let e = Engine::new(g, &reg);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Jamming),
            "inherited ＜Jamming＞"
        );
    }
}
