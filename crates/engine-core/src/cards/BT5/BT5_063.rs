//! BT5-063 Kurisarimon（クリサリモン） — Black Digimon, Lv.4, DP 4000, play cost 5, Champion, [Unidentified],
//! Unknown.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [When Digivolving] If you don't have an [Arata Sanada] card in play, you may play one
//!         from your hand without paying its memory cost.
//! Inherited: [Your Turn] All of your other Digimon with the same name as this Digimon gain ＜Rush＞.
//!            (This Digimon can attack the turn it comes into play.)
//! Security: (none)
//!
//! Q&A references: Q1338, Q3237.

use crate::card_query::catalog::bt5_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_063::PLAY_ARATA_GATE;

fn is_arata(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_ARATA_SANADA)
}

// "you have an [Arata Sanada] card in play" — a battle-area card (Tamer) named Arata Sanada on the
// controller's side.
fn controls_arata(ctx: &Ctx) -> bool {
    ctx.game
        .battle(ctx.controller)
        .any(|inst| top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| is_arata(&d)))
}

fn when_digivolving_play_arata(ctx: &ActivationCtx) -> RunResult {
    if controls_arata(ctx) {
        return Ok(Outcome::Nothing); // "If you DON'T have an [Arata Sanada] in play"
    }
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |card| (is_arata)(&card),
        &PLAY_ARATA_GATE,
    )
}
pub static CARD: CardDef = CardDef {
    number: "BT5-063",
    name: "クリサリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourOtherSameName,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Rush)],
        },
    }],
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
            "[When Digivolving] If you don't have an [Arata Sanada] card in play, you may play one from your hand without paying its memory cost.",
            "【進化時】自分の「真田アラタ」がいないとき、自分の手札から、「真田アラタ」1枚をコストを支払わずに登場できる。",
            "【進化時】場上沒有我方的「真田新」時，從我方手牌中，1張「真田新」不需耗費消耗值即可登場。",
            "【进化时】当我方的场上没有“真田新”存在时，可以从我方的手牌中不支付费用登场1张“真田新”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_play_arata(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ARATA: CardDef = CardDef {
        number: "T-ARATA",
        name: "真田アラタ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Black Lv.3 source to digivolve into Kurisarimon.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.5 whose NAME is [Kurisarimon] — stands on top of the buried BT5-063 so the carrier
    // Digimon is itself named [Kurisarimon] (Q3237: the grant references the HOST's name).
    static KURI_TOP: CardDef = CardDef {
        number: "T-KTOP",
        name: "クリサリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with no [Arata Sanada] in play: may play one from hand for free.
    #[test]
    fn plays_arata_from_hand_when_none_in_play() {
        let reg = Registry::new(vec![&CARD, &ARATA, &SRC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-SRC"])); // the digivolve source
        g.players[0].hand = vec!["BT5-063".into(), "T-ARATA".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the free Arata play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Arata in hand
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ARATA")),
            "[Arata Sanada] was played from hand"
        );
    }

    // [When Digivolving] with an [Arata Sanada] already in play: the clause is skipped entirely
    // (no prompt), so the Arata in hand stays.
    #[test]
    fn no_play_when_arata_already_in_play() {
        let reg = Registry::new(vec![&CARD, &ARATA, &SRC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-SRC"]));
        g.players[0].battle.push(stack_of(2, &["T-ARATA"])); // an Arata already in play
        g.players[0].hand = vec!["BT5-063".into(), "T-ARATA".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        // No prompt: the gate ("you don't have an Arata") fails, so the digivolve resolves directly.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ARATA".to_string()),
            "the hand Arata stayed"
        );
    }

    // Inherited [Your Turn], Q3237: the grant references the name of the Digimon CARRYING this card
    // in its digivolution cards, so your other Digimon with THAT name gain ＜Rush＞.
    //
    // Q3237: Rush uses the carrier's current name. The [Sourcemon] case grants nothing.
    #[test]
    fn same_name_inherited_rush() {
        let reg = Registry::new(vec![&CARD, &SRC, &KURI_TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        // Two Kurisarimon-topped stacks (the grant's recipients).
        g.players[0].battle.push(stack_of(1, &["T-SRC", "BT5-063"]));
        g.players[0].battle.push(stack_of(2, &["T-SRC", "BT5-063"]));
        // The carrier: BT5-063 buried under a [Kurisarimon]-named top, so "the same name as this
        // Digimon" IS [Kurisarimon] and its inherited box grants to iids 1 and 2.
        g.players[0]
            .battle
            .push(stack_of(3, &["BT5-063", "T-KTOP"]));
        // A second carrier whose host is [Sourcemon]: Q3237 says its grant references [Sourcemon],
        // which nobody on this board has, so it contributes nothing.
        g.players[0].battle.push(stack_of(4, &["BT5-063", "T-SRC"]));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Rush, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "Kurisarimon #1 has ＜Rush＞"
        );
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 2, Property::Rush, true);
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Rush),
            "Kurisarimon #2 has ＜Rush＞"
        );
        // The [Kurisarimon]-named carrier is excluded from its OWN grant (§1 "other") — and iid 4's
        // grant references [Sourcemon], so nothing reaches it either.
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Rush),
            "\"other\" excludes the carrier from its own grant"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 4, Property::Rush),
            "the [Sourcemon]-hosted grant references [Sourcemon], which nobody here is"
        );
    }
}
