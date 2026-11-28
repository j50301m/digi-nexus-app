//! AD1-022 Izzy Izumi & Tai Kamiya（泉光子郎＆八神太一） — Tamer / Green+Red / play cost 3 / [ADVENTURE][Hero] / R.
//! Effect:
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When any of your other [ADVENTURE] trait Digimon or Tamers are played, by
//!     suspending this Tamer, 1 of your Digimon may digivolve into an [ADVENTURE] trait Digimon
//!     card in the hand. For every 2 of your Tamers' colors, reduce this effect's digivolution
//!     cost by 1.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//! Q&A:
//!   Q6112 — with 2 copies in play you can NOT activate both on one play to digivolve 1 Digimon
//!     at -2: multiple digivolving effects cannot be activated at the same time.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_022::HOST_PICK;
use crate::decision::prompt::catalog::ad1_022::INTO_PICK;
use crate::decision::prompt::catalog::ad1_022::SUSPEND_GATE;

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Hand targets accepted by the same evolution query as the effect executor.
fn hand_cands_for(ctx: &Ctx, host: Iid) -> Vec<usize> {
    ctx.blast_digivolve_candidates(&host, CardZone::Hand, &|d| {
        d.printed_card_type() == CardType::Digimon
            && adventure(&d, &crate::card_query::catalog::ad1_022::TRAIT_EXACT_1)
    })
}

/// Your Digimon that have something in hand to blast-digivolve into.
fn blast_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|h| !hand_cands_for(ctx, h.clone()).is_empty())
        .collect()
}

fn on_any_played_trigger(ctx: &Ctx) -> bool {
    ctx.game.turn() == ctx.controller
        && ctx.self_iid.clone().is_some()
        && ctx.event.plays().iter().any(|play| {
            play.player == ctx.controller
                && Some(play.iid.clone()) != ctx.self_iid.clone()
                && top_card_def(ctx.game, ctx.registry, play.iid.clone()).is_some_and(|d| {
                    adventure(&d, &crate::card_query::catalog::ad1_022::TRAIT_EXACT_1)
                })
        })
}

const ON_ANY_PLAYED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = "by suspending this Tamer": unpayable if already suspended.
        if is_suspended(ctx.game, me) {
            return false;
        }
        // §15-7-5: the suspend is offered whenever it is payable — no line-compatible host/hand card
        // only leaves the digivolve half with nothing to do, and that is the player's call.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let payment = ctx.live_digivolve_payment(|ctx| {
                (tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |_| true) / 2) as u32
            });
            let hosts = blast_hosts(ctx);
            if hosts.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(host) = ctx
                .pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let cands = hand_cands_for(ctx, host.clone());
            let Some(into) = ctx
                .pick_from_cards_prompt(
                    cands
                        .iter()
                        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                        .collect(),
                    1,
                    1,
                    &INTO_PICK,
                )?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
                target: host,
                hand_index: into,
                payment,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "AD1-022",
    name: "泉光子郎＆八神太一",
    card_type: CardType::Tamer,
    colors: &[Color::Green, Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::ADVENTURE, crate::TypeTrait::HERO],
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your other [ADVENTURE] trait Digimon or Tamers are played, by suspending this Tamer, 1 of your Digimon may digivolve into an [ADVENTURE] trait Digimon card in the hand. For every 2 of your Tamers' colors, reduce this effect's digivolution cost by 1.",
                "【自分のターン】特徴に「アドベンチャー」を持つ他の自分のデジモン/テイマーが登場したとき、このテイマーをレストさせることで、自分のデジモン1体を手札の特徴に「アドベンチャー」を持つデジモンカードに進化できる。自分のテイマーの色2色ごとに、この効果で支払う進化コスト-1。",
                "【我方回合】我方其他擁有「大冒險」特徵的數碼寶貝/馴獸師登場時，使此馴獸師休息，我方1隻數碼寶貝可以進化成手牌中擁有「大冒險」特徵的數碼寶貝卡。我方馴獸師每有2種顏色，以此效果耗費進化消耗值-1。",
                "【我方的回合】当我方其它拥有“大冒险”特征的数码宝贝/驯兽师登场时，可将此驯兽师转换为休息状态，并可以将我方1只数码宝贝进化成手牌中拥有“大冒险”特征的数码宝贝卡牌。我方的驯兽师每有2种颜色，通过此效果需支付的进化费用-1。",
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
            When::WhenAnyCardPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(on_any_played_trigger)),
                stages: &ON_ANY_PLAYED_STAGES,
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

    // The Lv.3 host the effect digivolves.
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The [ADVENTURE] Lv.4 hand card (line accepts a red Lv.3, cost 3).
    static ADV4: CardDef = CardDef {
        number: "T-ADV4",
        name: "Advchampmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // An [ADVENTURE] Digimon whose line does NOT accept a Lv.3 — must be filtered out.
    static ADV_BADLINE: CardDef = CardDef {
        number: "T-BAD",
        name: "Badlinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // The played [ADVENTURE] Blue+Yellow Tamer — the trigger AND 2 more Tamer colours (with
    // AD1-022's Green+Red → 4 distinct → discount 2).
    static ADVT_BY: CardDef = CardDef {
        number: "T-ADVT",
        name: "Advtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue, Color::Yellow],
        play_cost: CardNumber::new(1),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A trait-less Tamer — playing it must NOT trigger the box.
    static PLAINT: CardDef = CardDef {
        number: "T-PLNT",
        name: "Plaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &HOST3,
            &ADV4,
            &ADV_BADLINE,
            &ADVT_BY,
            &PLAINT,
            &FILLER,
            &OPP,
        ])
    }

    // Playing ANOTHER [ADVENTURE] Tamer (the Tamer half of the dual event) offers the gate;
    // paying the suspend digivolves the host into the [ADVENTURE] hand card at line cost −
    // (Tamers' colors / 2), with the §8-1-3 draw.
    #[test]
    fn other_adventure_tamer_play_triggers_discounted_digivolve() {
        // Synthetic immediate processing makes the count change after the card's own choice.
        static CHANGER: CardDef = CardDef {
            number: "T-LIVE-CHANGER",
            name: "Changer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(50),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for immediate in [false, true] {
            let mut defs = vec![
                &CARD,
                &HOST3,
                &ADV4,
                &ADV_BADLINE,
                &ADVT_BY,
                &PLAINT,
                &FILLER,
                &OPP,
            ];
            if immediate {
                defs.push(&CHANGER);
            }
            let reg = Registry::new(defs);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 10;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["AD1-022"]));
            g.players[0].battle.push(inst(2, &["T-HOST3"]));
            g.players[0].hand = vec!["T-ADVT".into(), "T-ADV4".into(), "T-BAD".into()];
            g.players[0].deck = vec!["T-F".into(), "T-F".into()]; // §8-1-3 digivolve draw
            if immediate {
                g.players[0]
                    .battle
                    .push(Instance::new(29, vec![CHANGER.number.into()]));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut seen: Vec<&str> = Vec::new();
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
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        seen.push("gate");
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        seen.push("host");
                        assert_eq!(options, vec![2], "the Lv.3 host is the only candidate");
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
                    DecisionKind::ChooseCards { options, .. } => {
                        seen.push("into");
                        assert_eq!(
                            options,
                            vec!["T-ADV4".to_string()],
                            "only the line-compatible [ADVENTURE] card is offered (T-BAD's line rejects a Lv.3)"
                        );
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(
                seen,
                vec!["gate", "host", "into"],
                "yes/no gate first, then the mandatory host + hand picks"
            );
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .is_some_and(|i| i.suspended),
                "the suspend cost was paid"
            );
            let host = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("host");
            assert_eq!(
                host.stack_top().map(String::as_str),
                Some("T-ADV4"),
                "the host digivolved into the [ADVENTURE] Lv.4"
            );
            // 10 − 1 (Tamer play) − (3 − 2 discount: Green+Red+Blue+Yellow = 4 colours) = 8.
            assert_eq!(
                c.memory,
                if immediate { 7 } else { 8 },
                "digivolution cost 3 paid at −2"
            );
            assert_eq!(
                c.players[0].deck.len(),
                1,
                "the §8-1-3 digivolve draw happened"
            );
            assert!(
                c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &"T-BAD".to_string())
            );
        }
    }

    // §15-7-5 (ruling 99): the suspend is offered with NO line-compatible [ADVENTURE] card in
    // hand — the digivolve half then finds nothing. The Tamer really suspends, nothing digivolves,
    // and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_suspend_gate_is_offered_with_nothing_to_digivolve_into() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-022"]));
        g.players[0].battle.push(inst(2, &["T-HOST3"]));
        // Only T-BAD in hand beside the trigger: its line rejects a Lv.3, so no host qualifies.
        g.players[0].hand = vec!["T-ADVT".into(), "T-BAD".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the suspend cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::Idle,
            "the digivolve half asks nothing — no legal host/target pair"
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
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stack() == vec!["T-HOST3".to_string()]),
            "the host did not digivolve"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // "other": playing AD1-022 itself must NOT trigger its own box (a self-play does reach the
    // box — the EX4-014 Q3455 delivery — so this is the `played == me` guard).
    #[test]
    fn own_play_does_not_trigger_the_box() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-HOST3"]));
        g.players[0].hand = vec!["AD1-022".into(), "T-ADV4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "its own play offers no gate despite a valid host + hand card"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["AD1-022".to_string()] && !i.suspended),
            "the played Tamer entered unsuspended"
        );
        assert_eq!(c.memory, 7, "only the play cost 3 was paid");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ADV4".to_string()),
            "no digivolve happened"
        );
    }

    // A trait-less Tamer play does not trigger the box either.
    #[test]
    fn non_adventure_play_does_not_trigger() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-022"]));
        g.players[0].battle.push(inst(2, &["T-HOST3"]));
        g.players[0].hand = vec!["T-PLNT".into(), "T-ADV4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no [ADVENTURE] trait on the played card → no gate"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended)
        );
    }

    #[test]
    fn start_of_main_gains_memory_only_with_opponent_digimon() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing → Main fires the trigger
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["AD1-022"]));
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 1, "opponent has a Digimon → gain 1");

        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["AD1-022"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0, "no opponent Digimon → no gain");
    }

    #[test]
    fn security_plays_the_tamer_for_free() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OPP"])); // attacker
        g.players[1].security = vec!["AD1-022".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["AD1-022".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
        assert!(!c.players[1].trash.iter().any(|x| x == "AD1-022"));
    }

    // §15-7-2: a suspend lock (§15-1-3) leaves the cost unpaid — the gate is still offered
    // (§15-7-4), but neither the host nor the hand-card pick is ever raised.
    #[test]
    fn a_locked_suspend_never_asks_which_digimon_to_digivolve() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        let mut izzy = inst(1, &["AD1-022"]);
        izzy.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(izzy);
        g.players[0].battle.push(inst(2, &["T-HOST3"]));
        g.players[0].hand = vec!["T-ADVT".into(), "T-ADV4".into()];
        g.players[0].deck = vec!["T-F".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut seen: Vec<&str> = Vec::new();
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
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    seen.push("gate");
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    seen.push("host");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { .. } => {
                    seen.push("into");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            seen,
            Vec::<&str>::new(),
            "an unavailable cost cannot be chosen"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stack() == vec!["T-HOST3".to_string()]),
            "the host did not digivolve"
        );
    }
}
