//! BT2-072 Vilemon（イビルモン） — Purple Digimon, Lv.4, DP 6000, play cost 5, Champion, [Evil], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to
//!         force the opponent to attack it instead.)
//!         [When Attacking] Lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Blocker＞: printed `Property::Blocker` icon (§12-1), no `effects` entry.
//! - `[When Attacking] Lose 2 memory`: a `When::WhenAttacking` self-trigger (no target gate) →
//!   the controller loses 2 (`Op::GainMemory { delta: -2 }`).
//!
//! This file used to carry "the DB has null, the printed DP is 3000" and an equally invented
//! digivolve line. Both holes were the promo face overwriting the base row; the base row now
//! reads DP 6000 and Purple Lv.3 cost 2, and the printed card reads the same. The 3000 was never
//! on the card — it was filled in beside a null.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-072",
    name: "イビルモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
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
    traits: &[crate::TypeTrait::EVIL],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Lose 2 memory.",
            "【アタック時】メモリーを-2する。",
            "【攻擊時】記憶體-2。",
            "【攻击时】内存值-2。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: -2,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn blocker_is_a_printed_keyword_and_has_dp() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT2-072"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
        // 6000 is what the printed card reads. It stood at 3000 for as long as the base row
        // held a null DP and someone filled the gap.
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000);
    }

    #[test]
    fn digivolve_line_is_purple_lv3_cost2() {
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Purple][..]);
        assert_eq!(CARD.digivolve[0].level, Some(3));
        assert_eq!(CARD.digivolve[0].cost, 2);
    }

    #[test]
    fn attacking_loses_two_memory() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // p0-signed
        g.players[0].battle.push(inst(1, &["BT2-072"]));
        g.players[1].security = vec!["T-SEC".into()]; // a clean player attack
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, before - 2);
    }
}
