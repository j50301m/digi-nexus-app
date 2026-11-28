//! BT11-094 Mirei Mikagura（御神楽ミレイ） — Purple/Yellow Tamer, play cost 5.
//! Effect:
//!   [Start of Your Turn] Gain 1 memory.
//!   [Your Turn] When one of your Digimon digivolves into [Angewomon] or [LadyDevimon], if you have 1
//!     or fewer Digimon in play, by suspending this Tamer, you may play 1 [Angewomon] or [LadyDevimon]
//!     with a different name than the Digimon you digivolved into from your hand without paying the cost.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - 2-colour Tamer: `colors: &[Color::Purple, Color::Yellow]` (a Tamer's OWN colours, NOT a digivolve
//!   line — Tamers have none).
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: Q2122, Q2123, §15-7, §15-7-5.

use crate::card_query::catalog::bt11_094 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_094::PLAY_PICK;
use crate::decision::prompt::catalog::bt11_094::SUSPEND_GATE;

fn start_of_turn_gain(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

#[derive(Clone, Copy)]
enum OtherPartner {
    Angewomon,
    LadyDevimon,
}
static DIGIVOLVE_CROSS_PLAY_CAPTURE: Capture<(), OtherPartner> = Capture::new(
    |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return Ok(None); // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = &ctx.event else {
            return Ok(None);
        };
        // "one of YOUR Digimon" digivolving.
        if crate::find_instance(ctx.game, iid.clone())
            .is_none_or(|(owner, _)| owner != ctx.controller)
        {
            return Ok(None);
        }
        // "into [Angewomon] or [LadyDevimon]" — read the NEW top's name; the OTHER name is what you may play.
        let Some(new_top) = top_card_def(ctx.game, ctx.registry, iid.clone()) else {
            return Ok(None);
        };
        let other_name = if new_top.matches_name(&query::NAME_EXACT_ANGEWOMON) {
            OtherPartner::LadyDevimon
        } else if new_top.matches_name(&query::NAME_EXACT_LADYDEVIMON) {
            OtherPartner::Angewomon
        } else {
            return Ok(None); // digivolved into neither
        };
        // "if you have 1 or fewer Digimon in play" — count YOUR field Digimon (excludes Tamers).
        if ctx.all_digimons(Filter::your_digimon()).len() > 1 {
            return Ok(None);
        }
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(None);
        };
        // §15-7-2 cost = suspend THIS Tamer: unavailable if already suspended / can't suspend / declined.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return Ok(None);
        }

        Ok(Some(other_name))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, input| {
            let other_name = match input.captured() {
                OtherPartner::Angewomon => {
                    &crate::card_query::catalog::bt11_094::NAME_EXACT_ANGEWOMON
                }
                OtherPartner::LadyDevimon => {
                    &crate::card_query::catalog::bt11_094::NAME_EXACT_LADYDEVIMON
                }
            };
            let p = ctx.controller;

            // §15-8-3-7: the hand is read after the suspend was paid.
            let cands: Vec<usize> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    ctx.registry.get(c).is_some_and(|d| {
                        d.printed_card_type() == CardType::Digimon && other_name.matches(&d)
                    })
                })
                .map(|(i, _)| i)
                .collect();
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(&pos) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = cands.get(pos) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index: hand_index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
);

pub static CARD: CardDef = CardDef {
    number: "BT11-094",
    name: "御神楽ミレイ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Yellow],
    play_cost: CardNumber::new(5),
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
                "[Security] Play this card without paying its memory cost.",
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
                "[Start of Your Turn] Gain 1 memory.",
                "【自分のターン開始時】メモリー＋1。",
                "【我方回合開始時】記憶體+1。",
                "【我方的回合开始时】内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon digivolves into [Angewomon] or [LadyDevimon], if you have 1 or fewer Digimon in play, by suspending this Tamer, you may play 1 [Angewomon] or [LadyDevimon] with a different name than the Digimon you digivolved into from your hand without paying the cost.",
                "【自分のターン】自分のデジモンが「エンジェウーモン」か「レディーデビモン」に進化したとき、自分のデジモンが1体以下なら、このテイマーをレストさせることで、自分の手札から、「レディーデビモン」か「エンジェウーモン」のうち、進化したデジモンとは名称の異なる1枚をコストを支払わずに登場できる。",
                "【我方回合】我方數碼寶貝進化成「天女獸」或「女惡魔獸」時，若我方數碼寶貝在1隻以下，使此馴獸師休息，從我方手牌中，「天女獸」或「女惡魔獸」其中1張與進化的數碼寶貝名稱不同的卡片不需耗費消耗值即可登場。",
                "【我方的回合】当我方的数码宝贝进化成“天女兽”或“女恶魔兽”时，若我方场上存在的数码宝贝不多于1只，可将此驯兽师转换为休息状态，并可以从我方的手牌中，不支付费用登场1张“女恶魔兽”或“天女兽”之中与进化成的数码宝贝名称不同的卡牌。",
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
                run: |ctx| start_of_turn_gain(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DIGIVOLVE_CROSS_PLAY_CAPTURE.stage(),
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

    // A Lv.5 source that digivolves into Angewomon (the cross-play trigger).
    static ANGEW_BASE: CardDef = CardDef {
        number: "T-AB",
        name: "エンジェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ANGEWOMON: CardDef = CardDef {
        number: "T-ANG",
        name: "エンジェウーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LADYDEVIMON: CardDef = CardDef {
        number: "T-LD",
        name: "レディーデビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Turn]: gain 1 memory.
    #[test]
    fn start_of_turn_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.players[0].battle.push(on_field(1, "BT11-094"));
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            1,
            "gained 1 memory"
        );
    }

    // [Your Turn] Q2122/2123: digivolve into Angewomon (≤1 Digimon in play) → suspend Mirei → play
    // LadyDevimon (the OTHER name) from hand for free.
    #[test]
    fn digivolve_into_angewomon_cross_plays_ladydevimon() {
        let reg = Registry::new(vec![&CARD, &ANGEW_BASE, &ANGEWOMON, &LADYDEVIMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT11-094")); // Mirei (a Tamer — not counted as a Digimon)
        g.players[0].battle.push(on_field(2, "T-AB")); // the only Digimon (≤1 after it digivolves)
        g.players[0].hand = vec!["T-ANG".into(), "T-LD".into()]; // Angewomon to digivolve into, LadyDevimon to cross-play
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0, // Angewomon
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend to cross-play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Mirei suspended (the cost)"
        );
        // The source digivolved into Angewomon; LadyDevimon was played for free.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ANG")),
            "source became Angewomon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-LD".to_string()]),
            "LadyDevimon (the other name) played for free"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-LD"),
            "LadyDevimon left the hand"
        );
    }

    // Q2123: you CANNOT play the SAME name you digivolved into. §15-7-5 (ruling 99): the suspend is
    // still offered — a hand holding only the same name is the play half having nothing to do, not a
    // reason to withhold the question. Mirei really suspends, nothing is played, and no §15-7-2 line.
    #[test]
    fn the_suspend_gate_is_offered_with_only_a_same_name_copy_in_hand() {
        let reg = Registry::new(vec![&CARD, &ANGEW_BASE, &ANGEWOMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT11-094"));
        g.players[0].battle.push(on_field(2, "T-AB"));
        g.players[0].hand = vec!["T-ANG".into(), "T-ANG".into()]; // digivolve into Angewomon; the other hand card is ALSO Angewomon
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::AwaitDecision,
            "the suspend cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::Idle,
            "the play half asks nothing — the same name is never a candidate"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ANG"),
            "the same-name copy stayed in hand"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ANG".to_string()]),
            "nothing was played"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // Negative: more than 1 Digimon in play → the cross-play does not trigger.
    #[test]
    fn two_or_more_digimon_no_cross_play() {
        let reg = Registry::new(vec![&CARD, &ANGEW_BASE, &ANGEWOMON, &LADYDEVIMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT11-094"));
        g.players[0].battle.push(on_field(2, "T-AB")); // source → becomes Angewomon
        g.players[0].battle.push(on_field(3, "T-FILL")); // a SECOND Digimon → 2 in play after digivolve
        g.players[0].hand = vec!["T-ANG".into(), "T-LD".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "2 Digimon in play → no cross-play"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LD"),
            "LadyDevimon stayed in hand"
        );
    }

    #[test]
    fn security_plays_mirei_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT11-094".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT11-094")),
            "Mirei played from security for free"
        );
    }

    #[test]
    fn paid_suspend_does_not_commit_to_the_optional_play() {
        let reg = Registry::new(vec![&CARD, &ANGEW_BASE, &ANGEWOMON, &LADYDEVIMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle = vec![on_field(1, "BT11-094"), on_field(2, "T-AB")];
        g.players[0].hand = vec!["T-ANG".into(), "T-LD".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(e.game().players[0].battle[0].suspended);
        let DecisionKind::ChooseCards { min, options, .. } =
            e.decision().unwrap().kind.selection_kind().clone()
        else {
            panic!("play choice");
        };
        assert_eq!(min, 0, "paying the cost does not waive the printed may");
        assert_eq!(options, vec!["T-LD"]);
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        assert!(e.committed().players[0].battle[0].suspended);
        assert_eq!(e.committed().players[0].battle.len(), 2);
        assert!(e.committed().players[0].hand.iter().any(|c| c == "T-LD"));
        assert_eq!(e.committed().memory, 3);
    }
}
