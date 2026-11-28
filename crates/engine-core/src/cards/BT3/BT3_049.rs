//! BT3-049 Flymon（フライモン） — Green Digimon, Lv.4, DP 4000, play cost 5, Champion, [Insectoid], Virus.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: [Security] At the end of the battle, play this card without paying its memory cost.
//!
//! `[Security]` is the O3 mechanism (`Op::PlayThisSecurityCardEndOfBattle`): the revealed Flymon
//! fights its §13-1-8-3 security battle, then — at the END of that battle (§14-2-3, even if it
//! lost) — plays to the field for free (firing any `[On Play]`; Flymon has none). Mirrors ST9-10.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-049",
    name: "フライモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::INSECTOID],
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

    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // p0 attacks the player; p1's checked Flymon fights the security battle, then at end of battle
    // plays to p1's field for free (it is NOT deleted by losing — §14-2-3 / the O3 path).
    #[test]
    fn security_plays_at_end_of_battle() {
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-ATK"])); // 5000 attacker
        g.players[1].security = vec!["BT3-049".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT3-049")),
            "Flymon played to the field at end of battle"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "BT3-049"),
            "it did not go to the trash"
        );
    }
}
