//! EX5-035 Hawkmon（ホークモン） — Digimon / Green / Lv.3 / DP 2000 / play 3 / Rookie / Free / [Avian].
//! Digivolve: Green Lv.2: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add all Digimon cards with ＜Fortitude＞ among
//!     them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

/// "a Digimon card with ＜Fortitude＞" — a Digimon printing the ＜Fortitude＞ keyword (§16-27).
fn fortitude_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.has_keyword(Property::Fortitude)
}

fn on_play_reveal_add_fortitude(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // "Add ALL Digimon cards with ＜Fortitude＞" — every matching offset (no pick).
            let to_hand_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, fortitude_digimon);
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-035",
    name: "ホークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AVIAN],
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
            "[On Play] Reveal the top 3 cards of your deck. Add all Digimon cards with ＜Fortitude＞ among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の≪不屈≫を持つデジモンカード全てを手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中持有《不屈》的數碼寶貝卡全數加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中所有拥有《不屈》效果的数码宝贝卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal_add_fortitude(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Green Digimon printing ＜Fortitude＞ (a valid add target).
    static FORT: CardDef = CardDef {
        number: "T-FORT",
        name: "Fortmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Fortitude],
        ..CardDef::EMPTY
    };
    // A Digimon WITHOUT ＜Fortitude＞.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An Option printing ＜Fortitude＞ would NOT be a "Digimon card" — but no such option exists;
    // use a non-Digimon to prove the card-type filter.
    static NOT_DIGI: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        properties: &[Property::Fortitude],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: reveal 3 → add ALL Fortitude Digimon (two here), the non-Fortitude Digimon and the
    // Fortitude OPTION are NOT added; the rest goes to the deck bottom.
    #[test]
    fn on_play_adds_all_fortitude_digimon() {
        let reg = Registry::new(vec![&CARD, &FORT, &PLAIN, &NOT_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX5-035".into()];
        // tail = top: revealed top 3 = FORT(o0), NOT_DIGI(o1), FORT(o2); PLAIN sits below (not seen).
        g.players[0].deck = vec![
            "T-PLN".into(),
            "T-FORT".into(),
            "T-OPT".into(),
            "T-FORT".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        let forts = c.players[0]
            .hand
            .iter()
            .filter(|c| c.as_str() == "T-FORT")
            .count();
        assert_eq!(
            forts, 2,
            "both revealed ＜Fortitude＞ Digimon added to hand"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OPT".to_string()),
            "the ＜Fortitude＞ Option is not a Digimon card"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PLN".to_string()),
            "the below-reveal card was not seen"
        );
        // The non-added revealed card (T-OPT) went to the deck bottom (front = index 0).
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-OPT"),
            "rest to the bottom"
        );
    }

    // [On Play] with no ＜Fortitude＞ Digimon in the reveal: nothing is added.
    #[test]
    fn on_play_adds_nothing_without_fortitude() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX5-035".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "no ＜Fortitude＞ Digimon → nothing added"
        );
        assert_eq!(c.players[0].deck.len(), 3, "all 3 returned to the deck");
    }

    // Inherited [All Turns]: +1000 DP while suspended (both turns).
    #[test]
    fn inherited_suspended_plus_1000() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        // Hawkmon buried under a host; host suspended → +1000.
        g.players[0]
            .battle
            .push(inst(1, &["EX5-035", "T-PLN"], true));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 1000,
            "suspended → +1000"
        );
        g.players[0].battle[0].suspended = false;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "unsuspended → no bonus"
        );
    }
}
