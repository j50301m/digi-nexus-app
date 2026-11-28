//! EX9-003 Tokomon（トコモン） — Yellow Digi-Egg, In-Training, Lesser/DM/Ver.3.
//! Effect: (none printed)
//! Inherited: [Your Turn] [Once Per Turn] When this Digimon with face-down digivolution cards would
//!            digivolve into a [Ver.3] trait Digimon card, reduce the digivolution cost by 1.
//! Security: (none)
//!
//! References: Q4743.

use crate::cards::prelude::*;

fn would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // The reducer fires for the instance Tokomon sits on top of — SELF (the host) must be digivolving.
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    // "This Digimon WITH FACE-DOWN digivolution cards" — the host must carry ≥1 face-down dv card.
    if facedown_digivolution_count(ctx.game, iid.clone()) == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(into_def) = ctx.registry.get(into) else {
        return Ok(Outcome::Nothing);
    };
    if !crate::card_query::catalog::ex9_003::TRAIT_EXACT_1.matches(&into_def) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-003",
    name: "トコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_3,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When this Digimon with face-down digivolution cards would digivolve into a [Ver.3] trait Digimon card, reduce the digivolution cost by 1.",
            "【自分のターン】[ターンに1回]裏向きの進化元を持つこのデジモンが特徴に「Ver.3」を持つデジモンカードに進化するとき、支払う進化コスト-1。",
            "【我方回合】［每回合1次］持有背面朝上進化元的此數碼寶貝進化成擁有「Ver.3」特徵的數碼寶貝卡時，耗費進化消耗值-1。",
            "【我方的回合】[每回合1次]当持有正面朝下的进化源的此数码宝贝将要进化成拥有“Ver.3”特征的数码宝贝卡牌时，需支付的进化费用-1。",
        ),
    }],
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| would_digivolve_reduce(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    /// The [Ver.3] digivolve target — cost 3 off a yellow Lv.3.
    static VER3_TARGET: CardDef = CardDef {
        number: "T-VER3",
        name: "Ver3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DM, crate::TypeTrait::VER_3],
        ..CardDef::EMPTY
    };
    /// Same card without the [Ver.3] trait — outside the clause.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], facedown: usize) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_facedown_digivolution((0..facedown).map(|_| "T-HOST".to_string()).collect())
    }

    /// Digivolve the Tokomon-carrying host (iid 1) into `target` and report the memory actually
    /// paid. The reduction is a `When::WouldDigivolve` replacement — no player decision.
    fn memory_paid(target: &str, facedown: usize) -> i32 {
        let reg = Registry::new(vec![&CARD, &HOST, &VER3_TARGET, &PLAIN, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-003", "T-HOST"], facedown));
        g.players[0].hand = vec![target.into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 digivolve draw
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
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some(target),
            "the digivolution actually happened"
        );
        10 - c.memory
    }

    // The inherited reducer: a face-down digivolution card + a [Ver.3] target ⇒ cost 3 − 1.
    #[test]
    fn reduces_ver3_digivolve_with_facedown() {
        assert_eq!(memory_paid("T-VER3", 1), 2);
    }

    // "This Digimon WITH FACE-DOWN digivolution cards" — none, so the full cost is paid.
    #[test]
    fn no_reduce_without_facedown() {
        assert_eq!(memory_paid("T-VER3", 0), 3);
    }

    // A target without the [Ver.3] trait is outside the clause.
    #[test]
    fn no_reduce_into_non_ver3() {
        assert_eq!(memory_paid("T-PLAIN", 1), 3);
    }
}
