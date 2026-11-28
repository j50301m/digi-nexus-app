//! EX5-050 Sinduramon（シンドゥーラモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Holy Bird]/[Deva].
//! Digivolve: (none printed — played, or via effects.)
//! [Effect]
//!   ＜Decoy ([Deva] or [Four Sovereigns] trait)＞
//!   [On Play] ＜Draw 1＞. Then, you may play 1 [Deva] trait Digimon card without the same name as
//!     the cards in your battle area or trash from your hand to an empty space in your breeding area
//!     without paying the cost.
//! [Inherited]
//!   [Opponent's Turn] While this Digimon has the [Four Sovereigns] or [God Beast] trait, it gains
//!     ＜Blocker＞.
//! [Security] (none)
//!
//! Q&A references: Q3531, Q3532, Q3533, Q3535.

use crate::cards::prelude::*;

/// Inherited `[Opponent's Turn]`: while the carrier's active top has [Four Sovereigns] or [God
/// Beast], grant ＜Blocker＞. Static-trait read → `DpAndKeyword`.
fn inherited_four_sov_god_beast_blocker_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::ex5_050::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_050::TRAIT_EXACT_2.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX5-050",
    name: "シンドゥーラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::HOLY_BIRD, crate::TypeTrait::DEVA],
    properties: &[Property::Decoy {
        colors: &[],
        traits: &["デーヴァ", "四聖獣"],
    }],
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
            "[On Play] ＜Draw 1＞. Then, you may play 1 [Deva] trait Digimon card without the same name as the cards in your battle area or trash from your hand to an empty space in your breeding area without paying the cost.",
            "【登場時】≪1ドロー≫。その後、自分の手札から、自分のバトルエリアとトラッシュに同じ名称のカードがない、特徴に「デーヴァ」を持つデジモンカード1枚を、空いている自分の育成エリアにコストを支払わずに登場できる。",
            "【登場時】《1抽》。之後，從我方手牌中，1張在我方戰鬥區和廢卡區中沒有相同名稱、擁有「十二神將」特徵的數碼寶貝卡不需耗費消耗值即可在我方育成區空位登場。",
            "【登场时】《抽1张卡》。此后，可以从我方的手牌中，不支付费用将1张与我方战斗区和废弃区中的卡牌不同名称，且拥有“十二神将”特征的数码宝贝卡牌登场到我方空闲的养成区中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                deva_draw_then_breed(ctx, &crate::card_query::catalog::ex5_050::TRAIT_EXACT_3)
            },
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_four_sov_god_beast_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Four Sovereigns] top the inherited grant reads when Sinduramon is buried.
    static FOUR_SOV: CardDef = CardDef {
        number: "T-4SOV",
        name: "Sovereignmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::FOUR_SOVEREIGNS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: draws 1 (breeding non-empty → the optional Deva breed is skipped).
    #[test]
    fn on_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-050".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].breeding.push(inst(9, &["T-FILL"])); // breeding non-empty → no breed play
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // played Sinduramon (−1 from hand) + drew 1 = same count as before.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "＜Draw 1＞ from [On Play]"
        );
    }

    // Inherited: while buried under a [Four Sovereigns] top on the OPPONENT's turn, grant ＜Blocker＞.
    #[test]
    fn inherited_blocker_while_four_sovereigns_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &FOUR_SOV, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-050", "T-4SOV"])); // Sinduramon buried under Four Sov
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Four Sovereigns] carrier gains ＜Blocker＞ on the opponent's turn"
        );
        // A non-Four-Sov / non-God-Beast top does NOT grant it.
        *g.players[0].battle[0].stack_mut() = vec!["EX5-050".into(), "T-FILL".into()];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no grant without [Four Sovereigns]/[God Beast]"
        );
    }

    // [Opponent's Turn]-scoped: no grant on your own turn.
    #[test]
    fn inherited_blocker_off_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &FOUR_SOV]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-050", "T-4SOV"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Opponent's Turn] grant is off on your own turn"
        );
    }
}
