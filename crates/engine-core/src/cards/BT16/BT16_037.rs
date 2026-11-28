//! BT16-037 KoKabuterimon（コカブテリモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / digivolve Green 0 from Lv.2 /
//!   Rookie / Virus / [Insectoid].
//! [Effect] [On Play] Reveal the top 4 cards of your deck. Add 1 card with the [Insectoid] trait among
//!   them to the hand. Return the rest to the bottom of the deck.
//! [Inherited] [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! [Security] (none)

use crate::card_query::catalog::bt16_037 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_037::ADD_INSECTOID;

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |r| r.matches_trait(&query::TRAIT_EXACT_INSECTOID),
                &ADD_INSECTOID,
            )?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// inherited `[All Turns]` +1000 DP while the carrier (`self_iid`) is suspended.
fn inherited_suspended_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance()
        .is_some_and(|instance| instance.suspended())
}

pub static CARD: CardDef = CardDef {
    number: "BT16-037",
    name: "コカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 card with the [Insectoid] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「昆虫型」を持つデジモンカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中1張擁有「昆蟲型」特徵的數碼寶貝卡加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“昆虫型”特征的数码宝贝卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static INSECT: CardDef = CardDef {
        number: "T-INS",
        name: "Insectmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A host so KoKabuterimon can sit as an inherited (under-top) card.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: reveal 4 = Insectoid + 3 plains → add the Insectoid, rest to deck bottom.
    #[test]
    fn on_play_adds_insectoid() {
        let reg = Registry::new(vec![&CARD, &INSECT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-037".into()];
        // top 4 (tail = top): INSECT(o0), PLAIN, PLAIN, PLAIN.
        g.players[0].deck = vec![
            "T-PLN".into(),
            "T-PLN".into(),
            "T-PLN".into(),
            "T-INS".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Indices(vec![0]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-INS"),
            "the [Insectoid] was added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|x| x.as_str()),
            Some("T-PLN"),
            "rest to bottom"
        );
    }

    // inherited [All Turns]: a suspended carrier (KoKabuterimon buried) gets +1000 DP; not when active.
    #[test]
    fn inherited_suspended_plus_1000() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // Suspended carrier → +1000.
        g.players[0]
            .battle
            .push(inst(1, &["BT16-037", "T-HOST"], true));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "4000 + 1000 (suspended)"
        );
        // Unsuspended → no bonus.
        g.players[0].battle[0].suspended = false;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "not suspended → base DP"
        );
    }
}
