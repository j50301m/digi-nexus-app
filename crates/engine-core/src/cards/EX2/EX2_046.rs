//! EX2-046 ADR-02 Searcher（ADR-02=サーチャー） — Digimon / White / Level none / DP 1000 / play 3.
//! Traits: [D-Reaper] / [Intel Acquisition Agent].
//! [Effect]
//!   (Rule) You can include up to 50 copies of cards with this card's card number in your deck.
//!   When you would play this card from your hand, reduce its play cost by 2 if you don't have
//!     another [ADR-02 Searcher] in play.
//!   [Your Turn] This Digimon can't attack players.
//!   [On Play] ＜Draw 1＞.
//! [Inherited]
//!   [Your Turn] All of your Digimon with [D-Reaper] in their traits get +1000 DP.
//! [Security] (none)
//!
//! Q&A references: Q3342.

use crate::card_query::catalog::ex2_046 as query;
use crate::cards::prelude::*;

/// "a Digimon with [D-Reaper] in its traits" — the inherited-aura recipient predicate.
fn is_dreaper_trait(d: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::ex2_046::TRAIT_EXACT_1.matches(&d)
}

fn another_searcher_in_play(ctx: &PersistentCtx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.matches_name(&query::PRINTED_1)
    })
}

fn on_play_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-046",
    name: "ADR-02=サーチャー",
    card_type: CardType::Digimon,
    form: Form::DReaper,
    colors: &[Color::White],
    level: CardNumber::ABSENT,
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::INTEL_ACQUISITION_AGENT],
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
            "[On Play]＜Draw 1＞ (Draw 1 card from your deck.)",
            "【登場時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
            "【登場時】《1抽》（從我方的卡組中抽取1張卡片）",
            "【登场时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
    // -2 when you don't have another [ADR-02 Searcher] in play (Q3342: met even with no Digimon).
    play_cost_mods: &[PlayCostMod {
        reduction: |ctx| if another_searcher_in_play(ctx) { 0 } else { 2 },
    }],
    persistent: &[
        // [Your Turn] this Digimon can't attack players.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::AttackPlayers)],
            },
        },
        // [Inherited][Your Turn] all your [D-Reaper]-trait Digimon get +1000 DP.
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::YourMatching(is_dreaper_trait),
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
    ],
    // (Rule) "up to 50 copies of cards with this card's card number in your deck" — §2-3-4-6
    // (the deck-building copy limit BECOMES 50), escaping the §1-4-1-2 default of 4.
    deck_copy_limit: Some(50),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OTHER_DREAPER: CardDef = CardDef {
        number: "T-DR",
        name: "Otherreaper",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited aura: while ADR-02 is buried under a [D-Reaper] Digimon, that Digimon gets +1000 DP
    // on your turn.
    #[test]
    fn inherited_buff_your_turn() {
        let reg = Registry::new(vec![&CARD, &OTHER_DREAPER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // A [D-Reaper] Digimon carrying ADR-02 as a digivolution card (top = last element).
        g.players[0].battle.push(inst(1, &["EX2-046", "T-DR"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "4000 + 1000 (your turn)"
        );
        // Opponent's turn → the [Your Turn] aura is inactive.
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "no buff on opponent's turn"
        );
    }

    // Self reduction: with NO other [ADR-02 Searcher] in play, the −2 fires (3 → 1 net cost).
    #[test]
    fn play_cost_reduction_when_alone() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX2-046".into()];
        g.players[0].deck = vec!["X".into(), "Y".into()]; // for the [On Play] ＜Draw 1＞
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        // cost 3 − 2 = 1 spent from a starting 5.
        assert_eq!(e.committed().memory, 4, "no other ADR-02 → −2, net cost 1");
    }

    // No reduction: another [ADR-02 Searcher] already on the field → full cost 3 (5 → 2).
    #[test]
    fn no_reduction_when_another_in_play() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX2-046"])); // another ADR-02 already in play
        g.players[0].hand = vec!["EX2-046".into()];
        g.players[0].deck = vec!["X".into(), "Y".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        // cost 3, no reduction, from a starting 5.
        assert_eq!(
            e.committed().memory,
            2,
            "another ADR-02 in play → full cost 3"
        );
    }

    // [On Play] draws 1.
    #[test]
    fn on_play_draws() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX2-046".into()];
        g.players[0].deck = vec!["X".into(), "Y".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        // Played ADR-02 (leaves hand) then drew 1 → net hand count unchanged from the played card,
        // but the draw added one; simplest check: the drawn card is in hand.
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX2-046"))
        );
        assert_eq!(c.players[0].hand.len(), before - 1 + 1, "played 1, drew 1");
    }
}
