//! BT18-094 Koichi Kimura（木村輝一） — Tamer / Purple·Yellow / play cost 4.
//! Effect: [Security] Play this card without paying the cost.
//!         [Start of Your Main Phase] By trashing 1 card with the [Hybrid] or [Ten Warriors] trait in
//!           your hand, gain 1 memory.
//! Inherited: [When Attacking] [Once Per Turn] You may return 1 card with the [Hybrid] or [Ten
//!            Warriors] trait from your trash to the hand.
//! Security: (none — printed [Security] is in the Effect box above)
//! Q&A: (none). (Q6670 — a Tamer's inherited effects DO apply while it is a digivolution card.)
//!
//! - effect[0] `[Start of Your Main Phase]` (`When::StartOf(Phase::Main)`): a §15-7 "By trashing 1
//!   [Hybrid]/[Ten Warriors] card in your hand" cost (`Op::TrashFromHand`, an optional "by"; unpayable
//!   with no eligible card) → gain 1 memory.
//! - effect[1] `[Security]`: play this card for free (`Op::PlayThisSecurityCard`).
//! - inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Inherited`): while
//!   Koichi is a digivolution card under the attacking carrier, you MAY return 1 [Hybrid]/[Ten
//!   Warriors] card from your trash to the hand (a labeled yes/no gate then a pick → `Op::MoveToHand
//!   { Trash }`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_094::RETURN_GATE;
use crate::decision::prompt::catalog::bt18_094::RETURN_PICK;
use crate::decision::prompt::catalog::bt18_094::TRASH_GATE;
use crate::decision::prompt::catalog::bt18_094::TRASH_PICK;

/// "the [Hybrid] or [Ten Warriors] trait" — either trait ([Hybrid] derived from `Form::Hybrid`).
fn hybrid_or_ten_warriors(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt18_094::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt18_094::TRAIT_EXACT_2.matches(&d)
}

/// effect[0] `[Start of Your Main Phase]`: trash 1 [Hybrid]/[Ten Warriors] card → gain 1 memory.
const START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| hybrid_or_ten_warriors(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: p,
            delta: 1,
        }]))
    }),
});

/// inherited `[When Attacking][Once Per Turn]`: you MAY return 1 [Hybrid]/[Ten Warriors] card from
/// your trash to the hand.
fn inherited_when_attacking(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(hybrid_or_ten_warriors))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(trash_idx, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![trash_idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-094",
    name: "木村輝一",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Yellow],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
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
                "[Start of Your Main Phase] By trashing 1 card with the [Hybrid] or [Ten Warriors] trait in your hand, gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「ハイブリッド体」/「十闘士」を持つカード1枚を破棄することで、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張擁有「混合體」/「十鬥士」特徵的卡片，記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“混合体”/“十斗士”特征的卡牌，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may return 1 card with the [Hybrid] or [Ten Warriors] trait from your trash to the hand.",
                "【アタック時】[ターンに1回]自分のトラッシュから、特徴に「ハイブリッド体」/「十闘士」を持つカード1枚を手札に戻せる。",
                "【攻擊時】［每回合1次］從我方廢卡區中，可將1張擁有「混合體」/「十鬥士」特徵的卡片放回手牌。",
                "【攻击时】[每回合1次]可以从我方的废弃区中，将1张拥有“混合体”/“十斗士”特征的卡牌放回到手牌中。",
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
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID: CardDef = CardDef {
        number: "T-HY",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static TENW: CardDef = CardDef {
        number: "T-TW",
        name: "TenWarriormon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::TEN_WARRIORS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase]: trash 1 [Hybrid] card → gain 1 memory.
    #[test]
    fn start_of_main_trashes_hybrid_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &TENW, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT18-094"], false));
        g.players[0].hand = vec!["T-HY".into(), "T-PLN".into()];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the [Hybrid]
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-HY"),
            "[Hybrid] trashed (the cost)"
        );
        assert_eq!(c.memory, mem_before + 1, "gained 1 memory");
    }

    // effect[1] [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLN"], false));
        g.players[0].security = vec!["BT18-094".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-094")),
            "the Tamer played from security for free"
        );
    }

    // Inherited [When Attacking][OPT]: while Koichi is a digivolution card under the attacker, you may
    // return a [Ten Warriors] card from trash to the hand.
    #[test]
    fn inherited_returns_trait_card_from_trash() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &TENW, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        // Carrier Digimon with Koichi as a digivolution (under-)card.
        let mut atk = inst(1, &["BT18-094", "T-CAR"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].trash = vec!["T-TW".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
            c.players[0].hand.iter().any(|x| x == "T-TW"),
            "[Ten Warriors] card returned from trash to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-TW"),
            "the card left the trash"
        );
    }
}
