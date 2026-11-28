//! BT3-065 Gururumon（グルルモン） — Black Digimon, Lv.4, DP 4000, play cost 5, Champion, [Beast], Vaccine.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [Security] At the end of the battle, play this card without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! The `[Security]` box is the O3 mechanism (`Op::PlayThisSecurityCardEndOfBattle`): the revealed
//! Gururumon FIRST fights its §13-1-8-3 Security-Digimon battle (4000 DP, never itself deleted
//! §14-2-3), and only at the end of that battle is it played to the field for free. No `[On Play]`
//! box, so playing it just lands a Lv.4 Digimon. Template: ST8-06 Coredramon (minus its [On Play]).

use crate::cards::prelude::*;

fn play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-065",
    name: "グルルモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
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
    traits: &[crate::TypeTrait::BEAST],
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // A weak attacker (DP 2000) checks p1's security: Gururumon (a 4000 Security Digimon) wins the
    // §13-1-8-3 battle (never itself deleted), then plays itself to the field for free at end of
    // battle (O3).
    #[test]
    fn security_o3_plays_after_winning_security_battle() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-065"], false)); // attacker = a Gururumon (4000)
        g.players[1].security = vec!["BT3-065".into()]; // p1's lone security = a Gururumon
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
        // The security Gururumon won the 4000-vs-4000 security battle (the checker, also 4000, is
        // deleted on a tie §14-2; the Security Digimon is never itself deleted) and then played to
        // p1's field for free.
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT3-065")),
            "Gururumon played itself to the field at end of battle"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the security card left the stack"
        );
    }
}
