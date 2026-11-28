//! BT24-084 Inori Misono（御園イノリ） — Tamer / Yellow / play 3 / [TS].
//! [Effect]
//!   [Start of Your Main Phase] If you have 4 or less memory, gain 1 memory.
//!   [All Turns] When your security stack is removed from, by suspending this Tamer, 1 of your
//!     [Aegiomon] may digivolve into a Digimon card with [Aegiochusmon] in its name in the hand
//!     without paying the cost.
//! [Security] Play this card without paying the cost.
//!
//! References: Q5668, Q5669, Q5670, §13, §15-16.

use crate::card_query::catalog::bt24_084 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_084::HOST_PICK;
use crate::decision::prompt::catalog::bt24_084::INTO_PICK;
use crate::decision::prompt::catalog::bt24_084::SUSPEND_GATE;

/// `[Start of Your Main Phase]`: memory ≤ 4 → gain 1.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// An [Aegiochusmon]-named Digimon card (the digivolve destination; "without paying the cost"
/// never waives the printed requirements).
fn is_aegiochusmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_AEGIOCHUSMON.matches(&d)
}

/// The hand [Aegiochusmon] cards `host` could digivolve into.
fn hand_intos(ctx: &Ctx, host: Iid) -> Vec<usize> {
    ctx.blast_digivolve_candidates(&host, CardZone::Hand, &|d| is_aegiochusmon(d))
}

/// Your [Aegiomon]s with at least one such hand [Aegiochusmon].
fn valid_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_AEGIOMON))
        .filter(|h| !hand_intos(ctx, h.clone()).is_empty())
        .collect()
}

/// `[All Turns]` when YOUR security stack is removed from: by suspending this Tamer, 1 of your
/// [Aegiomon] may digivolve into an [Aegiochusmon]-named hand card for free.
const WHEN_SECURITY_REMOVED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
            return false;
        };
        if !players.contains(&ctx.controller) {
            return false; // "YOUR security stack"
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an unpayable suspend cost is never offered.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: the (host, hand target) pairs are read in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: hosts and hand are read on the post-cost board.
            let hosts = valid_hosts(ctx);
            if hosts.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(host) = ctx
                .pick_from_iids_prompt(hosts, 0, 1, &HOST_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let intos: Vec<usize> = hand_intos(ctx, host.clone());
            let Some(&pos) = ctx
                .pick_from_cards_prompt(
                    intos
                        .iter()
                        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                        .collect(),
                    1,
                    1,
                    &INTO_PICK,
                )?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(into) = intos.get(pos).cloned() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
                target: host,
                hand_index: into,
                payment: Payment::WithoutPaying, // "without paying the cost"
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-084",
    name: "御園イノリ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::TS],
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
                "[Start of Your Main Phase] If you have 4 or less memory, gain 1 memory.",
                "【自分のメインフェイズ開始時】メモリーが4以下なら、メモリー+1。",
                "【我方主要階段開始時】若記憶體在4以下，記憶體+1。",
                "【我方的主要阶段开始时】若内存值不多于4，则内存值+1。",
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
                "[All Turns] When your security stack is removed from, by suspending this Tamer, 1 of your [Aegiomon] may digivolve into a Digimon card with [Aegiochusmon] in its name in the hand without paying the cost.",
                "【お互いのターン】自分のセキュリティが減ったとき、このテイマーをレストさせることで、自分の「アイギオモン」1体を手札の名称に「アイギオテュースモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】我方安全區卡片減少時，使此馴獸師休息，我方1隻「埃癸奧獸」不需耗費消耗值即可進化成手牌中名稱包含「埃癸奧都斯獸」的數碼寶貝卡。",
                "【双方的回合】当我方的安防卡牌减少时，可将此驯兽师转换为休息状态，并可以不支付费用将我方1只“埃癸奥兽”进化成手牌中的名称中包含“埃癸奥都斯兽”的数码宝贝卡牌。",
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
            When::WhenSecurityRemoved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_SECURITY_REMOVED_STAGES,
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

    static AEGIOMON: CardDef = CardDef {
        number: "T-AEGIO",
        name: "アイギオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static AEGIOCHUSMON: CardDef = CardDef {
        number: "T-AEGIOC",
        name: "アイギオテュースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::TS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: ≤ 4 memory → +1; > 4 → unchanged (Q5668 gate).
    #[test]
    fn start_of_main_memory_gate() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 4;
        g.players[0].battle.push(inst(1, &["BT24-084"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 5, "gained 1 at ≤ 4");

        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["BT24-084"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 5, "no gain above 4");
    }

    // [All Turns] on the OPPONENT's turn: their attack removes a card from YOUR security →
    // suspend Inori → the [Aegiomon] digivolves into the hand [Aegiochusmon] for free.
    #[test]
    fn security_removed_digivolves_aegiomon_free() {
        for take in [true, false] {
            let reg = Registry::new(vec![&CARD, &AEGIOMON, &AEGIOCHUSMON, &FILLER]);
            let mut g = Game::new();
            g.turn = 1; // the opponent's turn — [All Turns] must still fire
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = -5;
            g.next_iid = 20;
            g.players[0].battle.push(inst(1, &["BT24-084"]));
            g.players[0].battle.push(inst(2, &["T-AEGIO"]));
            g.players[0].hand = vec!["T-AEGIOC".into()];
            g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 digivolve draw
            g.players[0].security = vec!["T-FILL".into()]; // Equal DP deletes the attacker; Aegiomon is a separate host.
            g.players[1].battle.push(inst(10, &["T-FILL"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            });
            let mut saw_benefit = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                if e.decision().expect("d").prompt.label.as_ref() == Some(&HOST_PICK) {
                    saw_benefit = true;
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1 && i.suspended)
                    );
                    if !take {
                        r = e.answer_choice(Answer::Iids(vec![]));
                        continue;
                    }
                }
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert!(saw_benefit);
            assert_ne!(r, StepResult::AwaitDecision);
            let c = e.committed();
            if !take {
                assert_eq!(
                    c.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .expect("host")
                        .stack(),
                    vec!["T-AEGIO".to_string()]
                );
                assert_eq!(c.players[0].hand, vec!["T-AEGIOC".to_string()]);
                assert_eq!(c.players[0].deck.len(), 2);
                assert_eq!(c.memory, -5);
                continue;
            }

            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .is_some_and(|i| i.suspended),
                "Inori suspended (the cost)"
            );
            let host = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("host");
            assert_eq!(
                host.stack_top().map(String::as_str),
                Some("T-AEGIOC"),
                "the Aegiomon digivolved into the hand Aegiochusmon for free"
            );
        }
    }

    // §15-7-4/-5: no [Aegiochusmon] in hand → the gate is still offered; answering yes really
    // suspends Inori and the digivolve clause is simply skipped.
    #[test]
    fn the_suspend_gate_is_offered_without_a_hand_target() {
        let reg = Registry::new(vec![&CARD, &AEGIOMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-084"]));
        g.players[0].battle.push(inst(2, &["T-AEGIO"]));
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate was offered with no hand target");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — Inori suspended"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-AEGIO"),
            "the Aegiomon never digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Box coverage: [Security] (effect[2]) — the checked security card plays itself free.
    #[test]
    fn security_plays_itself_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 20;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT24-084".into()];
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-084")),
            "the security Tamer played itself for free"
        );
        assert!(c.players[0].security.is_empty(), "left the security stack");
    }
}
