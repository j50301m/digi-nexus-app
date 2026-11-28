//! EX2-053 ADR-08 Optimizer（ADR-08=オプティマイザー） — Digimon / White / Level none / DP 9000 / play 10.
//! Traits: [D-Reaper] / [Mothership Agent].
//! [Effect]
//!   [On Play][When Attacking][Once Per Turn] If one of your [Mother D-Reaper]s has 5 or more
//!     digivolution cards, reveal the top 3 cards of your deck. You may play 1 card with [D-Reaper]
//!     in its traits and a play cost of 10 or less among them without paying its memory cost. Place
//!     the remaining cards at the top of your deck in any order.
//! [Inherited] (none) · [Security] (none)
//!
//! - Then reveal 3 and OPTIONALLY play 1 [D-Reaper]-trait card with play cost ≤10 for free
//!   from the public reveal batch; rest to deck top.
//!
//! References: §15-14-1.

use crate::card_query::catalog::ex2_053 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_053::PLAY_PICK;

fn accept_dreaper_le10(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex2_053::TRAIT_EXACT_1.matches(&d) && d.is_play_cost_at_most(10)
}

/// Whether the controller has any battle-area [Mother D-Reaper] with ≥5 digivolution cards.
fn mother_with_min_under(ctx: &Ctx, min: usize) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        let is_mother = top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1));
        is_mother && digivolution_card_count(ctx.game, i.iid()) >= min
    })
}

fn run(ctx: &Ctx) -> RunResult {
    if !mother_with_min_under(ctx, 5) {
        return Ok(Outcome::Nothing); // condition unmet → no reveal, OPT not spent
    }
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckTop,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let selected = ctx.for_play(
                ctx.controller,
                CardZone::Deck,
                pick_cards_from_revealed_where(ctx, &reveal, accept_dreaper_le10, 0, 1, &PLAY_PICK),
            )?;
            let Some(offset) = selected.first().copied() else {
                return Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
                    batch,
                    to_top_offsets: (0..3).map(DeckOffset).collect(),
                }]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                }],
                move |_, _| {
                    Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
                        batch,
                        to_top_offsets: (0..3).map(DeckOffset).collect(),
                    }]))
                },
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-053",
    name: "ADR-08=オプティマイザー",
    card_type: CardType::Digimon,
    form: Form::DReaper,
    colors: &[Color::White],
    level: CardNumber::ABSENT,
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(10),
    traits: &[crate::TypeTrait::MOTHERSHIP_AGENT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Attacking][Once Per Turn]",
            "【登場時】【アタック時】［ターンに1回］",
            "【登場時】【攻擊時】［每回合1次］",
            "【登场时】【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[On Play][When Attacking][Once Per Turn] If one of your [Mother D-Reaper]s has 5 or more digivolution cards, reveal the top 3 cards of your deck. You may play 1 card with [D-Reaper] in its traits and a play cost of 10 or less among them without paying its memory cost. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】【アタック時】［ターンに1回］自分の「マザー デ・リーパー」の進化元が5枚以上あるとき、自分のデッキの上から3枚オープンする。その中の特徴に「デ・リーパー」を持つ登場コスト10以下のカード1枚を、コストを支払わずに登場できる。残ったカードは好きな順番でデッキの上に戻す。",
            "【登場時】【攻擊時】［每回合1次］我方的「母型數碼死神」的進化元有5張以上時，從我方卡組最上面翻開3張卡片。其中1張擁有「數碼死神」特徵登場消耗值10以下的卡片不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組上面。",
            "【登场时】【攻击时】[每回合1次]当我方的“母型数码死神”持有5张或更多进化源时，翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“数码死神”特征且登场费用不高于10的卡牌。剩余的卡牌可自选顺序放回到卡组最上方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayedOrAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| run(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MOTHER: CardDef = CardDef {
        number: "EX2-007",
        name: "マザー デ・リーパー",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        dp: CardNumber::new(15000),
        traits: &[],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };
    static DREAPER5: CardDef = CardDef {
        number: "T-DR5",
        name: "Dreapermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // On Play with a Mother that has ≥5 under-cards: reveal 3, play the [D-Reaper] card for free.
    #[test]
    fn on_play_plays_dreaper_free_when_mother_has_5() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &DREAPER5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // Mother D-Reaper with 5 digivolution cards (top + 5 under = stack len 6).
        g.players[0].battle.push(inst(
            1,
            &[
                "ADR-02=サーチャー",
                "ADR-02=サーチャー",
                "ADR-02=サーチャー",
                "ADR-02=サーチャー",
                "ADR-02=サーチャー",
                "EX2-007",
            ],
        ));
        g.players[0].hand = vec!["EX2-053".into()];
        // top-3: DREAPER5 (o0), FILLER, FILLER.
        g.players[0].deck = vec![
            "EX2-007".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-DR5".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play the D-Reaper
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DR5")),
            "the [D-Reaper] card was played for free"
        );
        assert_eq!(
            c.players[0].deck,
            vec![
                "EX2-007".to_string(),
                "T-FILL".to_string(),
                "T-FILL".to_string()
            ],
            "remaining revealed cards return above the unrevealed deck"
        );
        // Only ADR-08 Optimizer's own play cost (10) left memory; the revealed DREAPER5 (cost 5) was
        // played WITHOUT paying its memory cost. A charged free-play would read 5 − 10 − 5 = −10.
        assert_eq!(c.memory, 5 - 10, "the played [D-Reaper] card cost 0 memory");
        assert!(
            !e.events().iter().any(|event| matches!(event,
                ClientEvent::Moved { to: Zone::Hand, cards, .. }
                    if cards.iter().any(|card| card.as_deref() == Some("T-DR5"))
            )),
            "the selected card played directly from the public reveal"
        );
    }

    // On Play with a Mother that has <5 under-cards: nothing happens (no reveal).
    #[test]
    fn no_effect_when_mother_under_5() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &DREAPER5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["ADR-02=サーチャー", "EX2-007"])); // only 1 under-card
        g.players[0].hand = vec!["EX2-053".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-DR5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DR5")),
            "no reveal/play when the Mother has <5 digivolution cards"
        );
        assert_eq!(c.players[0].deck.len(), 3, "deck untouched");
    }
}
