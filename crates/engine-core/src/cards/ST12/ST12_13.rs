//! ST12-13 Sistermon Ciel（シスタモン ノワール） — White Digimon, Lv.4, DP 5000, play cost 4, Champion, [Puppet], Virus.
//! Digivolve: (none)
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Huckmon] in its name or
//!         [Royal Knight] in its traits among them to your hand. Trash the rest.
//!         [All Turns] All of your Digimon with [Huckmon] in their names or [Royal Knight] in their
//!         traits gain ＜Reboot＞. (Unsuspend this Digimon during your opponent's unsuspend phase.)
//!         ※名称:「シスタモン シエル」特徴:「データ種」としても扱う。
//!         (The English print is the mirror: Data on the face, [Virus] granted by the Rule. The
//!          Japanese card list takes priority, and both readings end at {Virus, Data} — Q760.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest(ctx, 3, |argument_0| {
        huckmon_or_rk(
            argument_0,
            &crate::card_query::catalog::st12_13::NAME_CONTAINS_1,
            &crate::card_query::catalog::st12_13::TRAIT_EXACT_1,
        )
    })
}
pub static CARD: CardDef = CardDef {
    number: "ST12-13",
    name: "シスタモン ノワール",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::White],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::PUPPET],
    rule_traits: &["データ種"],
    also_named: &["シスタモン シエル"],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Huckmon] in its name or [Royal Knight] in its traits among them to your hand. Trash the rest.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ハックモン」を含むか特徴に「ロイヤルナイツ」を持つカード1枚を手札に加える。残りは破棄する。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「哈克獸」或擁有「皇家騎士」特徵的卡片加入手牌。廢除其餘卡片。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“哈克兽”或拥有“皇家骑士”特征的卡牌加入手牌，剩余的卡牌丢弃。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|argument_0| {
            huckmon_or_rk_recipient(
                argument_0,
                &crate::card_query::catalog::st12_13::NAME_CONTAINS_1,
                &crate::card_query::catalog::st12_13::TRAIT_EXACT_1,
            )
        }),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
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
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static NON: CardDef = CardDef {
        number: "T-NON",
        name: "Nonmon",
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

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &HUCK, &RK, &PLAIN, &NON])
    }

    #[test]
    fn on_play_adds_one_match_and_trashes_the_rest() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["ST12-13".into()];
        // Top 3 (deck tail = top): T-HUCK (offset 0, the only match), then two non-matches.
        g.players[0].deck = vec!["T-NON".into(), "T-NON".into(), "T-HUCK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-HUCK")); // added
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-NON").count(),
            2
        ); // rest trashed
        assert!(c.players[0].deck.is_empty()); // nothing returned to the deck
    }

    #[test]
    fn grants_reboot_to_huckmon_and_royal_knight_only() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["ST12-13"])); // Ciel (the granter)
        g.players[0].battle.push(stack_of(2, &["T-HUCK"])); // name match
        g.players[0].battle.push(stack_of(3, &["T-RK"])); // trait match
        g.players[0].battle.push(stack_of(4, &["T-PLAIN"])); // neither
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 2, Property::Reboot, true);
        assert!(has_keyword(&g, &reg, 2, Property::Reboot)); // Huckmon name → Reboot
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 3, Property::Reboot, true);
        assert!(has_keyword(&g, &reg, 3, Property::Reboot)); // Royal Knight trait → Reboot
        assert!(!has_keyword(&g, &reg, 4, Property::Reboot)); // plain → no Reboot
        assert!(!has_keyword(&g, &reg, 1, Property::Reboot)); // Ciel itself doesn't qualify
    }

    #[test]
    fn treated_as_sistermon_noir_with_virus() {
        // The alias name + rule-trait are visible to name/trait views.
        assert!(crate::test_name_is(&CARD, "シスタモン シエル"));
        assert!(crate::test_name_contains(&CARD, "シスタモン")); // both sisters hold it
        // Q760: treated as having BOTH attributes, one at a time. The Q counts three traits
        // (the printed row plus the two attributes); `base_traits` also carries the FORM
        // cell (§2-3-2), so the engine's list is one longer.
        assert!(crate::test_base_traits(&CARD).any(|t| t == "ウィルス種"));
        assert!(crate::test_base_traits(&CARD).any(|t| t == "データ種"));
    }
}
