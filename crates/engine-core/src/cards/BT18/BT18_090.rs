//! BT18-090 Zoe Orimoto（織本泉） — Tamer / Green·Red / play cost 4.
//! Effect: [Security] Play this card without paying the cost.
//!         [Start of Your Main Phase] By trashing 1 card with the [Hybrid] or [Ten Warriors] trait in
//!           your hand, ＜Draw 1＞.
//! Inherited: [Your Turn] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle,
//!           you may play 1 Tamer card with inherited effects from your hand without paying the cost.
//! Security: (the [Security] box above)
//!
//! - effect[0] `[Security]`: play this Tamer for free (`Op::PlayThisSecurityCard`).
//! - effect[1] `[Start of Your Main Phase]` (`When::StartOf(Phase::Main)`): a §15-7 cost "by trashing
//!   1 [Hybrid]/[Ten Warriors] hand card" → ＜Draw 1＞. Single "by" clause → labeled yes/no gate, then
//!   the cost-card pick (trait OR is built by hand, not a single `CardFilter::with_trait`).
//! - inherited `[Your Turn][OPT]` (`When::WhenWinningBattle`, self-keyed to the carrier — the M-B
//!   battle-win self-trigger; never a §13-1-8-3 Security-Digimon battle): on YOUR turn, you may play 1
//!   "Tamer card with inherited effects" from your hand for free
//!   (`common::play_one_card_from_zones_gated`, [Hand] only — its labeled yes/no gate, candidate-empty
//!   ⇒ skipped).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_090::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt18_090::TRASH_GATE;
use crate::decision::prompt::catalog::bt18_090::TRASH_PICK;

/// A [Hybrid]- or [Ten Warriors]-trait card (the §15-7 cost predicate).
fn hybrid_or_ten_warriors(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt18_090::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt18_090::TRAIT_EXACT_2.matches(&d)
}

/// "a Tamer card with inherited effects" (Q2717 idiom): a Tamer whose lower text carries an
/// "Inherited Effect" box. A Tamer with ONLY a [Security] box does NOT count.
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

/// Inherited `[Your Turn][OPT]` (`When::WhenWinningBattle`): when the carrier deletes an opponent in
/// battle, you may play 1 Tamer-with-inherited from hand for free.
fn inherited_battle_win_play_tamer(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], tamer_with_inherited, &PLAY_TAMER_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT18-090",
    name: "織本泉",
    card_type: CardType::Tamer,
    colors: &[Color::Green, Color::Red],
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
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, you may play 1 Tamer card with inherited effects from your hand without paying the cost.",
                "【自分のターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、自分の手札から、進化元効果を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從我方手牌中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，可以从我方的手牌中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。",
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
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_battle_win_play_tamer(ctx),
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
        name: "Fairimon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    // A Tamer-with-inherited (has an [Inherited] box) — playable by the inherited effect.
    static INH_TAMER: CardDef = CardDef {
        number: "T-IT",
        name: "Inhtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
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
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
        g.players[0].battle.push(inst(1, &["BT18-090"]));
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

    // Inherited [Your Turn][OPT]: a battle win lets you play a Tamer-with-inherited from hand free.
    #[test]
    fn inherited_battle_win_plays_inherited_tamer() {
        let reg = Registry::new(vec![&CARD, &INH_TAMER, &CARRIER, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        // The carrier (9000 DP) holds Zoe and attacks the opponent's suspended 4000-DP Digimon → wins.
        g.players[0].battle.push(inst(1, &["BT18-090", "T-CAR"]));
        g.players[0].hand = vec!["T-IT".into()];
        let mut opp = inst(10, &["T-OPP"]);
        opp.suspended = true; // §11-2-7: a Digimon can only be attacked while suspended
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        let mut offered = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                offered = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            offered,
            "the inherited play-Tamer offer fired on a battle win"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IT")),
            "the Tamer-with-inherited was played from hand for free"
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
        g.players[0].security = vec!["BT18-090".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-090")),
            "the Tamer played from security for free"
        );
    }
}
