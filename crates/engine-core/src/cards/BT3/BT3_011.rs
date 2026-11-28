//! BT3-011 Greymon（グレイモン） — Red Digimon, Lv.4, DP 4000, play cost 5, Champion, [Dinosaur], Virus.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: [Security] At the end of the battle, play this card without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! The `[Security]` box is the O3 mechanism (`Op::PlayThisSecurityCardEndOfBattle`, ST8-06
//! idiom): the revealed Greymon FIRST fights its §13-1-8-3 Security-Digimon battle (4000 DP,
//! never itself deleted §14-2-3), and only at the end of that battle is it played to the field
//! for free. Greymon has no `[On Play]`, so it simply enters play.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-011",
    name: "グレイモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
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
            "[Security] At the end of the battle, play this card without paying its memory cost.",
            "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
            "【安全區】對戰結束時，不需耗費消耗值即可登場。",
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// O3: the Security Digimon FIGHTS first (deleting the ≤4000 attacker), THEN Greymon is
    /// played to the defender's field for free.
    #[test]
    fn security_battle_then_play() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50; // the played Greymon must not reuse the attacker's iid
        g.players[0].battle.push(stack_of(1, &["T-SM"])); // attacker, 3000 (≤4000)
        g.players[1].security = vec!["BT3-011".into()];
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
        // Attacker (3000) lost the §13-1-8-3 battle to Greymon (4000) — battle before play.
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        // Greymon was then played to p1's field (not trashed).
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT3-011"))
        );
        assert_eq!(c.players[1].security.len(), 0); // the security card consumed
    }
}
