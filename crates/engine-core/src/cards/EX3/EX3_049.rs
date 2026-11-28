//! EX3-049 Sealsdramon（シールズドラモン） — Digimon / Black / Lv.4 / DP 4000 / play 5 / Champion / Virus /
//!   [Cyborg]/[D-Brigade].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Inherited]
//!   [Your Turn][Once Per Turn] When you play another Digimon with [D-Brigade] in its traits, it
//!     gains ＜Rush＞ for the turn.
//! [Security] (none)
//!
//! References: §16-9.

use crate::card_query::catalog::ex3_049 as query;
use crate::cards::prelude::*;

/// `[D-Brigade]` in the (effective) traits.
/// Inherited `[Your Turn][OPT]`: when you play another [D-Brigade] Digimon, it gains ＜Rush＞ for the turn.
fn when_other_brigade_played_trigger(ctx: &Ctx) -> bool {
    ctx.game.turn() == ctx.controller
        && ctx.event.digimon_plays().any(|play| {
            play.player == ctx.controller
                && Some(play.iid.clone()) != ctx.self_iid.clone()
                && play
                    .facts
                    .as_ref()
                    .is_some_and(|facts| facts.matches_trait(&query::TRAIT_EXACT_D_BRIGADE))
        })
}

fn when_other_brigade_played(ctx: &Ctx) -> RunResult {
    let targets = ctx
        .event
        .digimon_plays()
        .filter(|play| {
            play.player == ctx.controller
                && Some(play.iid.clone()) != ctx.self_iid.clone()
                && play
                    .facts
                    .as_ref()
                    .is_some_and(|facts| facts.matches_trait(&query::TRAIT_EXACT_D_BRIGADE))
        })
        .map(|play| play.iid.clone())
        .collect();
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets,
        keyword: Kw::Rush,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-049",
    name: "シールズドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
    properties: &[Property::Jamming],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you play another Digimon with [D-Brigade] in its traits, it gains ＜Rush＞ for the turn. (This Digimon may attack the turn it was played.)",
            "【自分のターン】［ターンに1回］特徴に「D-ブリガード」を持つ他の自分のデジモンが登場したとき、このターンの間、そのデジモンは≪速攻≫（このデジモンは登場したターンでもアタックできる）を得る。",
            "【我方回合】［每回合1次］我方其他擁有「D-旅團」特徵的數碼寶貝登場時，在這個回合，該數碼寶貝獲得《速攻》（此數碼寶貝在登場回合即可攻擊）。",
            "【我方的回合】[每回合1次]当我方拥有“D-旅团”特征的其它数码宝贝登场时，本回合中，该数码宝贝获得《速攻》（此数码宝贝在登场的回合中也能进行攻击）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                when_other_brigade_played_trigger,
            )),
            run: |ctx| when_other_brigade_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BRIG: CardDef = CardDef {
        number: "T-BRIG",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A carrier (top) over the Sealsdramon inherited box.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_jamming() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX3-049"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }

    // Inherited: playing another [D-Brigade] Digimon grants IT ＜Rush＞ for the turn.
    #[test]
    fn inherited_grants_rush_to_played_brigade() {
        let reg = Registry::new(vec![&CARD, &HOST, &BRIG, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        // Sealsdramon carries the inherited box under HOST.
        g.players[0].battle.push(inst(1, &["EX3-049", "T-HOST"]));
        g.players[0].hand = vec!["T-BRIG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let brig = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-BRIG"))
            .expect("the played [D-Brigade] Digimon");
        assert!(
            crate::has_keyword(c, &reg, brig.iid, Property::Rush),
            "the newly-played [D-Brigade] Digimon gained ＜Rush＞"
        );
    }

    // A non-[D-Brigade] play grants nothing.
    #[test]
    fn inherited_no_rush_for_non_brigade() {
        let reg = Registry::new(vec![&CARD, &HOST, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX3-049", "T-HOST"]));
        g.players[0].hand = vec!["T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let plain = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-PLN"))
            .expect("the played Digimon");
        assert!(
            !crate::has_keyword(c, &reg, plain.iid, Property::Rush),
            "a non-[D-Brigade] play gets no ＜Rush＞"
        );
    }
}
