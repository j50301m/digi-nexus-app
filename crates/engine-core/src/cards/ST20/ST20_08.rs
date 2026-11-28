//! ST20-08 Kabuterimon（カブテリモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion,
//! [Insectoid/ADVENTURE], Vaccine.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[ADVENTURE] trait: Cost 2
//!         [When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with the
//!         [ADVENTURE] trait from your hand without paying the cost.
//! Inherited: ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in
//!         battle, it checks security before the attack ends.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st20_08::PLAY_TAMER_GATE;

/// "1 Tamer card with the [ADVENTURE] trait" — the free-play hand filter.
fn adventure_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && crate::card_query::catalog::st20_08::TRAIT_EXACT_1.matches(&d)
}

fn when_digivolving_recruit_tamer(ctx: &ActivationCtx) -> RunResult {
    // "If you have 1 or fewer Tamers" — battle-area instances whose TOP card is a Tamer,
    // counted at effect time (§15-8-3-7 the post-digivolve board state).
    let tamer_count = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    // Shared gated free-play: labeled yes/no, then a mandatory card pick; no candidate → skip.
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], adventure_tamer, &PLAY_TAMER_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "ST20-08",
    name: "カブテリモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Green],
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
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::ADVENTURE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with the [ADVENTURE] trait from your hand without paying the cost.",
            "【進化時】自分のテイマーが1体以下なら、自分の手札から、特徴に「アドベンチャー」を持つテイマーカード1枚をコストを支払わずに登場できる。",
            "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張擁有「大冒險」特徵的馴獸師卡不需耗費消耗值即可登場。",
            "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张拥有“大冒险”特征的驯兽师卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_recruit_tamer(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 with the [ADVENTURE] trait — Kabuterimon's digivolve source.
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "AdvRookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // Plain Tamers for the "1 or fewer Tamers" gate count (the count is trait-agnostic).
    static TAMER_A: CardDef = CardDef {
        number: "T-TMA",
        name: "TamerA",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TAMER_B: CardDef = CardDef {
        number: "T-TMB",
        name: "TamerB",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A hand Tamer WITHOUT the [ADVENTURE] trait — must not be offered by the free-play pick.
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PLTM",
        name: "PlainTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ST20-12 (Sora & Kari, an [ADVENTURE] Tamer) is authored in parallel within this same
    // Batch — referenced by number; the build.rs registry resolves it at compile time.
    fn registry() -> Registry {
        let st20_12 = crate::cards::card("ST20-12").expect("ST20-12 authored in this set");
        Registry::new(vec![
            &CARD,
            &SRC3,
            &TAMER_A,
            &TAMER_B,
            &PLAIN_TAMER,
            &FILLER,
            st20_12,
        ])
    }

    // [When Digivolving] with exactly 1 Tamer ("1 or fewer" boundary): opting in plays the
    // [ADVENTURE] Tamer from hand for FREE (only the digivolve cost 2 is paid); the trait-less
    // Tamer in hand is never offered and stays put.
    #[test]
    fn digivolving_with_one_tamer_plays_adventure_tamer_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50; // the free-played Tamer gets a fresh iid
        g.players[0].battle.push(stack_of(1, &["T-SRC3"]));
        g.players[0].battle.push(stack_of(5, &["T-TMA"])); // exactly 1 Tamer → gate passes
        g.players[0].hand = vec!["ST20-08".into(), "ST20-12".into(), "T-PLTM".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().unwrap().prompt.intent,
            PickIntent::DigivolveCost
        );
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseMode { labels, .. }
                if labels.len() == 2 && labels[0].en.contains("[ADVENTURE]")));
        r = e.answer_choice(Answer::Number(0)); // Choose the printed ADVENTURE condition.
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the free play
                // candidate list = [ADVENTURE] Tamers only ⇒ index 0 is ST20-12
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST20-12")),
            "the [ADVENTURE] Tamer was played to the battle area"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "ST20-12"),
            "the played Tamer left the hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLTM"),
            "the trait-less Tamer was not a candidate and stayed in hand"
        );
        assert_eq!(
            c.memory, 3,
            "only the digivolve cost 2 was paid — the Tamer was free"
        );
    }

    // With 2 Tamers already in play the box does not fire at all: the digivolve resolves with
    // no decision and the hand Tamer stays.
    #[test]
    fn two_tamers_skip_the_box() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-SRC3"]));
        g.players[0].battle.push(stack_of(5, &["T-TMA"]));
        g.players[0].battle.push(stack_of(6, &["T-TMB"])); // 2 Tamers → gate fails
        g.players[0].hand = vec!["ST20-08".into(), "ST20-12".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.intent,
            PickIntent::DigivolveCost
        );
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseMode { labels, .. } if labels.len() == 2));
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::Idle,
            "the When Digivolving box skipped"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "ST20-12"),
            "the hand Tamer was not played"
        );
        assert_eq!(c.memory, 3, "only the digivolve cost 2 was paid");
    }

    // Inherited ＜Piercing＞: granted while Kabuterimon is a digivolution card under a top;
    // NOT printed on the top card itself.
    #[test]
    fn inherited_piercing_only_as_digivolution_card() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(stack_of(1, &["ST20-08", "T-SRC3"])); // Kabuterimon under a top
        g.players[0].battle.push(stack_of(2, &["ST20-08"])); // Kabuterimon as the top
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
        assert!(!crate::has_keyword(&g, &reg, 2, Property::Piercing));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
