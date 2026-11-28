//! BT18-043 Tinkermon（ティンカーモン） — Digimon / Green·Red / Lv.3 / DP 1000 / play cost 3 / Rookie / Virus /
//!   [Fairy].
//! Digivolve: Green·Red Lv.2: Cost 1.
//! Effect: [Your Turn] [Once Per Turn] When this Digimon or any of your Tamers would digivolve into
//!         multicolor green or red Digimon cards, reduce the digivolution costs by 1.
//! Inherited: ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in battle, it
//!            checks security before the attack ends.)
//! Security: (none)
//!
//! Q&A references: Q2968.

use crate::cards::prelude::*;

/// "into multicolor green or red Digimon cards" — the target predicate: a Digimon with ≥2 printed
/// colours that include green OR red.
fn into_multicolor_green_or_red(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().len() >= 2
        && (d.printed_colors().contains(&Color::Green) || d.printed_colors().contains(&Color::Red))
}

/// `[Your Turn][OPT]` `When::WouldDigivolve`: when this Digimon or one of your Tamers would digivolve
/// into a multicolour green/red Digimon card, reduce the cost by 1.
fn would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // The SOURCE must be THIS Tinkermon OR one of the controller's Tamers.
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
        .is_some_and(into_multicolor_green_or_red)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-043",
    name: "ティンカーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed Green·Red Lv.2 cost-1 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::FAIRY],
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
            "[Your Turn] [Once Per Turn] When this Digimon or any of your Tamers would digivolve into multicolor green or red Digimon cards, reduce the digivolution costs by 1.",
            "【自分のターン】[ターンに1回]このデジモンか自分のテイマーが緑/赤を含む多色のデジモンカードに進化するとき、支払う進化コスト-1。",
            "【我方回合】［每回合1次］此數碼寶貝或我方馴獸師進化為含有綠色/紅色的多色數碼寶貝卡時，耗費進化消耗值-1。",
            "【我方的回合】[每回合1次]当此数码宝贝或我方驯兽师将要进化成包含绿色/红色的多色数码宝贝卡牌时，需支付的进化费用-1。",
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
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A multicolour green/red Lv.4 target (printed Green·Red Lv.3 line cost 5).
    static GR4: CardDef = CardDef {
        number: "T-GR4",
        name: "GreenRed4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[
            DigivolveReq {
                colors: &[Color::Green],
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
    // A single-colour green Lv.4 target (NOT multicolour → no reduction).
    static GREEN4: CardDef = CardDef {
        number: "T-GN4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.3 green source carrying Tinkermon as the active top (so its [Your Turn] box is live).
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: this Tinkermon (iid 1) digivolves into a multicolour green/red card → cost 5 − 1 = 4.
    #[test]
    fn reduces_into_multicolor_green_red() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &GR4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G3", "BT18-043"]));
        g.players[0].hand = vec!["T-GR4".into()];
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
        assert_eq!(e.committed().memory, 6, "GR4 line cost 5 − 1 = 4 (10 → 6)");
    }

    // Into a SINGLE-colour green card → not multicolour → no reduction (cost 5, 10 → 5).
    #[test]
    fn no_reduce_into_single_color() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &GREEN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G3", "BT18-043"]));
        g.players[0].hand = vec!["T-GN4".into()];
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

    // Inherited ＜Piercing＞ surfaces while Tinkermon is a digivolution card under a carrier.
    #[test]
    fn inherited_grants_piercing() {
        let reg = Registry::new(vec![&CARD, &GREEN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-043", "T-GN4"]));
        let e = Engine::new(g, &reg);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Piercing),
            "inherited ＜Piercing＞"
        );
    }
}
