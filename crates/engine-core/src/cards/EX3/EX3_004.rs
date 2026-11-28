//! EX3-004 Veemon（ブイモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Rookie / Free / [Mini Dragon].
//! Digivolve: Red/Purple Lv.2: Cost 0 (§4-24 two single-colour OR lines).
//! [Effect]
//!   [On Play] By trashing 1 card with [Imperialdramon] in its name or [Free] in its traits in your
//!     hand, ＜Draw 2＞. (Draw 2 cards from your deck.)
//! [Inherited]
//!   [Your Turn] While you have a purple Digimon in play, this Digimon gets +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::ex3_004 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_004::PAY_GATE;
use crate::decision::prompt::catalog::ex3_004::TRASH_PICK;

/// The §15-7 cost card: name contains "Imperialdramon" OR attribute is `Free` ([Free] is an attribute,
/// a trait via the attribute cell, §2-3-2 — EX1-019 convention).
fn imperialdramon_or_free(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_1.matches(&d)
        || crate::card_query::catalog::ex3_004::TRAIT_EXACT_1.matches(&d)
}

const ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| imperialdramon_or_free(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

/// Inherited `[Your Turn]`: while you have any purple field Digimon, the host gets +2000 DP.
fn purple_in_play_dp2000_condition(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.is_digimon() && d.has_color(Color::Purple))
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX3-004",
    name: "ブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON],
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
            "[On Play] By trashing 1 card with [Imperialdramon] in its name or [Free] in its traits in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【登場時】自分の手札から、名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【登場時】從我方手牌中，廢除1張名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的卡片，並《2抽》（從我方的卡組中抽取2張卡片）。",
            "【登场时】可从我方的手牌中，丢弃1张名称中包含“帝皇龙甲兽”或拥有“自由”特征的卡牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: purple_in_play_dp2000_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Free]-attribute hand card (a valid §15-7 cost).
    static FREEMON: CardDef = CardDef {
        number: "T-FREE",
        name: "Freemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Free,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A non-qualifying hand card (Data, no Imperialdramon name).
    static DATAMON: CardDef = CardDef {
        number: "T-DATA",
        name: "ナノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Data,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: pay by trashing a [Free] card → ＜Draw 2＞ (net hand: -Veemon, -cost card, +2 drawn).
    #[test]
    fn on_play_trash_free_card_draws_two() {
        let reg = Registry::new(vec![&CARD, &FREEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-004".into(), "T-FREE".into()];
        g.players[0].deck = vec!["T-FREE".into(), "T-FREE".into(), "T-FREE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FREE".to_string()),
            "the cost card was trashed"
        );
        // Hand: started 2, played Veemon (-1), trashed cost (-1), drew 2 (+2) → 2.
        assert_eq!(c.players[0].hand.len(), 2, "＜Draw 2＞ happened");
        assert_eq!(c.players[0].deck.len(), 1, "2 cards drawn from the deck");
    }

    // [On Play]: no qualifying card → the gate is never offered, no draw.
    #[test]
    fn on_play_no_qualifying_card_no_draw() {
        let reg = Registry::new(vec![&CARD, &DATAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-004".into(), "T-DATA".into()];
        g.players[0].deck = vec!["T-DATA".into(); 3];
        let mut saw_gate = false;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(!saw_gate, "no [Imperialdramon]/[Free] card → no §15-7 gate");
        assert_eq!(e.committed().players[0].deck.len(), 3, "no draw");
    }

    // Inherited [Your Turn]: with a purple Digimon in play, the host (carrying Veemon) gets +2000 DP.
    #[test]
    fn inherited_plus_2000_while_purple_in_play() {
        let reg = Registry::new(vec![&CARD, &PURPLE]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // Host = a purple Digimon over an EX3-004 digivolution card (carries the inherited box).
        g.players[0].battle.push(inst(1, &["EX3-004", "T-PUR"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "5000 host + 2000 (a purple Digimon — itself — is in play)"
        );
        // Opponent's turn → the [Your Turn] persistent is off.
        let mut g2 = g.clone();
        g2.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g2, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g2, &reg, 1),
            5000,
            "[Your Turn] gate off on the opponent's turn"
        );
    }

    // Inherited negative: the box is LIVE (EX3-004 buried under a red host) but no purple Digimon is
    // in play → no bonus.
    #[test]
    fn inherited_no_bonus_without_purple() {
        let reg = Registry::new(vec![&CARD, &FREEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // Host = a RED Digimon (T-FREE, DP 2000) over an EX3-004 digivolution card; no purple anywhere.
        g.players[0].battle.push(inst(1, &["EX3-004", "T-FREE"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "no purple Digimon → no +2000"
        );
    }

    // Regression: "a purple Digimon in play" is the Digimon's CURRENT colour. A
    // printed-red Digimon an effect made purple (§2-2 gained colour, Q1728) IS purple → +2000.
    // (The printed read answered "red" and withheld it.)
    #[test]
    fn inherited_plus_2000_with_a_digimon_that_is_purple_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &FREEMON, &DATAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-004", "T-FREE"]));
        let mut other = inst(2, &["T-DATA"]); // printed RED
        other.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Purple),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(other);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000, "2000 + 2000");
    }
}
