//! EX11-066 Xeno（ゼノ） — Tamer / Black / play cost 4 / [LIBERATOR]. (Rule) Name: Also treated as [Zenith].
//! [Effect]
//!   [Start of Your Main Phase] [On Play] By trashing 1 card with [Vemmon] in its text from your hand,
//!     ＜Draw 1＞ and gain 1 memory.
//!   [All Turns] When your Digimon are played or digivolve, if any of them have [Vemmon] in their texts,
//!     by suspending this Tamer, reveal the top 2 cards of your deck. Place all [Vemmon] among them as
//!     any of those Digimon's bottom digivolution cards. Trash the rest.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5932 — "[X] in its text" spans name / traits / effects / inherited / (Rule) / digivolve / DNA /
//!   DigiXros / burst / App-Fusion / Link / Assembly (e.g. [DarkKnightmon] counts for [Knightmon]).
//!
//! - effect[3] `[Security]`: play this Tamer for free.
//!
//! References: §15-7, §2-3.

use crate::card_query::catalog::ex11_066 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex11_066::PLAYED_HOST_PICK;

use crate::decision::prompt::catalog::ex11_066::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex11_066::TRASH_GATE;
use crate::decision::prompt::catalog::ex11_066::TRASH_PICK;

fn vemmon_in_text(d: &impl CardFacts) -> bool {
    crate::card_query::catalog::ex11_066::TEXT_VEMMON.matches(d)
}

/// `[Start of Your Main Phase]`/`[On Play]` shared body: by trashing 1 [Vemmon]-in-text hand card,
/// ＜Draw 1＞ and gain 1 memory.
const TRASH_DRAW_MEMORY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| vemmon_in_text(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::then_sequence(
            vec![Op::Draw { player: p, n: 1 }],
            move |_ctx, _| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: p,
                    delta: 1,
                }]))
            },
        ))
    }),
});

/// `[All Turns]` when a [Vemmon]-in-text Digimon is played/digivolves: suspend this Tamer, reveal
/// top 2, route the [Vemmon] among them under that Digimon (bottom), trash the rest.
static PLAYED_OR_DIGIVOLVE_CAPTURE: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(None);
        };
        let subjects: Vec<Iid> = your_played_or_digivolved(ctx)
            .into_iter()
            .filter(|iid| {
                top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| vemmon_in_text(&d))
            })
            .collect();
        if subjects.is_empty() {
            return Ok(None);
        }
        // §15-7 "by suspending this Tamer" (fail-closed).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return Ok(None);
        }

        Ok(Some(subjects))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, input| {
            let subjects = input.captured().clone();
            let p = ctx.controller;

            Ok(Outcome::reveal(
                p,
                2,
                RevealRemainder::Trash,
                move |ctx, batch| {
                    let offsets = revealed_offsets_where(&ctx.revealed(&batch), |r| {
                        query::PRINTED_1.matches(r)
                    });
                    if offsets.is_empty() {
                        return Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }]));
                    }
                    let Some(subject) =
                        pick_one_surviving_member(ctx, subjects, &PLAYED_HOST_PICK)?
                    else {
                        return Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }]));
                    };
                    Ok(Outcome::Sequence(vec![
                        Op::PlaceRevealedUnder {
                            batch: batch.clone(),
                            offsets,
                            host: subject,
                            below_top: false,
                        },
                        Op::TrashRevealed { batch },
                    ]))
                },
            ))
        }),
    }),
);

pub static CARD: CardDef = CardDef {
    number: "EX11-066",
    name: "ゼノ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    also_named: &["ゼニス"],
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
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
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] By trashing 1 card with [Vemmon] in its text from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】【登場時】自分の手札から、「ベムモン」の記述があるカード1枚を破棄することで、≪1ドロー≫し、メモリー+1。",
                "【我方主要階段開始時】【登場時】從我方手牌中，廢除1張有記載「異眼獸」的卡片，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】【登场时】可从我方的手牌中，丢弃1张记述有“贝姆兽”的卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When your Digimon are played or digivolve, if any of them have [Vemmon] in their texts, by suspending this Tamer, reveal the top 2 cards of your deck. Place all [Vemmon] among them as any of those Digimon's bottom digivolution cards. Trash the rest.",
                "【お互いのターン】自分のデジモンが登場/進化したとき、そのデジモンに「ベムモン」の記述があるなら、このテイマーをレストさせることで、自分のデッキの上から2枚オープンする。その中の「ベムモン」全てをそのデジモンの進化元の下に置く。残りは破棄する。",
                "【雙方回合】我方數碼寶貝登場/進化時，若該數碼寶貝有記載「異眼獸」，使此馴獸師休息，從我方卡組最上面翻開2張卡片。將其中的「異眼獸」全數放置在該數碼寶貝的進化元下面。廢除其餘卡片。",
                "【双方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝记述有“贝姆兽”，则可将此驯兽师转换为休息状态，并翻开我方卡组最上方的2张卡牌。将其中所有的“贝姆兽”置于该数码宝贝进化源最下方。剩余的卡牌丢弃。",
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
                stages: &TRASH_DRAW_MEMORY_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_DRAW_MEMORY_STAGES,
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

    // A [Vemmon]-in-text Digimon (BT21-058 Snatchmon is in the allowlist) to trigger the [All Turns] box.
    static VEMMON_DIGI: CardDef = CardDef {
        number: "BT21-058",
        name: "スナッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static UNDER_A: CardDef = CardDef {
        number: "T-A",
        name: "Amon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER_B: CardDef = CardDef {
        number: "T-B",
        name: "Bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An exact-name [Vemmon] for the reveal route. Snatchmon is [Vemmon]-in-text, but is not Vemmon.
    static VEMMON: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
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

    #[test]
    fn also_named_zenith() {
        assert!(
            crate::test_name_is(&CARD, "ゼニス"),
            "Xeno is also treated as [Zenith]"
        );
        assert!(crate::test_name_is(&CARD, "ゼノ"));
    }

    // [Start of Your Main Phase] (effect index 0): the same trash-cost body on the phase hook.
    #[test]
    fn start_of_main_trashes_vemmon_draws_and_gains() {
        let reg = Registry::new(vec![&CARD, &VEMMON_DIGI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing out of Breeding opens Main
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-066"]));
        g.players[0].hand = vec!["BT21-058".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the [Vemmon]-in-text hand card
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["BT21-058".to_string()],
            "the [Vemmon]-in-text hand card paid the cost"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-PLAIN".to_string()],
            "＜Draw 1＞ replaced it"
        );
        assert_eq!(c.memory, 4, "…and gained 1 memory");
        assert_eq!(c.phase, Phase::Main);
    }

    // [Security] (effect index 3): the checked Tamer plays itself for free.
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
        g.players[0].security = vec![SecCard::down("EX11-066".into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-066")),
            "Xeno entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [On Play]: trash a [Vemmon]-in-text hand card → ＜Draw 1＞ + gain 1 memory.
    #[test]
    fn on_play_trashes_vemmon_draws_and_gains() {
        let reg = Registry::new(vec![&CARD, &VEMMON_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX11-066".into(), "BT21-058".into()];
        g.players[0].deck = vec!["BT21-058".into(); 3];
        let hand_before = 2usize;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play Xeno
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Trashed the [Vemmon] hand card, then drew 1 (net hand: -Xeno played, -trash, +draw).
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "the [Vemmon]-text card was trashed"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT21-058".to_string())
        );
        // memory: 10 - 4 (play Xeno) + 1 (gain) = 7.
        assert_eq!(c.memory, 7, "gained 1 memory");
        let _ = hand_before;
    }

    // [All Turns]: Snatchmon triggers the box, but only the distinct exact-name Vemmon revealed lands
    // face-up under the host; the rest goes to the TRASH.
    #[test]
    fn play_vemmon_suspends_places_vemmon_under_and_trashes_rest() {
        // Register the REAL Xeno (`&CARD`, itself in the [Vemmon] allowlist by number) so its
        // [All Turns] box actually exists — an effects-less stub would never suspend.
        let reg = Registry::new(vec![&CARD, &VEMMON_DIGI, &VEMMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // enough to hard-play the [Vemmon] Digimon (cost 6)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-066"])); // Xeno (unsuspended)
        g.players[0].hand = vec!["BT21-058".into()];
        // Deck top→down (offset 0 = the very top = the last Vec element): a NON-[Vemmon] filler at the
        // bottom of the deck, a filler then exact Vemmon as the top 2 revealed.
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-VEM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play the [Vemmon] Digimon
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Xeno suspended as the cost"
        );
        // The just-played Snatchmon got the exact-name Vemmon as a public bottom dv-card.
        let vemmon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT21-058") && i.iid != 1)
            .expect("the played [Vemmon] Digimon");
        assert_eq!(vemmon.stack_bottom().map(String::as_str), Some("T-VEM"));
        assert!(
            vemmon.facedown_digivolution().is_empty(),
            "the revealed Vemmon stays face up"
        );
        // The non-[Vemmon] revealed card reached the TRASH ("trash the rest"), NOT the deck bottom.
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLAIN"),
            "the non-[Vemmon] revealed card was trashed, not returned to the deck"
        );
    }

    #[test]
    fn revealed_vemmon_goes_to_the_existing_host_bottom() {
        let reg = Registry::new(vec![
            &CARD,
            &VEMMON_DIGI,
            &VEMMON,
            &UNDER_A,
            &UNDER_B,
            &PLAIN,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-066"]));
        g.players[0].battle.push(inst(5, &["T-A", "T-B"]));
        g.players[0].hand = vec!["BT21-058".into()];
        // Digivolving draws the top filler; Xeno then reveals Vemmon plus the remaining filler.
        g.players[0].deck = vec!["T-PLAIN".into(), "T-VEM".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 5,
            },
            &[Answer::Bool(true)],
        );
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-VEM", "T-A", "T-B", "BT21-058"],
            "the revealed Vemmon is below every existing digivolution card"
        );
    }

    // Negative: playing a non-[Vemmon] Digimon does NOT fire the [All Turns] box.
    #[test]
    fn play_plain_no_trigger() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-066"]));
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no trigger for a non-[Vemmon] play");
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Xeno stays unsuspended"
        );
    }
}
