//! ST14-06 Witchmon（ウィッチモン） — Purple Digimon, Lv.4, DP 5000, play cost 5, Champion, [Wizard], Data.
//! Digivolve: cost 2 from a Lv.3 Purple.
//! Effect: [When Digivolving] Trash the top 3 cards of your deck.
//! Inherited: [Your Turn] While this Digimon has the [Wizard] or [Demon Lord] trait, it gets
//!            +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 3,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST14-06",
    name: "ウィッチモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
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
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Trash the top 3 cards of your deck.",
            "【進化時】自分のデッキの上から3枚破棄する。",
            "【進化時】從我方卡組最上面廢除3張卡片。",
            "【进化时】丢弃我方卡组最上方的3张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |argument_0| {
                inherited_wizard_dl_condition(
                    argument_0,
                    &crate::card_query::catalog::st14_06::TRAIT_EXACT_1,
                    &crate::card_query::catalog::st14_06::TRAIT_EXACT_2,
                )
            },
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Mega with [Demon Lord] to host Witchmon as a digivolution card (inherited DP test).
    static DLHOST: CardDef = CardDef {
        number: "T-DLHOST",
        name: "DLhost",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::DEMON_LORD],
        ..CardDef::EMPTY
    };
    static PLAINHOST: CardDef = CardDef {
        number: "T-PLAINHOST",
        name: "Plainhost",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_digivolving_trashes_top_3() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-BASE3"]));
        g.players[0].hand = vec!["ST14-06".into()];
        g.players[0].deck = vec!["X1".into(), "X2".into(), "X3".into(), "X4".into()];
        let mut e = Engine::new(g, &reg);
        // Digivolve Witchmon onto the Lv.3 base (cost 2). The §8-1-3 draw takes 1 first, then the
        // [When Digivolving] trashes the top 3 → deck 4 - 1(draw) - 3(trash) = 0.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].trash.len(), 3);
        assert!(e.committed().players[0].deck.is_empty());
    }

    #[test]
    fn inherited_dp_under_demon_lord_host_but_not_plain() {
        let reg = Registry::new(vec![&CARD, &DLHOST, &PLAINHOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Witchmon as a digivolution card under each host.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST14-06", "T-DLHOST"]));
        g.players[0]
            .battle
            .push(stack_of(2, &["ST14-06", "T-PLAINHOST"]));
        // [Demon Lord] host: 10000 + 2000.
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000);
        // Plain host (no Wizard/Demon Lord): no bonus.
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 10000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 10000);
    }
}
