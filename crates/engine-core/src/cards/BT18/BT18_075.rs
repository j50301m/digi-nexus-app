//! BT18-075 Liollmon（レオルモン） — Digimon / Purple·Yellow / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine /
//!   [Holy Beast].
//! Digivolve: Purple·Yellow Lv.2: Cost 1.
//! Effect: [Your Turn] [Once Per Turn] When this Digimon or any of your Tamers would digivolve into
//!           multicolor purple or yellow Digimon cards, reduce the digivolution costs by 1.
//! Inherited: ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!           battled.)
//! Security: (none)
//! Q&A: Q3019 — this card's [Your Turn] effect does NOT trigger when it is in the BREEDING area and
//!   would digivolve into a multicolor purple/yellow Digimon (only its battle-area presence reduces).

use crate::cards::prelude::*;

/// "multicolor purple or yellow Digimon cards" — a Digimon with ≥2 printed colours, AT LEAST ONE of
/// which is purple or yellow (read on the in-hand target's printed [`CardDef`]).
fn into_multicolor_purple_or_yellow(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().len() >= 2
        && (d.printed_colors().contains(&Color::Purple)
            || d.printed_colors().contains(&Color::Yellow))
}

fn would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve {
        iid: source, into, ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing);
    };
    // "into multicolor purple or yellow Digimon cards" — the in-hand target's predicate.
    if !ctx
        .registry
        .get(into)
        .is_some_and(into_multicolor_purple_or_yellow)
    {
        return Ok(Outcome::Nothing);
    }
    // The digivolving SOURCE must be "this Digimon" OR "any of your Tamers". "This Digimon" is
    // INSTANCE identity, not the name [Liollmon]: a second Liollmon on the field is a pool-2
    // responder for this one's digivolve, and matching it by name would stack a second reduction.
    // A different Digimon source is NOT covered.
    let source_ok = ctx.self_iid.clone() == Some(source.clone())
        || top_card_def(ctx.game, ctx.registry, source.clone()).is_some_and(|d| d.is_tamer());
    if !source_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-075",
    name: "レオルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed Purple·Yellow Lv.2 cost-1 = TWO single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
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
            "[Your Turn] [Once Per Turn] When this Digimon or any of your Tamers would digivolve into multicolor purple or yellow Digimon cards, reduce the digivolution costs by 1.",
            "【自分のターン】[ターンに1回]このデジモンか自分のテイマーが紫/黄を含む多色のデジモンカードに進化するとき、支払う進化コスト-1。",
            "【我方回合】［每回合1次］此數碼寶貝或我方馴獸師進化為含有紫色/黃色的多色數碼寶貝卡時，耗費進化消耗值-1。",
            "【我方的回合】[每回合1次]当此数码宝贝或我方驯兽师将要进化成包含紫色/黄色的多色数码宝贝卡牌时，需支付的进化费用-1。",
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
    // inherited ＜Retaliation＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE2: CardDef = CardDef {
        number: "T-P2",
        name: "Purple2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A multicolor Lv.4 the Liollmon (Lv.3) can digivolve into (printed line accepts a
    // purple/yellow Lv.3 source, cost 3 → reduced to 2). PURPLE + GREEN, not purple + yellow:
    // a target carrying BOTH of the named colours cannot tell "purple OR yellow" apart from
    // "purple AND yellow". MC_YEL_LV4 below covers the other half of the disjunction.
    static MC_LV4: CardDef = CardDef {
        number: "T-MC4",
        name: "Multimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        // The only way a TAMER is a digivolve source (§8-1 spirit line) — exercises the
        // "any of your Tamers" half. Inert in the tests that field no Tamer.
        digivolve_onto_tamer: &[SpiritEvolution {
            method: TamerEvolutionMethod::Requirement {
                printed_cost_level: 3,
            },
            color: Some(Color::Purple),
            ..SpiritEvolution::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The YELLOW half of "multicolor purple or yellow": yellow + green, no purple.
    static MC_YEL_LV4: CardDef = CardDef {
        number: "T-MY4",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PURPLE_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Purpletamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A MONO-colour Lv.4 (NOT multicolor) → no reduction.
    static MONO_LV4: CardDef = CardDef {
        number: "T-M4",
        name: "Monomon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &MC_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-075", "T-MC4"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "carrier gains inherited ＜Retaliation＞"
        );
    }

    // [Your Turn]: THIS Liollmon digivolving into a multicolor purple/yellow Lv.4 → cost 3 reduced to 2.
    #[test]
    fn this_digimon_digivolve_into_multicolor_reduced() {
        let reg = Registry::new(vec![&CARD, &MC_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        // A Liollmon on the field (the digivolve source).
        g.players[0].battle.push(inst(1, &["BT18-075"]));
        g.players[0].hand = vec!["T-MC4".into()];
        g.players[0].deck = vec!["T-P2".into()]; // §8-1-3 draw
        let before = g.memory;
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
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-MC4"),
            "Liollmon digivolved into the multicolor Lv.4"
        );
        assert_eq!(c.memory, before - 2, "cost 3 reduced by 1 → 2 paid (8 → 6)");
    }

    // "this Digimon" is INSTANCE identity, not the name [Liollmon]: a SECOND Liollmon on the field
    // is a pool-2 responder for the first one's digivolve, and its own text does not cover a
    // different Digimon digivolving — so the discount stays 1, not 2.
    #[test]
    fn second_liollmon_does_not_stack_its_discount() {
        let reg = Registry::new(vec![&CARD, &MC_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-075"])); // the digivolve source (pool-1)
        g.players[0].battle.push(inst(2, &["BT18-075"])); // a bystander copy (pool-2)
        g.players[0].hand = vec!["T-MC4".into()];
        g.players[0].deck = vec!["T-P2".into()];
        let before = g.memory;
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
            c.memory,
            before - 2,
            "only the digivolving Liollmon's own effect reduces (cost 3 → 2; 8 → 6)"
        );
    }

    // The disjunction's other half: a multicolor target carrying YELLOW but no purple still reduces.
    #[test]
    fn yellow_half_of_the_disjunction_reduced() {
        let reg = Registry::new(vec![&CARD, &MC_YEL_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-075"]));
        g.players[0].hand = vec!["T-MY4".into()];
        g.players[0].deck = vec!["T-P2".into()]; // §8-1-3 draw
        let before = g.memory;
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
            before - 2,
            "yellow-without-purple is still 'multicolor purple or yellow' (cost 3 → 2; 8 → 6)"
        );
    }

    // The other half of the scope: a TAMER source still gets the −1 from a Liollmon standing by.
    #[test]
    fn tamer_source_still_reduced() {
        let reg = Registry::new(vec![&CARD, &MC_LV4, &PURPLE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-075"])); // the bystander granting the −1
        g.players[0].battle.push(inst(2, &["T-PT"])); // the digivolving Tamer
        g.players[0].hand = vec!["T-MC4".into()];
        g.players[0].deck = vec!["T-P2".into()]; // §8-1-3 draw
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-MC4"),
            "the Tamer digivolved into the multicolor Lv.4"
        );
        assert_eq!(
            c.memory,
            before - 2,
            "'any of your Tamers' still reduces (cost 3 → 2; 8 → 6)"
        );
    }

    // [Your Turn]: digivolving into a MONO-colour Lv.4 → NO reduction (full cost 3 paid).
    #[test]
    fn mono_colour_target_not_reduced() {
        let reg = Registry::new(vec![&CARD, &MONO_LV4, &PURPLE2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-075"]));
        g.players[0].hand = vec!["T-M4".into()];
        g.players[0].deck = vec!["T-P2".into()];
        let before = g.memory;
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
            c.memory,
            before - 3,
            "no reduction for a mono-colour target (full cost 3 paid; 8 → 5)"
        );
    }
}
