//! BT24-053 Protecmon（プロテクモン） — Digimon / Black / Lv.3 / DP 2000 / play 3 / Stnd./Appmon / System /
//!   [Security].
//! Digivolve: Black Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0
//! [Effect]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Link DP] DP+2000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 1 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Inherited] (none) / [Security] (none)
//! (no official Q&A)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT24-053",
    name: "プロテクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Appmon] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["アプモン"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SECURITY],
    attribute: Attribute::System,
    form: Form::AppStandard,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    properties: &[Property::Blocker],
    // [Link Effect] ＜Blocker＞ — while a link card, the host gains ＜Blocker＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Link,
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

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Linking Protecmon (Action::Link, cost 1) onto an [Appmon] host grants the host ＜Blocker＞
    // (the [Link Effect]) and +2000 DP (the [Link DP]).
    #[test]
    fn link_grants_host_blocker_and_dp() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT24-053".into()];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "host has no ＜Blocker＞ before"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.memory, 4, "link cost 1 paid (5 → 4)");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.links().len(), 1, "Protecmon linked");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "[Link Effect] ＜Blocker＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000 + 2000,
            "[Link DP] +2000"
        );
    }

    // The printed ＜Blocker＞ is live while Protecmon itself is a field Digimon.
    #[test]
    fn printed_blocker_on_field() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT24-053"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
