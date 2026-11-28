//! BT6-084 Sistermon Ciel（シスタモン ノワール） — White Digimon, Lv.4, DP 5000, play cost 4, Champion, [Puppet], Virus.
//! Digivolve: (none)
//! Effect: [All Turns] All of your Digimon with [Huckmon] in their names or [Royal Knight] in their
//!         types get +2000 DP.
//!         [On Play] Gain 1 memory.
//!         <规则>名称：也视为“修女兽天蓝”，特征“数据种”。 (only the zh-Hans face prints the
//!         box; the JA and EN faces print no Rule line.)
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q759, Q1470.

use crate::cards::prelude::*;
fn on_play_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-084",
    name: "シスタモン ノワール",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::PUPPET],
    rule_traits: &["データ種"],
    also_named: &["シスタモン シエル"],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Gain 1 memory.",
            "【登場時】メモリーを+1する。",
            "【登場時】記憶體+1。",
            "【登场时】内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_gain_memory(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|argument_0| {
            huckmon_or_rk_recipient(
                argument_0,
                &crate::card_query::catalog::bt6_084::NAME_CONTAINS_1,
                &crate::card_query::catalog::bt6_084::TRAIT_EXACT_1,
            )
        }),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUCK: CardDef = CardDef {
        number: "T-HUCK",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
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

    // [All Turns]: a Huckmon and a Royal Knight each get +2000 DP; a plain Digimon does not.
    #[test]
    fn huckmon_and_royal_knight_get_plus_2000() {
        let reg = Registry::new(vec![&CARD, &HUCK, &RK, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-084"]));
        g.players[0].battle.push(stack_of(2, &["T-HUCK"]));
        g.players[0].battle.push(stack_of(3, &["T-RK"]));
        g.players[0].battle.push(stack_of(4, &["T-F"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            4000,
            "Huckmon 2000 + 2000"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 3, 9000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            9000,
            "Royal Knight 7000 + 2000"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 4, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 4),
            3000,
            "plain Digimon unchanged"
        );
    }

    // Q1470 (Rule): also 「シスタモン シエル」, and the other attribute on top of the printed one.
    #[test]
    fn treated_as_sistermon_ciel_and_both_attributes() {
        assert!(
            crate::test_name_is(&CARD, "シスタモン シエル"),
            "also named シスタモン シエル"
        );
        assert!(
            crate::test_name_is(&CARD, "シスタモン ノワール"),
            "still its printed name"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "ウィルス種"),
            "the printed attribute reads as a trait (§2-3-2)"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "データ種"),
            "the Rule grants the other attribute"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "パペット型"),
            "keeps [Puppet]"
        );
    }

    // [On Play]: gain 1 memory.
    #[test]
    fn on_play_gains_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].hand = vec!["BT6-084".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // 4 − 4 (play cost) + 1 (on play) = 1.
        assert_eq!(e.committed().memory, 1);
    }
}
