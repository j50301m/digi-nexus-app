//! BT8-079 SkullSatamon（スカルサタモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Undead], Virus.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: [When Digivolving] Trash the top 2 cards of your deck. Then, return 1 card with
//!         [Demon Lord] in its traits from your trash to your hand.
//! Inherited: [Your Turn][Once Per Turn] When a card is trashed from your deck, gain 1 memory.
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]` = the shared `trash_top_then_return_from_trash(n=2, accept)`
//!   helper: emit `Op::TrashTopDeck { n: 2 }`, then a MANDATORY "return 1" pick of a trash card whose
//!   EFFECTIVE traits contain [Demon Lord] (the mill is step 1 and the pick reads the trash it
//!   produced, so the 2 milled cards are candidates too). Forced when exactly one matches;
//!   auto-noop with none. (Note: the deck-mill from THIS
//!   box can itself trigger the inherited deck-trash reactor of an under-card Soulmon/SkullSatamon —
//!   handled by the engine's `WhenTrashedFromDeck` dispatch.)
//! - effect[1] INHERITED `[Your Turn][Once Per Turn]` deck-trash → +1 memory (the BT8-074 Soulmon
//!   idiom: `When::WhenTrashedFromDeck` + `ActiveAt::Inherited`, OPT, your-turn gated). Q1760: a
//!   reveal-then-trash-the-rest is NOT "trashed from your deck", so only a genuine deck mill fires it.

use crate::cards::prelude::*;

/// "1 card with [Demon Lord] in its traits" — the return predicate (rule-trait view, A7-aware).
fn demon_lord(def: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt8_079::TRAIT_EXACT_1.matches(&def)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    trash_top_then_return_from_trash(ctx, 2, demon_lord)
}

fn deck_trash_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-079",
    name: "スカルサタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::UNDEAD],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] Trash the top 2 cards of your deck. Then, return 1 card with [Demon Lord] in its traits from your trash to your hand.",
                "【進化時】自分のデッキの上から2枚破棄する。その後、自分のトラッシュから、特徴に「魔王型」を持つカード1枚を手札に戻す。",
                "【進化時】從我方卡組最上面廢除2張卡片。之後，從我方廢卡區中，將1張擁有「魔王型」特徵的卡片放回手牌。",
                "【进化时】丢弃我方卡组最上方的2张卡牌。此后，从我方的废弃区中，将1张拥有“魔王型”特征的卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When a card is trashed from your deck, gain 1 memory.",
                "【自分のターン】[ターンに1回]自分のデッキが破棄されたとき、メモリー+1。",
                "【我方回合】［每回合1次］我方卡組被廢除時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的卡组被丢弃时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| deck_trash_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE4: CardDef = CardDef {
        number: "T-BASE4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Demon Lord]-trait card sitting in the trash to return.
    static DEMON: CardDef = CardDef {
        number: "T-DEMON",
        name: "Demonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DEMON_LORD],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: mill top 2, then return a [Demon Lord] card from trash (the only match,
    // forced).
    #[test]
    fn digivolving_mills_two_and_returns_demon_lord() {
        let reg = Registry::new(vec![&CARD, &BASE4, &DEMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE4"])); // Lv.4 purple source
        g.players[0].hand = vec!["BT8-079".into()];
        // trash: a Demon Lord (the target) + a plain card (not a candidate).
        g.players[0].trash = vec!["T-PLAIN".into(), "T-DEMON".into()];
        // deck: 1 for §8-1-3 draw + 2 to mill (none are Demon Lord).
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-DEMON").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DEMON"),
            "Demon Lord returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-DEMON"),
            "left the trash"
        );
        // 2 cards were milled from the deck (deck had 3, minus 1 §8-1-3 draw, minus 2 mill = 0).
        assert_eq!(c.players[0].deck.len(), 0);
    }

    // Inherited deck-trash: while SkullSatamon is a digivolution card, a mill on your turn → +1 memory.
    #[test]
    fn inherited_deck_trash_gains_memory() {
        fn mill_two(ctx: &Ctx) -> RunResult {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashTopDeck {
                    player: ctx.controller,
                    n: 2,
                },
            ]))
        }
        static MILLER: CardDef = CardDef {
            number: "T-MILLER",
            name: "Miller",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| mill_two(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        static TOP6: CardDef = CardDef {
            number: "T-TOP6",
            name: "Top6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MILLER, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["BT8-079", "T-TOP6"])); // SkullSatamon under a Lv.6 top
        g.players[0].battle.push(inst(2, &["T-MILLER"]));
        g.players[0].deck = vec!["D0".into(), "D1".into(), "D2".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "OPT inherited deck-trash → +1 memory (once)"
        );
    }
}
