//! BT18-091 J.P. Shibayama（柴山純平） — Tamer / Black·Yellow / play cost 4.
//! Effect: [Security] Play this card without paying the cost.
//!         [Start of Your Main Phase] By trashing 1 card with the [Hybrid] or [Ten Warriors] trait in
//!           your hand, ＜Draw 1＞.
//! Inherited: [All Turns] [Once Per Turn] When attack targets change, you may play 1 Tamer card with
//!           inherited effects from your hand without paying the cost.
//! Security: (the [Security] box above)
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_091::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt18_091::TRASH_GATE;
use crate::decision::prompt::catalog::bt18_091::TRASH_PICK;

/// A [Hybrid]- or [Ten Warriors]-trait card (the §15-7 cost predicate).
fn hybrid_or_ten_warriors(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt18_091::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt18_091::TRAIT_EXACT_2.matches(&d)
}

/// "a Tamer card with inherited effects" (Q2717 idiom): a Tamer with an "Inherited Effect" box.
fn tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

/// `[Start of Your Main Phase]`: by trashing 1 [Hybrid]/[Ten Warriors] hand card, ＜Draw 1＞.
static START_MAIN_TRASH_FOR_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| hybrid_or_ten_warriors(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});

/// Inherited `[All Turns][OPT]` (`When::TargetSwitched`): when an attack's target changes, the
/// carrier's controller may play 1 Tamer-with-inherited from hand for free.
fn inherited_target_switched_play_tamer(ctx: &ActivationCtx) -> RunResult {
    let Event::TargetSwitched { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], tamer_with_inherited, &PLAY_TAMER_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT18-091",
    name: "柴山純平",
    card_type: CardType::Tamer,
    colors: &[Color::Black, Color::Yellow],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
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
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 card with the [Hybrid] or [Ten Warriors] trait in your hand, ＜Draw 1＞.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「ハイブリッド体」/「十闘士」を持つカード1枚を破棄することで、≪1ドロー≫。",
                "【我方主要階段開始時】從我方手牌中，廢除1張擁有「混合體」/「十鬥士」特徵的卡片，《1抽》。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“混合体”/“十斗士”特征的卡牌，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When attack targets change, you may play 1 Tamer card with inherited effects from your hand without paying the cost.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、自分の手札から、進化元効果を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］攻擊對象變更時，從我方手牌中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，可以从我方的手牌中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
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
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_MAIN_TRASH_FOR_DRAW_STAGES,
            },
        ),
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_target_switched_play_tamer(ctx),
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
        name: "Blitzmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: trash a [Hybrid] hand card → ＜Draw 1＞.
    #[test]
    fn start_main_trash_hybrid_draws() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase lands on Main → fires [Start of Your Main Phase]
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-091"]));
        g.players[0].hand = vec!["T-HY".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-HY"),
            "the [Hybrid] card was trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "＜Draw 1＞ drew a card"
        );
    }

    // The inherited box reacts to `When::TargetSwitched` (registered at Inherited, OPT).
    #[test]
    fn inherited_target_switched_box_registered() {
        let inh = CARD
            .effects
            .iter()
            .find(|e| e.when == When::TargetSwitched)
            .expect("a TargetSwitched effect");
        assert_eq!(inh.active_at, ActiveAt::Inherited);
        assert!((inh.uses_per_turn == 1), "[Once Per Turn]");
    }

    // effect[2] inherited [All Turns][OPT] (When::TargetSwitched): a Blocker redirects the attack →
    // the carrier's controller may play a Tamer-with-inherited from hand for free.
    #[test]
    fn inherited_target_switched_plays_tamer_from_hand() {
        static INH_TAMER: CardDef = CardDef {
            number: "T-IT",
            name: "Inhtamer",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        static FRIEND_ATK: CardDef = CardDef {
            number: "T-FA",
            name: "Friendmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK",
            name: "Blockmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &INH_TAMER, &FRIEND_ATK, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 30;
        // A carrier over BT18-091 (buried, its inherited box live) + the attacker + a hand candidate.
        g.players[0].battle.push(inst(1, &["BT18-091", "T-FA"]));
        g.players[0].hand = vec!["T-IT".into()];
        g.players[1].battle.push(inst(10, &["T-BLK"]));
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // p1 blocks → target switch
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the free Tamer play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IT")),
            "the Tamer-with-inherited was played from hand for free on the target switch"
        );
    }

    // [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT18-091".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-091")),
            "the Tamer played from security for free"
        );
    }
}
