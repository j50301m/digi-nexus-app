//! BT6-082 Sistermon Blanc（シスタモン ブラン） — White Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Puppet], Vaccine.
//! Digivolve: (none)
//! Effect: [All Turns] While you have a Digimon with [Huckmon] in its name or [Royal Knight] in its
//!         type in play, all of your Digimon with [Sistermon] in their names gain ＜Blocker＞. (When
//!         an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to
//!         attack it instead.)
//!         [On Play] Trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// A1②: grant ＜Blocker＞ to a recipient [Sistermon] WHILE the controller has a [Huckmon]/[Royal
/// Knight] Digimon in play. The board gate reads the SOURCE's controller's field; the recipient
/// filter (`Scope::YourMatching(sistermon_digimon_recipient)`) selects which Digimon receive it.
fn sistermon_blocker_grant_condition(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        huckmon_or_rk(
            d,
            &crate::card_query::catalog::bt6_082::NAME_CONTAINS_1,
            &crate::card_query::catalog::bt6_082::TRAIT_EXACT_1,
        )
    })
}

fn on_play_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-082",
    name: "シスタモン ブラン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::PUPPET],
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
            "[On Play] Trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【登場時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
            "【登場時】《1抽》（從我方的卡組中抽取1張卡片）",
            "【登场时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_draw(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|argument_0| {
            sistermon_digimon_recipient(
                argument_0,
                &crate::card_query::catalog::bt6_082::NAME_CONTAINS_2,
            )
        }),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: sistermon_blocker_grant_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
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
    // Another [Sistermon] Digimon (the grant should reach it).
    static OTHER_SISTERMON: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ノワール",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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

    // [All Turns]: with a Huckmon in play, both Sistermon Digimon gain ＜Blocker＞.
    #[test]
    fn sistermon_gain_blocker_while_huckmon_in_play() {
        let reg = Registry::new(vec![&CARD, &HUCK, &OTHER_SISTERMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-082"])); // Blanc (a Sistermon)
        g.players[0].battle.push(stack_of(2, &["T-SIS"])); // another Sistermon
        g.players[0].battle.push(stack_of(3, &["T-HUCK"])); // the gate
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "Blanc has ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "other Sistermon has ＜Blocker＞"
        );
    }

    #[test]
    fn no_blocker_without_huckmon_or_rk() {
        let reg = Registry::new(vec![&CARD, &OTHER_SISTERMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-082"]));
        g.players[0].battle.push(stack_of(2, &["T-SIS"]));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Blocker));
        assert!(!crate::has_keyword(&g, &reg, 2, Property::Blocker));
    }

    // [On Play]: ＜Draw 1＞.
    #[test]
    fn on_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT6-082".into()];
        g.players[0].deck = vec!["T-F".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "drew 1 (Blanc played, 1 drawn)");
        assert_eq!(c.players[0].deck.len(), 1);
    }
}
