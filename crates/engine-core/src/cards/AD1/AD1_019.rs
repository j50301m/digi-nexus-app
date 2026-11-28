//! AD1-019 Matt Ishida & T.K. Takaishi（石田ヤマト＆高石タケル） — Tamer / Blue+Yellow / play cost 3 / [ADVENTURE][Hero] / R.
//! Effect:
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When any of your Digimon digivolve into an [ADVENTURE] trait Digimon, by
//!     suspending this Tamer, you may play 1 [ADVENTURE] trait card from your hand. For every 2
//!     of your Tamers' colors, reduce this effect's play cost by 1.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//! Q&A:
//!   Q6097: two copies cannot combine their play-cost reductions to play one card from a single
//!     digivolution trigger. Each copy's effect resolves its own play.
//!
//! References: §15-7, §9-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_019::PLAY_PICK;
use crate::decision::prompt::catalog::ad1_019::SUSPEND_GATE;

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

const ON_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // [Your Turn] only.
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = "by suspending this Tamer": unpayable if already suspended.
        if is_suspended(ctx.game, me) {
            return false;
        }
        // "into an [ADVENTURE] trait Digimon" — the digivolved instance's new top must carry the trait.
        let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
            return false;
        };
        if !top_card_def(ctx.game, ctx.registry, dv)
            .is_some_and(|d| adventure(&d, &crate::card_query::catalog::ad1_019::TRAIT_EXACT_1))
        {
            return false;
        }
        // §15-7-5: the suspend is offered whenever it is payable — a hand with no [ADVENTURE] card
        // only leaves the play half with nothing to do, and that is the player's call.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-8-3-7: hand and Tamer colours are read after the suspend was paid.
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    ctx.registry.get(c).is_some_and(|d| {
                        matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
                            && adventure(&d, &crate::card_query::catalog::ad1_019::TRAIT_EXACT_1)
                    })
                })
                .map(|(i, c)| (i, c.clone()))
                .collect();
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let pick = ctx.for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?; // mandatory after the gate
            let Some((index, _)) = pick.first().and_then(|&j| cands.get(j).cloned()) else {
                return Ok(Outcome::Nothing);
            };
            // "For every 2 of your Tamers' colors, reduce this effect's play cost by 1" — distinct
            // colours across ALL your battle-area Tamers (unfiltered; a suspended Tamer still
            // counts, so this Tamer's own Blue+Yellow contribute after paying the suspend).
            let discount = (tamer_total_colors(ctx.game, ctx.registry, p, |_| true) / 2) as i32;
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index,
                payment: Payment::PrintedCost { discount },
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "AD1-019",
    name: "石田ヤマト＆高石タケル",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Yellow],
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
                "[Your Turn] When any of your Digimon digivolve into an [ADVENTURE] trait Digimon, by suspending this Tamer, you may play 1 [ADVENTURE] trait card from your hand. For every 2 of your Tamers' colors, reduce this effect's play cost by 1.",
                "【自分のターン】自分のデジモンが特徴に「アドベンチャー」を持つデジモンに進化したとき、このテイマーをレストさせることで、自分の手札から、特徴に「アドベンチャー」を持つカード1枚を登場できる。自分のテイマーの色2色ごとに、この効果で支払う登場コスト-1。",
                "【我方回合】我方數碼寶貝進化成擁有「大冒險」特徵的數碼寶貝時，使此馴獸師休息，從我方手牌中，1張擁有「大冒險」特徵的卡片可以登場。我方馴獸師每有2種顏色，以此效果耗費登場消耗值-1。",
                "【我方的回合】当我方数码宝贝进化成拥有“大冒险”特征的数码宝贝时，可将此驯兽师转换为休息状态，并可以从我方的手牌中，登场1张拥有“大冒险”特征的卡牌。我方的驯兽师每有2种颜色，通过此效果需支付的登场费用-1。",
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
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_YOU_DIGIVOLVE_STAGES,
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

    // A trait-less Lv.3 digivolve base.
    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The [ADVENTURE] Lv.4 the base digivolves into (fires the trigger).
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
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A trait-less Lv.4 (negative digivolve target — no trigger).
    static PLAIN4: CardDef = CardDef {
        number: "T-PLN4",
        name: "Plainchampmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The [ADVENTURE] TAMER played by the effect — "card" covers Tamers, not just Digimon.
    static ADVT: CardDef = CardDef {
        number: "T-ADVT",
        name: "Advtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A Green+Red Tamer — with AD1-019's Blue+Yellow that is 4 distinct colours → discount 2.
    static TAMER_GR: CardDef = CardDef {
        number: "T-TGR",
        name: "Greenredtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Trait-less deck filler (the §8-1-3 draw must NOT be offered as a play candidate).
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
            &CARD, &BASE3, &ADV4, &PLAIN4, &ADVT, &TAMER_GR, &FILLER, &OPP,
        ])
    }

    #[test]
    fn start_of_main_gains_memory_only_with_opponent_digimon() {
        let reg = reg();
        // Opponent has a Digimon → +1.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing → Main fires the trigger
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["AD1-019"]));
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 1, "opponent has a Digimon → gain 1");

        // No opponent Digimon → nothing.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["AD1-019"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0, "no opponent Digimon → no gain");
    }

    // Digivolving your Digimon into an [ADVENTURE] Digimon offers the suspend gate; paying it
    // plays an [ADVENTURE] card from hand at cost − (Tamers' colors / 2). 4 distinct Tamer
    // colours (Blue+Yellow this card, Green+Red fixture) → discount 2 → the cost-5 Tamer pays 3.
    #[test]
    fn digivolve_into_adventure_suspends_and_plays_hand_card_discounted() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-019"]));
        g.players[0].battle.push(inst(2, &["T-BASE3"]));
        g.players[0].battle.push(inst(3, &["T-TGR"]));
        g.players[0].hand = vec!["T-ADV4".into(), "T-ADVT".into()];
        g.players[0].deck = vec!["T-F".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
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
                DecisionKind::ChooseCards { options, .. } => {
                    seen.push("pick");
                    assert_eq!(
                        options,
                        vec!["T-ADVT".to_string()],
                        "only the [ADVENTURE] card is offered (the drawn trait-less filler is not)"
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
            vec!["gate", "pick"],
            "yes/no gate first, then the mandatory pick"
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ADVT".to_string()]),
            "the [ADVENTURE] Tamer entered the battle area"
        );
        // 10 − 2 (digivolve) − (5 − 2 discount) = 5.
        assert_eq!(c.memory, 5, "played at cost 5 − 2 (4 Tamer colours / 2)");
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ADVT".to_string())
        );
    }

    // Declining the gate: no suspend, no play, hand untouched.
    #[test]
    fn declining_the_gate_leaves_tamer_unsuspended_and_plays_nothing() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-019"]));
        g.players[0].battle.push(inst(2, &["T-BASE3"]));
        g.players[0].hand = vec!["T-ADV4".into(), "T-ADVT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "declined → the Tamer stays unsuspended"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ADVT".to_string()),
            "nothing was played"
        );
        assert_eq!(c.memory, 8, "only the digivolve cost 2 was paid");
    }

    // §15-7-5 (ruling 99): the suspend is offered with NO [ADVENTURE] card in hand — the play half
    // then finds nothing. The Tamer really suspends (a player may want it suspended), nothing is
    // played, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_suspend_gate_is_offered_with_no_adventure_card_in_hand() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-019"]));
        g.players[0].battle.push(inst(2, &["T-BASE3"]));
        g.players[0].hand = vec!["T-ADV4".into()]; // digivolved away
        g.players[0].deck = vec!["T-F".into()]; // the §8-1-3 draw: trait-less, so no candidate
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
            "the play half asks nothing — no [ADVENTURE] card in hand"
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
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // Digivolving into a trait-less Digimon does not fire the box at all.
    #[test]
    fn digivolve_into_non_adventure_does_not_trigger() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-019"]));
        g.players[0].battle.push(inst(2, &["T-BASE3"]));
        g.players[0].hand = vec!["T-PLN4".into(), "T-ADVT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle,
            "no [ADVENTURE] on the new top → no gate"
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
    fn security_plays_the_tamer_for_free() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OPP"])); // attacker
        g.players[1].security = vec!["AD1-019".into()];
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
                .any(|i| i.stack() == vec!["AD1-019".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
        assert!(!c.players[1].trash.iter().any(|x| x == "AD1-019"));
    }
}
