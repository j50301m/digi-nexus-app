//! BT21-041 Calendamon（カレンダモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / Tool / [Calendar].
//! Digivolve: Yellow Lv.2: Cost 0. [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait:
//!   Cost 0.
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [Link DP] +2000 DP
//! [Link Effect]
//!   ＜Link＞ [Appmon] trait: Cost 1
//!   [Your Turn] All of your opponent's Security Digimon get -3000 DP.
//! [Security] (none extra)
//! (no official Q&A)
//!
//! - traits (Appmon convention): "Stnd./Appmon" → `Stnd.`/`Appmon` traits + the type `Calendar`.
//!   The "Tool" attribute is not a §2-6 `Attribute` variant → `Attribute::Absent`, the word carried in `traits`.
//! - digivolve: printed Yellow Lv.2 cost 0 PLUS the special `Lv.2 w/[Appmon] trait: Cost 0`.
//! - effect[0] `[Security]` (`When::Security`, `ActiveAt::Security`): "at the end of the battle, play
//!   this card without paying the cost" = `Op::PlayThisSecurityCardEndOfBattle` (BT21-015 idiom).
//! - link ＜Link＞: the card's own `[Link]` box ([Appmon] trait, cost 1).
//! - link `[Your Turn]`: a `SecuritySide::Opponents` `SecurityMod` (-3000) — on YOUR turn all of
//!   the opponent's Security Digimon get -3000 DP (ST19-03 W4 idiom).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT21-041",
    name: "カレンダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Appmon] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["アプモン"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CALENDAR],
    attribute: Attribute::Tool,
    form: Form::AppStandard,
    link_dp: 2000,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    effect_texts: &[EffectText {
        passive: &[],
        id: "security-play-after-battle",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] At the end of the battle, play this card without paying the cost.",
            "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
            "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
            "【安防】当战斗结束时，不支付费用登场此卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle])),
        },
    )],
    // link [Your Turn]: all of the opponent's Security Digimon get -3000 DP.
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Link,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -3000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APPMON: CardDef = CardDef {
        number: "T-APP",
        name: "Appmon-ish",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn static_data() {
        // The printed row reads 「並/アプモン ｜ ツール ｜ カレンダー」 — §2-3-2: the attribute cell
        // IS a trait, so it reaches `base_traits`.
        assert_eq!(CARD.attribute.as_trait(), ["ツール"]);
        assert!(test_base_traits(&CARD).any(|t| t == "ツール"));
        assert_eq!(
            CARD.link.as_ref().map(|l| (l.traits, l.cost)),
            Some((&["アプモン"][..], 1))
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アプモン"] && r.cost == 0)
        );
    }

    #[test]
    fn base_dp_does_not_include_link_bonus() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT21-041"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 1000, "base DP on top");
    }

    #[test]
    fn linked_card_debuffs_opponent_security_digimon() {
        let reg = Registry::new(vec![&CARD, &APPMON, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0; // your turn → the debuff is live against the opponent's security
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        let mut atk = inst(1, &["T-ATK"]).with_links(vec!["BT21-041".into()]);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        // p1's security is a 1000-DP Appmon → with -3000 it has 0 effective DP as a Security Digimon.
        g.players[1].security = vec!["T-APP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        // The security Appmon (effective 1000 − 3000 ≤ 0) loses the battle to the 6000 attacker, so
        // p0's attacker survives the security check.
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "attacker survived (the debuffed Security Digimon was beaten)"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the security card was checked"
        );
    }

    // `[Security]` (O3): p0's player attack reveals Calendamon in p1's security; it fights the
    // §13-1-8-3 battle and is then played to p1's field for free instead of being trashed.
    #[test]
    fn security_plays_at_end_of_battle() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ATK"])); // 6000 attacker
        g.players[1].security = vec!["BT21-041".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-041")),
            "Calendamon was played to the field at the end of the battle"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "BT21-041"),
            "it did not go to the trash"
        );
        assert_eq!(c.memory, 3, "played without paying the cost");
    }
}
