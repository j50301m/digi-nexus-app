//! ST23-07 Armalizamon（アルマリザモン） — Green Digimon, Lv.4, DP 6000, play cost 5, Champion,
//! [Reptile/Glowing Dawn/BEATBREAK], Data.
//! Digivolve: Green Lv.3: Cost 2  + Lv.3 w/[Glowing Dawn] trait: Cost 2

//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Glowing Dawn] trait: Cost 2
//!         [On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer
//!         card with the [Glowing Dawn] trait from your hand without paying the cost.
//! Inherited: ＜Piercing＞ (When this Digimon deletes your opponent's Digimon in battle while
//!            attacking, it checks security before the attack ends.)
//! Security: (none)
//! JA effect: 【登場時】【進化時】自分のテイマーが1体以下なら、自分の手札から、特徴
//!            「グローイングドーン」を持つテイマーカードを1枚をコストを支払わず登場できる。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st23_07::PLAY_TAMER_GATE;

/// "1 Tamer card with the [Glowing Dawn] trait" — the free-play hand filter.
fn gd_tamer_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && glowing_dawn(&d, &crate::card_query::catalog::st23_07::TRAIT_EXACT_1)
}

fn recruit_gd_tamer(ctx: &ActivationCtx) -> RunResult {
    // "If you have 1 or fewer Tamers" — battle-area instances whose TOP card is a Tamer.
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
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], gd_tamer_card, &PLAY_TAMER_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "ST23-07",
    name: "アルマリザモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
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
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &["グローイングドーン"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::REPTILE,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with the [Glowing Dawn] trait from your hand without paying the cost.",
            "【登場時】【進化時】自分のテイマーが1体以下なら、自分の手札から、特徴「グローイングドーン」を持つテイマーカード1枚をコストを支払わず登場できる。",
            "【登場時】【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張擁有「灼熱黎明」特徵的馴獸師卡不需耗費消耗值即可登場。",
            "【登场时】【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张拥有“光辉黎明”特征的驯兽师卡牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| recruit_gd_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| recruit_gd_tamer(ctx),
            },
        ),
    ],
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

    // A trait-less Tamer: counts toward "1 or fewer Tamers" but is not a free-play candidate.
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Plaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        let st23_13 = crate::cards::card("ST23-13").expect("ST23-13 authored in this set");
        Registry::new(vec![&CARD, st23_13, &PLAIN_TAMER])
    }

    // Boundary "1 or fewer": with EXACTLY one Tamer in play, the gate passes and the real
    // ST23-13 (a [Glowing Dawn] Tamer) is played from the hand for free.
    #[test]
    fn on_play_with_one_tamer_plays_gd_tamer_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(5, &["T-PT"])); // exactly 1 Tamer
        g.players[0].hand = vec!["ST23-07".into(), "ST23-13".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(PLAY_TAMER_GATE.text().clone())
        );
        // The mandatory pick (one candidate, still confirmed —). The free-played
        // ST23-13's own [On Play] then auto-resolves: the deck is empty (nothing to place)
        // and the opponent has no Digimon (no memory gain).
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST23-13")),
            "the [Glowing Dawn] Tamer entered play"
        );
        assert_eq!(c.memory, 10 - 5, "only Armalizamon's own cost was paid");
        assert!(c.players[0].hand.is_empty());
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same recruit body on the
    // digivolve trigger (a plain Green Lv.3 base matches only the printed colour line).
    #[test]
    fn when_digivolving_with_one_tamer_plays_gd_tamer_free() {
        static G3: CardDef = CardDef {
            number: "T-G3",
            name: "Green3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let st23_13 = crate::cards::card("ST23-13").expect("ST23-13 authored in this set");
        let reg = Registry::new(vec![&CARD, st23_13, &PLAIN_TAMER, &G3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-G3"])); // the digivolve base
        g.players[0].battle.push(inst(5, &["T-PT"])); // exactly 1 Tamer
        g.players[0].hand = vec!["ST23-07".into(), "ST23-13".into()];
        // Exactly one deck card: the §8-1-3 draw empties it, so the free-played ST23-13's own
        // [On Play] has nothing to place and resolves without a question.
        g.players[0].deck = vec!["T-G3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the sole [Glowing Dawn] Tamer in hand
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST23-13")),
            "the [Glowing Dawn] Tamer entered play"
        );
        assert_eq!(
            c.memory,
            10 - 2,
            "only the printed Green Lv.3 line cost 2 was paid"
        );
    }

    // Boundary "1 or fewer": two Tamers in play → the whole box is skipped (no decision).
    #[test]
    fn on_play_with_two_tamers_skips() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(5, &["T-PT"]));
        g.players[0].battle.push(inst(6, &["T-PT"]));
        g.players[0].hand = vec!["ST23-07".into(), "ST23-13".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "two Tamers → no question"
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 5);
        assert_eq!(c.players[0].hand, vec!["ST23-13".to_string()], "untouched");
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
