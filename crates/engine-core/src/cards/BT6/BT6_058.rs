//! BT6-058 Nanimon（ナニモン） — Black Digimon, Lv.4, DP 2000, play cost 3, Champion, [Invader], Virus.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [Security] At the end of the battle, play this card without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! The single `[Security]` box is the O3 mechanism (`Op::PlayThisSecurityCardEndOfBattle`,
//! ST7-06 idiom): the revealed Nanimon FIRST fights its §13-1-8-3 Security-Digimon battle, then at
//! the end of that battle is played to the field for free (Q1450: once it enters it is a normal
//! Digimon, not a Security Digimon; Q1451: it is played regardless of the battle's outcome). There
//! is no `[On Play]`.

use crate::cards::prelude::*;

fn play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-058",
    name: "ナニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::INVADER],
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
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // O3: the revealed Nanimon (2000) fights the attacker (1000) — the attacker loses the
    // §13-1-8-3 battle — then Nanimon is played to the defender's field for free.
    #[test]
    fn security_battle_then_play() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-SM"])); // attacker, 1000
        g.players[1].security = vec!["BT6-058".into()];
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
        // The attacker lost the security battle to the 2000 Nanimon.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "attacker deleted by the checker"
        );
        // Nanimon was played to the defender's field (not trashed).
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-058")),
            "played to the field at the end of the battle"
        );
        assert!(!c.players[1].trash.iter().any(|x| x == "BT6-058"));
        assert_eq!(c.players[1].security.len(), 0);
    }
}
