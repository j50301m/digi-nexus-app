//! BT18-051 Entmon（エントモン） — Digimon / Green / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus / [Vegetation].
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: [Your Turn] When this suspended Digimon would digivolve into a level 6 Digimon card with
//!         [Plant] or [Vegetation] in any of its traits, reduce the digivolution cost by 2.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// 「特徴に「植物型」を含むLv.6のデジモンカード」
fn lv6_plant_or_vegetation(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(6)
        && crate::card_query::catalog::bt18_051::TRAIT_CONTAINS_1.matches(&d)
}

/// `[Your Turn]` `When::WouldDigivolve`: when THIS suspended Entmon would digivolve into a Lv.6
/// [Plant]/[Vegetation] Digimon card, reduce the cost by 2.
fn would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // The SOURCE must be THIS Entmon.
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    // "this suspended Digimon" — the source must currently be suspended (static instance read).
    let suspended = crate::find_instance(ctx.game, iid.clone())
        .and_then(|(p, ix)| ctx.game.battle(p).nth(ix))
        .is_some_and(|inst| inst.suspended());
    if !suspended {
        return Ok(Outcome::Nothing);
    }
    if !ctx.registry.get(into).is_some_and(lv6_plant_or_vegetation) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(2)))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-051",
    name: "エントモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this suspended Digimon would digivolve into a level 6 Digimon card with [Plant] or [Vegetation] in any of its traits, reduce the digivolution cost by 2.",
            "【自分のターン】レスト状態のこのデジモンが特徴に「植物型」を含むLv.6のデジモンカードに進化するとき、支払う進化コスト-2。",
            "【我方回合】休息狀態的此數碼寶貝進化為含有「植物型」特徵Lv.6的數碼寶貝卡時，耗費進化消耗值-2。",
            "【我方的回合】当休息状态的此数码宝贝将要进化成特征中包含“植物型”的Lv.6数码宝贝卡牌时，需支付的进化费用-2。",
        ),
    }],
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_digivolve_reduce(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 [Vegetation] target (printed Green Lv.5 line cost 5 → −2 = 3).
    static LV6_VEG: CardDef = CardDef {
        number: "T-V6",
        name: "Veg6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::VEGETATION],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.6 NON-plant target (no reduction).
    static LV6_PLAIN: CardDef = CardDef {
        number: "T-P6",
        name: "Plain6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Your Turn]: a SUSPENDED Entmon digivolves into a Lv.6 [Vegetation] card → cost 5 − 2 = 3.
    #[test]
    fn suspended_reduces_into_lv6_vegetation() {
        let reg = Registry::new(vec![&CARD, &LV6_VEG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-051"], true)); // Entmon SUSPENDED
        g.players[0].hand = vec!["T-V6".into()];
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
            7,
            "Lv.6 [Vegetation] cost 5 − 2 = 3 paid (10 → 7)"
        );
    }

    // An UNSUSPENDED Entmon → no reduction (cost 5, 10 → 5).
    #[test]
    fn no_reduce_when_unsuspended() {
        let reg = Registry::new(vec![&CARD, &LV6_VEG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-051"], false)); // NOT suspended
        g.players[0].hand = vec!["T-V6".into()];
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
            "unsuspended → full cost 5 (10 → 5)"
        );
    }

    // A suspended Entmon into a non-[Plant]/[Vegetation] Lv.6 → no reduction (cost 5, 10 → 5).
    #[test]
    fn no_reduce_into_non_plant_target() {
        let reg = Registry::new(vec![&CARD, &LV6_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-051"], true));
        g.players[0].hand = vec!["T-P6".into()];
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
            "non-plant target → full cost 5 (10 → 5)"
        );
    }
}
