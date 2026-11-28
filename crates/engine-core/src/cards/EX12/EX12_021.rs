//! EX12-021 Gabumon（ガブモン） — Digimon / Blue / Lv.3 / DP 2000 / play 3 / Rookie / Data / [Reptile]/[VB].
//! Digivolve: Blue Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] [Tsunomon]/Lv.2 w/[VB] trait: Cost 0.
//! [Effect]
//!   [Start of Your Main Phase] By trashing 1 card with [Garurumon] in its name or the [VB]
//!     trait from your hand, ＜Draw 1＞ and gain 1 memory.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.
//! [Security] (none)

use crate::card_query::catalog::ex12_021 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_021::TRASH_GATE;
use crate::decision::prompt::catalog::ex12_021::TRASH_PICK;

/// "1 card with [Garurumon] in its name or the [VB] trait" (name-contains OR trait).
fn garurumon_name_or_vb(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_GARURUMON.matches(&d)
        || crate::card_query::catalog::ex12_021::TRAIT_EXACT_1.matches(&d)
}

/// `[Start of Your Main Phase]`: by trashing 1 matching hand card, ＜Draw 1＞ + 1 memory.
const START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Start of YOUR Main Phase]
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, d| garurumon_name_or_vb(d),
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![
                Op::Draw { player: p, n: 1 },
                Op::GainMemory {
                    player: p,
                    delta: 1,
                },
            ]))
        }),
    }),
};

/// Inherited `[When Attacking][Once Per Turn]`: if ≤7 hand cards, ＜Draw 1＞ (mandatory).
fn inherited_attack_draw(ctx: &Ctx) -> RunResult {
    let hand_ok = ctx.game.hand_len(ctx.controller) <= 7;
    if !hand_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-021",
    name: "ガブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // SDC: bare-bracket [Tsunomon] (§2-3-1-2 exact, alias-aware) …
        DigivolveReq {
            name_exact: Some("ツノモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // … OR a Lv.2 with the [VB] trait (no colour gate).
        DigivolveReq {
            level: Some(2),
            traits: &["VB"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::VB],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.",
                "【アタック時】[ターン1回]自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 card with [Garurumon] in its name or the [VB] trait from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、名称に「ガルルモン」を含むか特徴「VB」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張名稱包含「加魯魯獸」或擁有「VB」特徵的卡片，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张名称中包含“加鲁鲁兽”或拥有“VB”特征的卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Name-CONTAINS "Garurumon" (not an exact match) — the §2-3-1-3 half of the filter.
    static BGAR: CardDef = CardDef {
        number: "T-BGAR",
        name: "Blackガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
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

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [Start of Your Main Phase]: trash the name-contains match → draw 1 + memory +1.
    #[test]
    fn start_main_trashes_garurumon_name_draws_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BGAR, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-021"]));
        g.players[0].hand = vec!["T-BGAR".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The pick: BlackGarurumon is the sole candidate ("Fillmon" matches neither half).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BGAR"),
            "name-contains match trashed"
        );
        assert_eq!(c.players[0].hand.len(), 2, "2 − 1 trashed + 1 drawn");
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-BGAR"),
            "the match left the hand"
        );
        assert_eq!(crate::memory_from(c, 0), 5 + 1, "gained 1 memory");
    }

    // Declining the §15-7 by-cost: nothing happens (no trash, no draw, no memory).
    #[test]
    fn declined_gate_is_all_or_nothing() {
        let reg = Registry::new(vec![&CARD, &BGAR, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-021"]));
        g.players[0].hand = vec!["T-BGAR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "hand untouched");
        assert!(c.players[0].trash.is_empty(), "nothing trashed");
        assert_eq!(crate::memory_from(c, 0), 5, "no memory gained");
    }

    // With only non-matching cards in hand the by-cost is unpayable — silently skipped.
    #[test]
    fn no_matching_hand_card_skips_silently() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-021"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "no offer, hand untouched");
        assert_eq!(crate::memory_from(c, 0), 5, "no memory gained");
    }

    // Box coverage: inherited [When Attacking][Once Per Turn] (effect[1]) — attacking
    // with hand ≤ 7 draws 1.
    #[test]
    fn inherited_draws_on_attack_with_small_hand() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX12-021", "T-FILL"])); // buried → inherited box live
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the inherited ＜Draw 1＞ added a card to hand"
        );
    }
}
