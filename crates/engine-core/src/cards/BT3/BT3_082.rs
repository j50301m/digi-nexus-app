//! BT3-082 BlackGatomon（ブラックテイルモン） — Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, [Dark Animal],
//! Vaccine.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: [Security] At the end of the battle, play this card without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! The single `[Security]` box is the O3 mechanism (`Op::PlayThisSecurityCardEndOfBattle`,
//! ST7-06 idiom): the revealed BlackGatomon FIRST fights its §13-1-8-3 Security-Digimon battle,
//! then at the end of that battle is played to the field for free. There is no `[On Play]`.

use crate::cards::prelude::*;

fn play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-082",
    name: "ブラックテイルモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::DARK_ANIMAL],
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
            run: |ctx| play_at_end_of_battle(ctx),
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
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // O3: the revealed BlackGatomon (4000) fights the attacker (3000) — the attacker loses the
    // §13-1-8-3 battle — then BlackGatomon is played to the defender's field for free.
    #[test]
    fn security_battle_then_play() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-SM"])); // attacker, 3000
        g.players[1].security = vec!["BT3-082".into()];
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
        // The attacker lost the security battle to the 4000 BlackGatomon.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "attacker deleted by the checker"
        );
        // BlackGatomon was played to the defender's field (not trashed).
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT3-082")),
            "played to the field at the end of the battle"
        );
        assert!(!c.players[1].trash.iter().any(|x| x == "BT3-082"));
        assert_eq!(c.players[1].security.len(), 0);
    }
}
