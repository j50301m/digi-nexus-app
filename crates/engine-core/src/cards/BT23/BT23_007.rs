//! BT23-007 Musclemon（マッスルモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / Life attr /
//!   [Muscle Training].
//! Digivolve: Red Lv.2: Cost 0. [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon]
//!   trait: Cost 0.
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [Link DP] +2000 DP
//!   [Link Condition] ＜Link＞ [Appmon] trait: Cost 1 (Plug this card from the hand or battle area
//!     sideways into the specified Digimon in the battle area.)
//!   [Link Effect] ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in
//!     battle, it checks security before the attack ends.)
//! Inherited: (none)
//! Security: (none extra)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT23-007",
    name: "マッスルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::MUSCLE_TRAINING],
    attribute: Attribute::Life,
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
    // [Link Effect] ＜Piercing＞ — granted to the HOST while Musclemon is a link card.
    persistent: &[Persistent {
        active_at: ActiveAt::Link,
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

    static BIG: CardDef = CardDef {
        number: "T-BG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An [Appmon] host — satisfies the ＜Link＞ [Appmon] condition.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::AppStandard,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn static_identity() {
        // `Life` is the attribute cell — §2-3-2: the attribute cell IS a trait, so it reaches `base_traits`, and no variant types it, so it is in `traits`.
        assert_eq!(CARD.attribute.as_trait(), ["ライフ"]);
        assert!(test_base_traits(&CARD).any(|t| t == "ライフ"));
        assert_eq!(
            CARD.link.as_ref().map(|l| (l.traits, l.cost)),
            Some((&["アプモン"][..], 1))
        );
        assert_eq!(CARD.link_dp, 2000);
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "printed red line + the [Appmon] special line"
        );
    }

    // [Security]: at the end of the battle, Musclemon is played for free.
    #[test]
    fn security_plays_at_end_of_battle() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) attacks p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-BG"])); // p1 attacker, DP 5000 (> 1000)
        g.players[0].security = vec!["BT23-007".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-007")),
            "Musclemon was played from security at the end of the battle"
        );
    }

    // [Link Effect] ＜Piercing＞ + [Link DP] +2000 land on the linked host.
    #[test]
    fn linked_host_gains_piercing_and_link_dp() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        let mut host = inst(1, &["T-HOST"]);
        host.links_mut().push("BT23-007".into());
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the host gained ＜Piercing＞ from the link card"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 2000,
            "the host carries the +2000 [Link DP]"
        );
    }
}
