//! BT18-057 KoKabuterimon（コカブテリモン） — Digimon / Black·Yellow / Lv.3 / DP 1000 / play cost 3 / Rookie / Virus /
//!   [Insectoid].
//! Digivolve: Black·Yellow Lv.2: Cost 1.
//! [Effect] [Your Turn] [Once Per Turn] When this Digimon or any of your Tamers would digivolve into
//!   multicolor black or yellow Digimon cards, reduce the digivolution costs by 1.
//! [Inherited] ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)
//!
//! Q&A references: Q2989.

use crate::cards::prelude::*;

/// "a multicolor black or yellow Digimon card" — a multi-coloured Digimon whose colours include black
/// or yellow.
fn into_multicolor_black_or_yellow(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().len() >= 2
        && (d.printed_colors().contains(&Color::Black)
            || d.printed_colors().contains(&Color::Yellow))
}

/// `[Your Turn][OPT]` `When::WouldDigivolve`: reduce the cost by 1 when THIS Digimon or one of the
/// controller's Tamers would digivolve INTO a multicolor black/yellow card.
fn would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // The SOURCE must be THIS Digimon OR one of the controller's Tamers.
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
        .is_some_and(into_multicolor_black_or_yellow)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-057",
    name: "コカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed Black·Yellow Lv.2 cost-1 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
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
            "[Your Turn] [Once Per Turn] When this Digimon or any of your Tamers would digivolve into multicolor black or yellow Digimon cards, reduce the digivolution costs by 1.",
            "【自分のターン】[ターンに1回]このデジモンか自分のテイマーが黒/黄を含む多色のデジモンカードに進化するとき、支払う進化コスト-1。",
            "【我方回合】［每回合1次］此數碼寶貝或我方馴獸師進化為含有黑色/黃色的多色數碼寶貝卡時，耗費進化消耗值-1。",
            "【我方的回合】[每回合1次]当此数码宝贝或我方驯兽师将要进化成包含黑色/黄色的多色数码宝贝卡牌时，需支付的进化费用-1。",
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
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A multicolor black/yellow Lv.4 target, printed black Lv.3 line cost 4.
    static MULTI4: CardDef = CardDef {
        number: "T-M4",
        name: "Multi4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A MONO-colour black Lv.4 (not multicolor → no reduction).
    static MONO4: CardDef = CardDef {
        number: "T-MN4",
        name: "Mono4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: digivolving THIS Digimon into a multicolor black/yellow card costs 1 less (4 → 3).
    #[test]
    fn reduces_cost_into_multicolor() {
        let reg = Registry::new(vec![&CARD, &MULTI4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        // KoKabuterimon (Lv.3 black/yellow) as a battle Digimon — its black Lv.3 line accepts Multi4mon.
        g.players[0].battle.push(inst(1, &["BT18-057"]));
        g.players[0].hand = vec!["T-M4".into()];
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
        assert_eq!(e.committed().memory, 7, "cost 4 − 1 = 3 (10 → 7)");
    }

    // A MONO-colour target gets NO reduction (cost 4 → memory 6).
    #[test]
    fn no_reduction_into_monocolor() {
        let reg = Registry::new(vec![&CARD, &MONO4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-057"]));
        g.players[0].hand = vec!["T-MN4".into()];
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
            6,
            "mono-colour target → no reduction: cost 4 (10 → 6)"
        );
    }

    // Inherited ＜Blocker＞ is granted to a carrier above KoKabuterimon.
    #[test]
    fn inherited_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &MULTI4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-057", "T-M4"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "carrier gains inherited ＜Blocker＞"
        );
    }
}
