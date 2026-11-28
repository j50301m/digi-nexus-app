//! BT3-024 Airdramon（エアドラモン） — Blue Digimon, Lv.4, DP 4000, play cost 5, Champion, [Mythical Beast], Vaccine.
//! Digivolve: Lv.3 Blue: Cost 2.
//! Effect: [Security] At the end of the battle, play this card without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! The O3 end-of-battle security play (`Op::PlayThisSecurityCardEndOfBattle`, ST7-06/ST20-05
//! pattern): when checked, this card fights its §13-1-8-3 Security-Digimon battle, then at the end
//! of the battle is played to its owner's field for free. `ActiveAt::Security`.

use crate::cards::prelude::*;

fn security_play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-024",
    name: "エアドラモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::MYTHICAL_BEAST],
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
            run: |ctx| security_play_at_end_of_battle(ctx),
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
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // O3: the 3000 attacker checks the 4000 Airdramon security card → loses the §13-1-8-3
    // battle, and Airdramon is then played to its owner's field for free.
    #[test]
    fn security_battle_then_free_play() {
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-ATK"])]; // 3000 attacker
        g.players[1].security = vec!["BT3-024".into()];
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
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "attacker lost the security battle (3000 < 4000) — battle ran first"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT3-024")),
            "Airdramon played to the field for free at end of battle"
        );
        assert!(c.players[1].security.is_empty());
        assert!(!c.players[1].trash.iter().any(|t| t == "BT3-024"));
    }
}
