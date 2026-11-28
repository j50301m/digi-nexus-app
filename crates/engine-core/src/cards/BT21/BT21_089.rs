//! BT21-089 Takato Matsuki（松田啓人） — Tamer / Purple·Red / play cost 3 / [Hero].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [All Turns] When any of your Digimon are played or digivolve, by suspending this Tamer, until
//!     your opponent's turn ends, 1 of your Digimon with [Guilmon], [Growlmon], [Gallantmon] or
//!     [Megidramon] in its name or the [Hero] trait gains ＜Blocker＞ and, if there are 10 or more
//!     total cards in both players' trashes, gets +2000 DP.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: (no official Q&A)
//!
//! - effect[0] `[Start of Your Main Phase]` (turn-player-only): opponent has a Digimon → +1 memory.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7-5.

use crate::card_query::catalog::bt21_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_089::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt21_089::TARGET_PICK;

/// The [Guilmon]/[Growlmon]/[Gallantmon]/[Megidramon]-name OR [Hero]-trait top-card predicate.
fn takato_target(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.matches_name(&query::NAME_CONTAINS_GUILMON)
            || d.matches_name(&query::NAME_CONTAINS_GROWLMON)
            || d.matches_name(&query::NAME_CONTAINS_GALLANTMON)
            || d.matches_name(&query::NAME_CONTAINS_4)
            || crate::card_query::catalog::bt21_089::TRAIT_EXACT_1.matches(&d))
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

const ON_PLAY_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "any of YOUR Digimon are played or digivolve" — scope to the controller's own play/digivolve.
        let own_trigger = match &ctx.event {
            Event::CardsPlayed { .. } => ctx
                .event
                .digimon_plays()
                .any(|play| play.player == ctx.controller),
            Event::Digivolved { iid, .. } => crate::find_instance(ctx.game, iid.clone())
                .is_some_and(|(o, _)| o == ctx.controller),
            _ => false,
        };
        if !own_trigger {
            return false;
        }
        // §15-7-4 "by suspending this Tamer" — optional; fail-closed when suspended / restricted.
        // §15-7-5: whether you field a Digimon that can receive ＜Blocker＞ is the benefit's business and
        // is read in the continuation.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let dur = until_their_turn_end(ctx);

            let cands: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| takato_target(&d))
                })
                .collect();
            let Some(target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &TARGET_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let mut ops = vec![Op::GrantKeyword {
                targets: vec![target.clone()],
                keyword: Kw::Blocker,
                duration: dur.clone(),
            }];
            // "if there are 10 or more total cards in both players' trashes, gets +2000 DP."
            let total_trash: usize = (0..2usize).map(|seat| ctx.game.trash_len(seat)).sum();
            if total_trash >= 10 {
                ops.push(Op::ModifyDp {
                    iid: target,
                    delta: 2000,
                    duration: dur,
                });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-089",
    name: "松田啓人",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::HERO],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Digimon are played or digivolve, by suspending this Tamer, until your opponent's turn ends, 1 of your Digimon with [Guilmon], [Growlmon], [Gallantmon] or [Megidramon] in its name or the [Hero] trait gains ＜Blocker＞ and, if there are 10 or more total cards in both players' trashes, gets +2000 DP.",
                "【お互いのターン】自分のデジモンが登場/進化したとき、このテイマーをレストさせることで、名称に「ギルモン」/「グラウモン」/「デュークモン」/「メギドラモン」を含むか特徴に「ヒーロー」を持つ自分のデジモン1体は、相手のターン終了まで、≪ブロッカー≫を得て、お互いのトラッシュの合計が10枚以上なら、DP+2000。",
                "【雙方回合】我方數碼寶貝登場/進化時，使此馴獸師休息，我方1隻名稱包含「基爾獸」/「古拉獸」/「紅蓮騎士獸」/「滅世魔龍獸」或擁有「英雄」特徵的數碼寶貝，在對方回合結束前，獲得《格擋》、若雙方廢卡區的卡片合計有10張以上，DP值+2000。",
                "【双方的回合】当我方的数码宝贝登场/进化时，可将此驯兽师转换为休息状态，直到对方的回合结束为止，我方1只名称中包含“基尔兽”/“古拉兽”/“公爵兽”/“灭世龙兽”或拥有“HERO”特征的数码宝贝获得《阻挡者》效果，且若双方的废弃区中合计有10张或更多卡牌，则其DP+2000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayedOrYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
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

    // A [Guilmon]-name Digimon (the grant target).
    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Digimon to play (the trigger) that is NOT a valid grant target.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires StartOf(Main)
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-089"], false));
        g.players[1].battle.push(inst(2, &["T-PLAIN"], false));
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory - mem_before, 1, "+1 memory");
    }

    // [All Turns]: playing a Digimon → suspend the Tamer → a [Guilmon] gains ＜Blocker＞ (+2000 DP
    // because both trashes total ≥10).
    #[test]
    fn play_suspends_tamer_and_grants_blocker_and_dp() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-089"], false)); // the Tamer
        g.players[0].battle.push(inst(2, &["T-GUIL"], false)); // the grant target
        g.players[0].hand = vec!["T-PLAIN".into()]; // the play trigger
        g.players[0].trash = vec!["T-PLAIN".into(); 6];
        g.players[1].trash = vec!["T-PLAIN".into(); 4]; // total 10 → +2000 DP branch
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "the [Guilmon] gained ＜Blocker＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000 + 2000,
            "+2000 DP (10+ total trash)"
        );
    }

    // §15-7-5: with no [Guilmon]/[Growlmon]/[Gallantmon]/[Megidramon]/[Hero] Digimon to buff, the
    // suspend gate is still offered and saying yes really suspends the Tamer.
    #[test]
    fn the_suspend_gate_is_offered_with_no_eligible_recipient() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-089"], false));
        // The only Digimon that will exist is the played [Plainmon] — no name / [Hero] match.
        g.players[0].hand = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the suspend gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // REVERT-PROOF: declining the suspend gate → no suspend, no ＜Blocker＞.
    #[test]
    fn declining_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-089"], false));
        g.players[0].battle.push(inst(2, &["T-GUIL"], false));
        g.players[0].hand = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer not suspended"
        );
        assert!(
            !crate::has_keyword(c, &reg, 2, Property::Blocker),
            "no ＜Blocker＞ on decline"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["BT21-089".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-089")),
            "Takato Matsuki played from security for free"
        );
    }
}
