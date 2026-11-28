//! BT25-004 Tapmon（タップモン） — Digi-Egg / Green / Lv.2 / Appmon form / Tool attribute / [Tap].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When a [Social], [Tool] or [Game] trait card would link
//!            to this Digimon, you may reduce the cost by 1.
//! Security: (none)
//! JA: 【自分のターン】[ターン1回]このデジモンに特徴「ソーシャル」/「ツール」/「ゲーム」を持つカードが
//!     リンクするとき、支払うコスト-1できる。
//! Q&A: none available (official Q&A site down at authoring time).
//!
//! References: §1-3-9, §10-1-2-3, §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_004::REDUCE_GATE;

/// Inherited `[Your Turn][OPT]` would-link window: a [Social]/[Tool]/[Game] trait card is about
/// to link to the carrier — you may reduce the link cost by 1.
fn inherited_would_link_reduce(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldLink { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| {
        Some(member.host.clone()) == ctx.self_iid.clone()
            && ctx.registry.get(&member.card).is_some_and(|d| {
                crate::card_query::catalog::bt25_004::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::bt25_004::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::bt25_004::TRAIT_EXACT_3.matches(&d)
            })
    }) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&REDUCE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceLinkCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-004",
    name: "タップモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::TAP],
    attribute: Attribute::Tool,
    form: Form::Appmon,
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-registration-0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターン1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When a [Social], [Tool] or [Game] trait card would link to this Digimon, you may reduce the cost by 1.",
            "【自分のターン】[ターン1回]このデジモンに特徴「ソーシャル」/「ツール」/「ゲーム」を持つカードがリンクするとき、支払うコスト-1できる。",
            "【我方回合】［每回合1次］擁有「社交」/「工具」/「遊戲」特徵的卡片與此數碼寶貝連線時，可以耗費消耗值-1。",
            "【我方的回合】[每回合1次]当此数码宝贝将要与拥有“社交”/“工具”/“游戏”特征的卡牌进行链接时，需支付的费用可以-1。",
        ),
    }],
    effects: &[Effect::new(
        When::WouldLink,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_would_link_reduce(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier top: ＜Link +1＞ headroom so two attached links never trip the §17 trim in
    // the OPT test.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        properties: &[Property::LinkPlus(1)],
        ..CardDef::EMPTY
    };
    // A [Social]-trait linkable card, link cost 2.
    static SOC: CardDef = CardDef {
        number: "T-SOC",
        name: "Socmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        attribute: Attribute::Social,
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    // A linkable card WITHOUT any of the three traits → the window never opens.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base(hand: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-004", "T-HOST"])); // carrier, Tapmon buried
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g
    }

    // Accepting reduces the link cost 2 → 1; the OPT holds — a second matching link the same
    // turn never re-opens the window (pays the full 2 with no pause).
    #[test]
    fn accepted_reduction_with_opt() {
        let reg = Registry::new(vec![&CARD, &HOST, &SOC, &PLAIN]);
        let mut e = Engine::new(base(&["T-SOC", "T-SOC"]), &reg);
        let link = Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        };
        act_scripted(&mut e, link.clone(), &[Answer::Bool(true)]);
        assert_eq!(e.committed().memory, 9, "paid 2 − 1 = 1");
        // OPT spent — the second link opens no window (an empty script would fail on a pause).
        act_scripted(&mut e, link, &[]);
        assert_eq!(e.committed().memory, 7, "the 2nd link pays the full 2");
    }

    // Declining: the full cost is paid, and the OPT key is NOT burned (a later matching link
    // the same turn is offered again).
    #[test]
    fn declining_pays_full_and_keeps_opt() {
        let reg = Registry::new(vec![&CARD, &HOST, &SOC, &PLAIN]);
        let mut e = Engine::new(base(&["T-SOC", "T-SOC"]), &reg);
        let link = Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        };
        act_scripted(&mut e, link.clone(), &[Answer::Bool(false)]);
        assert_eq!(e.committed().memory, 8, "declined — full cost 2 paid");
        // The decline did not burn the OPT: the window opens again for the second link.
        act_scripted(&mut e, link, &[Answer::Bool(true)]);
        assert_eq!(e.committed().memory, 7, "the 2nd link paid 2 − 1 = 1");
    }

    // A linking card WITHOUT [Social]/[Tool]/[Game]: no window, full cost, no pause.
    #[test]
    fn non_matching_trait_never_opens_the_window() {
        let reg = Registry::new(vec![&CARD, &HOST, &SOC, &PLAIN]);
        let mut e = Engine::new(base(&["T-PLAIN"]), &reg);
        // An empty script fails on any pause — that IS the "no window opened" assertion.
        act_scripted(
            &mut e,
            Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 1,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 8, "full cost 2 paid");
    }
}
