//! BT3-027 Paildramon（パイルドラモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Dragonkin], Free.
//! Digivolve: Lv.4 Blue OR Green: Cost 3.
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has [Imperialdramon] in its name,
//!            unsuspend it.
//! Security: (none)
//!
//! - MONO-BLUE card: `colors: &[Blue]`. The printed name band is one blue gradient; the two
//!   colours in the digivolve line are a CHOICE OF SOURCE, not this card's own identity (folding
//!   them in made it answer yes to the wrong colour reads — see the comment on the field).

use crate::card_query::catalog::bt3_027 as query;
use crate::cards::prelude::*;

fn inherited_unsuspend_imperialdramon(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [Imperialdramon] in its name" — read the carrier's TOP card.
    if !top_card_def(ctx.game, ctx.registry, &me)
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_1))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-027",
    name: "パイルドラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    // One colour, off the printed card. The two-colour digivolve requirement below is a
    // CHOICE of source colour, not part of this card's own identity; folding it in here made
    // the card answer yes to the wrong colour reads.
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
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
            level: Some(4),
            cost: 3,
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
    traits: &[crate::TypeTrait::DRAGONKIN],
    properties: &[Property::Jamming],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】[每回合1次]",
            "【攻击时】［每回合1次］",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If this Digimon has [Imperialdramon] in its name, unsuspend it.",
            "【アタック時】[ターンに1回]このデジモンが名称に「インペリアルドラモン」を含むとき、このデジモンをアクティブにする。",
            "【攻擊時】[每回合1次]此數碼寶貝在名稱包含「帝皇龍甲獸」時，此數碼寶貝置為活動狀態。",
            "【攻击时】［每回合1次］当此数码宝贝名称中包含“帝皇龙甲兽”时，将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_unsuspend_imperialdramon(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A top card whose name contains "Imperialdramon" (the inherited trigger's gate).
    static IMP_TOP: CardDef = CardDef {
        number: "T-IMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn has_printed_jamming() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT3-027"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }

    // Two alt digivolve lines: a green Lv.4 source qualifies for the cost-3 line.
    #[test]
    fn green_source_satisfies_digivolve_line() {
        let reg = Registry::new(vec![&CARD]);
        let d = reg.get("BT3-027").expect("registered");
        assert_eq!(d.digivolve.len(), 2);
        assert!(
            d.digivolve
                .iter()
                .any(|r| *r.colors == [Color::Green] && r.cost == 3 && r.level == Some(4))
        );
        assert!(
            d.digivolve
                .iter()
                .any(|r| *r.colors == [Color::Blue] && r.cost == 3 && r.level == Some(4))
        );
    }

    // Inherited [When Attacking][OPT]: while the carrier's name contains "Imperialdramon", the
    // attacker (which suspends on §11-2 declaration) is unsuspended back.
    #[test]
    fn inherited_unsuspends_imperialdramon_carrier() {
        let reg = Registry::new(vec![&CARD, &IMP_TOP, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        // Imperialdramon over Paildramon (the inherited box is live; name has "Imperialdramon").
        g.players[0]
            .battle
            .push(inst(1, &["BT3-027", "T-IMP"], false));
        g.players[1].security = vec!["T-LOW".into()]; // 1000 — the 12000 attacker survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the Imperialdramon-named carrier unsuspended itself after attacking"
        );
    }

    // Carrier name lacks "Imperialdramon" → the inherited box does nothing (attacker stays
    // suspended after declaring).
    #[test]
    fn inherited_noop_when_name_lacks_imperialdramon() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT3-027", "T-PLN"], false));
        g.players[1].security = vec!["T-LOW".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "no name match ⇒ the attacker remains suspended"
        );
    }
}
