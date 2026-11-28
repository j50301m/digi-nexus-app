//! BT1-060 MagnaAngemon（ホーリーエンジェモン） — Yellow Lv.5 Digimon, DP 6000, play cost 7, Ultimate, [Archangel], Vaccine.
//! Digivolve: Lv.4 Yellow: Cost 3.
//! Effect: [On Play] Trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of
//!         your security stack.)
//! Inherited: [Your Turn] This Digimon gets +1000 DP for every 3 security cards you have.
//! Security: (none)

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-060",
    name: "ホーリーエンジェモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::ARCHANGEL],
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
            "[On Play] Trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【登場時】≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）",
            "【登場時】《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
            "【登场时】《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）",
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
        // [Your Turn] +1000 DP for every 3 security cards you have.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| Some(pctx.security_count(pctx.controller).triples()),
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECCARD: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_recovers_one_from_deck() {
        let reg = Registry::new(vec![&CARD, &BASE, &SECCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT1-060".into()];
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[0].security = vec!["T-SEC".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].security.len(), 3); // 2 + 1 recovered
        assert_eq!(e.committed().players[0].deck.len(), 0);
    }

    #[test]
    fn inherited_dp_scales_with_security_in_steps_of_three() {
        let reg = Registry::new(vec![&CARD, &BASE, &SECCARD]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 1;
        // MagnaAngemon as a digivolution card under a Lv.4 carrier (inherited box live).
        g.players[0].battle.push(stack_of(1, &["BT1-060", "T-Y4"]));
        // 6 security ⇒ floor(6/3) = 2 ⇒ +2000.
        g.players[0].security = vec!["T-SEC".into(); 6];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 2000);
        assert_eq!(effective_dp(&g, &reg, 1), 4000 + 2000);
        // 5 security ⇒ floor(5/3) = 1 ⇒ +1000.
        g.players[0].security = vec!["T-SEC".into(); 5];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 1000);
        assert_eq!(effective_dp(&g, &reg, 1), 4000 + 1000);
        // 2 security ⇒ floor(2/3) = 0 ⇒ no bonus.
        g.players[0].security = vec!["T-SEC".into(); 2];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(effective_dp(&g, &reg, 1), 4000);
    }
}
