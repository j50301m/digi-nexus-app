//! BT18-093 Violet Inboots（ヴァイオレット・インブーツ） — Tamer / Purple / play cost 4 / [LIBERATOR].
//! Effect: [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!         [Start of Your Main Phase] By trashing 1 Option card or 1 card with the [Ghost] or [Three
//!           Musketeers] trait in your hand, ＜Draw 1＞.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//!
//! - effect[0] `[Start of Your Turn]` (`When::StartOf(Phase::Unsuspend)`): if the controller has ≤2
//!   memory, `Op::SetMemory { 3 }` (BT4-092 idiom).
//! - effect[1] `[Start of Your Main Phase]` (`When::StartOf(Phase::Main)`): a §15-7 "By trashing 1
//!   Option card OR 1 [Ghost]/[Three Musketeers] card in your hand" cost (`Op::TrashFromHand`, an
//!   optional "by"; unpayable with no eligible card) → ＜Draw 1＞.
//! - effect[2] `[Security]`: play this card for free (`Op::PlayThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_093::TRASH_GATE;
use crate::decision::prompt::catalog::bt18_093::TRASH_PICK;

/// "1 Option card OR 1 card with the [Ghost] or [Three Musketeers] trait".
fn is_option_or_ghost_or_musketeers(d: LiveCard<'_>) -> bool {
    d.is_option_card()
        || (crate::card_query::catalog::bt18_093::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt18_093::TRAIT_EXACT_2.matches(&d))
}

/// effect[0] `[Start of Your Turn]`: if ≤2 memory, set it to 3.
fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// effect[1] `[Start of Your Main Phase]`: trash 1 Option / [Ghost] / [Three Musketeers] card → ＜Draw 1＞.
const START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| is_option_or_ghost_or_musketeers(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT18-093",
    name: "ヴァイオレット・インブーツ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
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
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 Option card or 1 card with the [Ghost] or [Three Musketeers] trait in your hand, ＜Draw 1＞.",
                "【自分のメインフェイズ開始時】自分の手札から、オプションカードか特徴に「ゴースト型」/「三銃士」を持つカード1枚を破棄することで、≪1ドロー≫。",
                "【我方主要階段開始時】從我方手牌中，廢除1張行動卡或擁有「幽靈型」/「三槍手」特徵的卡片，《1抽》。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张选项卡牌或1张拥有“幽灵型”/“三枪手”特征的卡牌，并《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optionmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GHOST: CardDef = CardDef {
        number: "T-GHO",
        name: "ゴースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GHOST],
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

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, "BT18-093", false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "≤2 memory set to 3 at start of turn"
        );
    }

    // [Start of Your Main Phase]: trash 1 Option card → draw 1.
    #[test]
    fn start_of_main_trashes_option_and_draws() {
        let reg = Registry::new(vec![&CARD, &OPT, &GHOST, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, "BT18-093", false));
        g.players[0].hand = vec!["T-OPT".into(), "T-PLN".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Option card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT"),
            "Option card trashed (the cost)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLN"),
            "drew a card (the Plainmon from deck)"
        );
    }

    // effect[2] [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-PLN", false));
        g.players[0].security = vec!["BT18-093".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-093")),
            "the Tamer played from security for free"
        );
    }

    // [Ghost] trait card also pays the cost.
    #[test]
    fn ghost_trait_card_pays_cost() {
        assert!(
            is_option_or_ghost_or_musketeers(LiveCard::loose(&GHOST)),
            "[Ghost] qualifies"
        );
        assert!(
            is_option_or_ghost_or_musketeers(LiveCard::loose(&OPT)),
            "Option card qualifies"
        );
        assert!(
            !is_option_or_ghost_or_musketeers(LiveCard::loose(&PLAIN)),
            "plain Digimon does not"
        );
    }
}
