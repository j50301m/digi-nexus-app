//! BT23-010 GeoGreymon（ジオグレイモン） — Digimon / Red·Black / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Dinosaur]/[CS].
//! Digivolve: Red/Black Lv.3: Cost 3 (§4-24 dual colour = TWO single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Agumon] in name or w/[CS] trait: Cost 2.
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   ＜Raid＞ ＜Blocker＞
//! [Inherited] ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (the end-of-battle self-play above)
//! (no official Q&A)

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT23-010",
    name: "ジオグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Agumon] in name OR w/[CS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("アグモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::CS],
    properties: &[Property::Raid, Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "security-box",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] At the end of the battle, play this card without paying the cost.＜Raid＞ ＜Blocker＞",
            "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。≪突進≫≪ブロッカー≫",
            "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
            "【安防】当战斗结束时，不支付费用登场此卡牌。\n《突进》《阻挡者》",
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

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_are_or_split_with_special_condition() {
        // Dual colour = two single-colour lines; special = Agumon-name + CS-trait lines at cost 2.
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("アグモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.cost == 2)
        );
    }

    // Inherited ＜Blocker＞ while buried under a carrier.
    #[test]
    fn inherited_blocker_when_buried() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT23-010", "T-TOP"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "inherited ＜Blocker＞ when buried"
        );
    }

    // [Security]: at the end of the battle the card is played for free (the security Digimon is
    // never itself deleted in the §13-1-8-3 battle, §14-2-3).
    #[test]
    fn security_plays_at_end_of_battle() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) attacks p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT23-010".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-010")),
            "GeoGreymon was played from security at the end of the battle"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}
