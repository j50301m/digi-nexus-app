//! EX11-065 Close（クローズ） — Tamer / Black / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] By trashing 1 [Mineral] or [Rock] trait card from your hand or your
//!     Digimon's digivolution cards, gain 1 memory.
//!   [All Turns] When your Digimon are played or digivolve, if any of them have the [Mineral] or [Rock]
//!     trait, by suspending this Tamer, you may place 1 [Mineral] or [Rock] trait card from your hand or
//!     trash as any of those Digimon's bottom digivolution card.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_065::SUSPEND_GATE;

use crate::decision::prompt::catalog::ex11_065::PLACE_PICK;
use crate::decision::prompt::catalog::ex11_065::PLAYED_HOST_PICK;

use crate::decision::prompt::catalog::ex11_065::TRASH_GATE;
use crate::decision::prompt::catalog::ex11_065::TRASH_PICK;
/// "[Mineral] or [Rock] trait" — the printed brackets are the "Mineral"/"Rock" trait strings.
fn mineral_or_rock(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex11_065::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex11_065::TRAIT_EXACT_2.matches(&d)
}

/// A source for the placement step.
enum Src {
    Hand(usize),
    Trash(usize),
}

/// `[Start of Your Main Phase]`: §15-7 trash 1 [Mineral]/[Rock] from hand or a Digimon's dv cards → +1.
static START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashOwnCard {
            sources: CostTrashSources::HandOrDigivolution,
            accept: |d| mineral_or_rock(&d),
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }),
    }),
};

/// `[All Turns]` when a [Mineral]/[Rock] Digimon is played/digivolves: suspend this Tamer, then you
/// may place 1 [Mineral]/[Rock] card from hand or trash as that Digimon's bottom digivolution card.
static PLAYED_OR_DIGIVOLVE_CAPTURE: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(None);
        };
        let subjects: Vec<Iid> = your_played_or_digivolved(ctx)
            .into_iter()
            .filter(|iid| {
                top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| mineral_or_rock(&d))
            })
            .collect();
        if subjects.is_empty() {
            return Ok(None);
        }
        // §15-7 "by suspending this Tamer" (fail-closed).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return Ok(None);
        }
        // "you may place 1 [Mineral]/[Rock] card from hand or trash" — a mid-run yes/no, then the
        // mandatory source pick. The suspend is the cost paid to reach it.

        Ok(Some(subjects))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, input| {
            let subjects = input.captured().clone();
            let p = ctx.controller;

            let mut sources: Vec<(Src, CardId)> = Vec::new();
            for (i, c) in ctx.game.own_hand().iter().enumerate() {
                if ctx.registry.get(c).is_some_and(|d| mineral_or_rock(&d)) {
                    sources.push((Src::Hand(i), c.clone()));
                }
            }
            for (i, c) in ctx.game.trash(p).iter().enumerate() {
                if ctx.registry.get(c).is_some_and(|d| mineral_or_rock(&d)) {
                    sources.push((Src::Trash(i), c.clone()));
                }
            }
            if sources.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = sources.iter().map(|(_, c)| c.clone()).collect();
            let zones: Vec<CardZone> = sources
                .iter()
                .map(|(s, _)| match s {
                    Src::Hand(_) => CardZone::Hand,
                    Src::Trash(_) => CardZone::Trash,
                })
                .collect();
            let Some(&si) = ctx
                .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLACE_PICK)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(subject) = pick_one_surviving_member(ctx, subjects, &PLAYED_HOST_PICK)? else {
                return Ok(Outcome::Nothing);
            };
            Ok(match sources.get(si).map(|(s, _)| s) {
                Some(Src::Hand(hi)) => {
                    Outcome::Sequence(vec![Op::PlaceHandCardUnderAsDigivolution {
                        host: subject,
                        hand_index: *hi,
                        bottom: true,
                    }])
                }
                Some(Src::Trash(ti)) => Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
                    order: PlacementOrder::Choose,
                    player: p,
                    host: subject,
                    indices: vec![*ti],
                    below_top: false, // bottom
                }]),
                // the [All Turns] box has no under-card source
                None => Outcome::Nothing,
            })
        }),
    }),
);

pub static CARD: CardDef = CardDef {
    number: "EX11-065",
    name: "クローズ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 [Mineral] or [Rock] trait card from your hand or your Digimon's digivolution cards, gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札かデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード1枚を破棄することで、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中或從數碼寶貝的進化元中，廢除1張擁有「礦物型」/「礦石型」特徵的卡片，記憶體+1。",
                "【我方的主要阶段开始时】可从我方手牌中或我方数码宝贝的进化源中，丢弃1张拥有“矿物型”/“矿石型”特征的卡牌，并使内存值+1。",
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
                "[All Turns] When your Digimon are played or digivolve, if any of them have the [Mineral] or [Rock] trait, by suspending this Tamer, you may place 1 [Mineral] or [Rock] trait card from your hand or trash as any of those Digimon's bottom digivolution card.",
                "【お互いのターン】自分のデジモンが登場/進化したとき、そのデジモンが特徴に「鉱物型」/「鉱石型」を持つなら、このテイマーをレストさせることで、自分の手札/トラッシュから、特徴に「鉱物型」/「鉱石型」を持つカード1枚をそのデジモンの進化元の下に置ける。",
                "【雙方回合】我方數碼寶貝登場/進化時，若該數碼寶貝擁有「礦物型」/「礦石型」特徵，使此馴獸師休息，從我方手牌/廢卡區中，可將1張擁有「礦物型」/「礦石型」特徵的卡片放置在該數碼寶貝的進化元下面。",
                "【双方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝拥有“矿物型”/“矿石型”特征，则可将此驯兽师转换为休息状态，并可以从我方的手牌/废弃区中，将1张拥有“矿物型”/“矿石型”特征的卡牌置于该数码宝贝进化源最下方。",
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
        Effect::staged(
            When::AnyPlayedOrAnyDigivolved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAYED_OR_DIGIVOLVE_CAPTURE.stage(),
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

    static ROCK: CardDef = CardDef {
        number: "T-ROCK",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    static ROCK_LOW: CardDef = CardDef {
        number: "T-RKLO",
        name: "RockEgg",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Security] (effect index 2): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-PLAIN"]));
        g.players[0].security = vec![SecCard::down("EX11-065".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-065")),
            "Close entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [Start of Your Main Phase]: trash a [Rock] hand card → gain 1 memory.
    #[test]
    fn start_of_main_trashes_hand_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ROCK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-065"]));
        g.players[0].hand = vec!["T-ROCK".into()];
        // The turn draw needs a card: an empty deck is a §1-2-3-2 loss at the draw phase.
        g.players[0].deck = vec!["EX11-065".into(); 2];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // → Draw
        let mut guard = 0;
        while (r == StepResult::AwaitDecision || e.committed().phase != Phase::Main) && guard < 30 {
            guard += 1;
            r = if r == StepResult::AwaitDecision {
                match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                }
            } else {
                e.act(Action::AdvancePhase)
            };
        }
        let c = e.committed();
        assert!(c.memory > mem_before, "gained 1 memory");
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ROCK".to_string()),
            "the [Rock] card was trashed"
        );
    }

    // [All Turns]: play a [Rock] Digimon → suspend Close → place a [Mineral] hand card under it.
    #[test]
    fn play_rock_suspends_and_places_under() {
        let reg = Registry::new(vec![&CARD, &ROCK, &ROCK_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // enough to hard-play ROCK (cost 4)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-065"])); // Close (unsuspended)
        g.players[0].hand = vec!["T-ROCK".into(), "T-RKLO".into()];
        g.players[0].deck = vec!["T-ROCK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play ROCK
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Close suspended as the cost"
        );
        // The [Mineral] hand card (T-RKLO) landed under the just-played ROCK Digimon.
        let rock = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-ROCK"))
            .expect("ROCK on field");
        assert!(
            rock.stack().contains(&"T-RKLO".to_string()),
            "the [Mineral] card was placed under the ROCK Digimon"
        );
    }

    // Negative: playing a non-[Mineral]/[Rock] Digimon does NOT fire the [All Turns] box.
    #[test]
    fn play_plain_no_trigger() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-065"]));
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no trigger for a non-[Mineral]/[Rock] play"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Close stays unsuspended"
        );
    }
}
