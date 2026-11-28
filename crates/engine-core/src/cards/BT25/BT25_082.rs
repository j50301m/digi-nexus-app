//! BT25-082 BlackGatomon（ブラックテイルモン） — Digimon / Purple·Black / Lv.4 / DP 6000 / play 6 / Champion / Virus /
//!   [Dark Animal]/[Iliad]/[TS].
//! Digivolve: Purple·Black Lv.3: Cost 3 (§4-24 dual colour = TWO single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Three Musketeers] in text or w/[TS]
//!   trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with
//!     [Three Musketeers] in its text from your hand without paying the cost.
//!   [All Turns] While you have a Tamer with [Three Musketeers] in its text, this Digimon may
//!     digivolve into a [Three Musketeers] trait Digimon card for a digivolution cost of 4,
//!     ignoring digivolution requirements.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] By placing 1 [Three Musketeers] trait card from your hand
//!     or trash as this Digimon's bottom digivolution card, ＜Draw 1＞.
//! (ja) 【登場時】【進化時】自分のテイマーが1体以下なら、自分の手札から、「三銃士」の記述がある
//!   テイマーカード1枚をコストを支払わず登場できる。【お互いのターン】「三銃士」の記述がある
//!   自分のテイマーがいる間、このデジモンは特徴「三銃士」を持つデジモンカードに進化条件を無視して
//!   進化コスト4で進化できる。
//!
//! References: Q6387, Q6388, Q6389, Q6390, Q6391, Q6392, §15-7, §3-4-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_082::PLACE_GATE;
use crate::decision::prompt::catalog::bt25_082::PLACE_PICK;
use crate::decision::prompt::catalog::bt25_082::PLAY_GATE;

/// A Tamer card with [Three Musketeers] in its text (the free-play target — TEXT mentions).
fn tamer_with_3m_text(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && crate::card_query::catalog::bt25_082::TEXT_THREEMUSKETEERS.matches(&d)
}

/// A [Three Musketeers] TRAIT Digimon card (the grant target — the TRAIT, not text mentions).
fn musketeer_trait_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt25_082::TRAIT_EXACT_1.matches(&d)
}

/// Grant condition: you control a face-up Tamer with [Three Musketeers] in its TEXT.
fn controls_3m_text_tamer(c: &PersistentCtx) -> bool {
    c.game.battle(c.controller).any(|i| {
        top_card_def(c.game, c.registry, i.iid()).is_some_and(|d| {
            d.is_tamer() && crate::card_query::catalog::bt25_082::TEXT_THREEMUSKETEERS.matches(&d)
        })
    })
}

/// `[On Play]`/`[When Digivolving]`: if you have 1 or fewer Tamers, you may play 1 [3M]-text
/// Tamer card from your hand for free.
fn gated_free_tamer_play(ctx: &ActivationCtx) -> RunResult {
    let tamer_count = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing); // "If you have 1 or fewer Tamers"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], tamer_with_3m_text, &PLAY_GATE)
}

/// Inherited `[When Attacking][OPT]`: by placing 1 [3M]-TRAIT card from hand or trash as the
/// CARRIER's bottom digivolution card, ＜Draw 1＞.
static INHERITED_PLACE_THEN_DRAW_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if let Event::Attacking { iid, .. } = ctx.event.clone()
            && ctx.self_iid.clone() != Some(iid)
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
            accept: |d| crate::card_query::catalog::bt25_082::TRAIT_EXACT_1.matches(&d),
            count: CostCardCount::Exact(1),
            pick: CostMixedCardPick::Together(&PLACE_PICK),
            host: CostPlacementHost::This,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT25-082",
    name: "ブラックテイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // §4-24 dual printed line: two single-colour OR lines (never &[Purple, Black]).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] — the [TS]-trait half.
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Three Musketeers] in text: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    // [All Turns] grant: may digivolve into a [3M]-TRAIT Digimon card for cost 4, ignoring
    // requirements, while a [3M]-TEXT Tamer is on your field (M2 predicate-target grant).
    digivolve_grants: &[DigivolveGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        into_name: "", // unused — the predicate identifies the target (M2)
        into_pred: Some(musketeer_trait_digimon),
        cost: 4,
        condition: controls_3m_text_tamer,
    }],
    effect_texts: &[
        EffectText {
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
                "[On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with [Three Musketeers] in its text from your hand without paying the cost.",
                "【登場時】【進化時】自分のテイマーが1体以下なら、自分の手札から、「三銃士」の記述があるテイマーカード1枚をコストを支払わず登場できる。",
                "【登場時】【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張有記載「三槍手」的馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张记述有“三枪手”的驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By placing 1 [Three Musketeers] trait card from your hand or trash as this Digimon's bottom digivolution card, ＜Draw 1＞.",
                "【アタック時】[ターン1回]自分の手札/トラッシュから、特徴「三銃士」を持つカード1枚をこのデジモンの進化元の下に置くことで、≪1ドロー≫。",
                "【攻擊時】［每回合1次］從我方手牌/廢卡區中，將1張擁有「三槍手」特徵的卡片放置在此數碼寶貝的進化元下面，《1抽》。",
                "【攻击时】[每回合1次]可从我方的手牌/废弃区中，将1张拥有“三枪手”特征的卡牌置于此数码宝贝的进化源最下方，并《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| gated_free_tamer_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| gated_free_tamer_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_PLACE_THEN_DRAW_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A REAL allowlisted [3M]-text Tamer number (Asuna Shiroki).
    static TAMER3M: CardDef = CardDef {
        number: "BT24-088",
        name: "城木明日奈",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PTAMER",
        name: "Plain Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.5 [3M]-TRAIT Digimon whose own printed line never accepts a Lv.4 source.
    static MUSK5: CardDef = CardDef {
        number: "T-MUSK5",
        name: "Musket5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6), // deliberately unsatisfiable from a Lv.4 — only the grant applies
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static MUSK_CARD: CardDef = CardDef {
        number: "T-MUSKC",
        name: "Musketcardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &TAMER3M,
            &PLAIN_TAMER,
            &MUSK5,
            &MUSK_CARD,
            &PLAIN,
        ])
    }

    fn drive(e: &mut Engine, mut r: StepResult) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    // [On Play] with ≤1 Tamers: the [3M]-text Tamer is played from the hand for free.
    #[test]
    fn on_play_plays_3m_tamer_free_at_one_or_fewer_tamers() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-082".into(), "BT24-088".into()];
        g.players[0].battle.push(inst(1, &["T-PTAMER"])); // exactly 1 Tamer → gate open
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "BT24-088")),
            "the [3M]-text Tamer entered"
        );
        assert_eq!(c.memory, 0, "6 − 6 play cost only — the Tamer was free");
    }

    // [When Digivolving] (effect index 1): digivolving into BlackGatomon also free-plays a
    // [3M]-text Tamer when ≤1 Tamers are out.
    #[test]
    fn when_digivolving_plays_3m_tamer_free() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PLAIN"])); // digivolve source (Purple Lv.3)
        g.players[0].hand = vec!["BT25-082".into(), "BT24-088".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "BT24-088")),
            "the [3M]-text Tamer entered"
        );
    }

    // With 2 Tamers already on the field the clause is gated off (no decision at all).
    #[test]
    fn two_tamers_gate_the_free_play_off() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-082".into(), "BT24-088".into()];
        g.players[0].battle.push(inst(1, &["T-PTAMER"]));
        g.players[0].battle.push(inst(2, &["T-PTAMER"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no gate offered with 2 Tamers");
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|h| h == "BT24-088"),
            "the Tamer stayed in hand"
        );
    }

    // The [All Turns] grant: with a [3M]-text Tamer on the field, this Digimon digivolves into a
    // [3M]-TRAIT Digimon card for cost 4, ignoring its (unsatisfiable) printed requirements.
    #[test]
    fn grant_digivolves_into_3m_trait_for_cost_4() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-082"]));
        g.players[0].battle.push(inst(2, &["BT24-088"])); // the [3M]-TEXT Tamer condition
        g.players[0].hand = vec!["T-MUSK5".into()];
        g.players[0].deck = vec!["T-PLAIN".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-MUSK5"),
            "digivolved via the grant"
        );
        assert_eq!(c.memory, 2, "paid the fixed grant cost 4 (6 − 4)");
    }

    // Without the [3M]-text Tamer the grant condition fails → the digivolve is illegal (no-op).
    #[test]
    fn grant_needs_the_3m_text_tamer() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-082"]));
        g.players[0].battle.push(inst(2, &["T-PTAMER"])); // a Tamer WITHOUT [3M] text
        g.players[0].hand = vec!["T-MUSK5".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT25-082"),
            "no legal line — the digivolve was refused"
        );
    }

    // Inherited [When Attacking][OPT]: place a [3M]-TRAIT card from the trash at the carrier's
    // stack BOTTOM, then draw 1.
    #[test]
    fn inherited_places_from_trash_and_draws() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-082", "T-MUSK5"])); // buried carrier
        g.players[0].trash = vec!["T-MUSKC".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g.players[1].security = vec!["T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-MUSKC"),
            "placed at the stack BOTTOM"
        );
        assert_eq!(c.players[0].hand.len(), 1, "＜Draw 1＞");
    }
}
