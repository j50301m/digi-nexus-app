//! EX11-057 Suzune Kazuki（輝月涼音） — Tamer / Blue,Yellow / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [On Play] For each of your [Ice-Snow] trait Digimon, trash any 1 digivolution card from your
//!     opponent's Digimon.
//!   [All Turns] When effects trash digivolution cards from your opponent's Digimon, by suspending
//!     this Tamer, gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! (no official Q&A)
//!
//! - effect[3] `[Security]`: play this Tamer for free.
//!
//! References: §15-7, §15-8-3, §4-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_057::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex11_057::TRASH_PICK;

/// The "[Ice-Snow] trait Digimon" predicate (a controller-side count).
fn ice_snow(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex11_057::TRAIT_EXACT_1.matches(&d)
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn on_play_trash_per_ice_snow(ctx: &Ctx) -> RunResult {
    // "For each of your [Ice-Snow] trait Digimon" — count them (snapshot before trashing).
    let count = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| ice_snow(&d)))
        .count();
    if count == 0 {
        return Ok(Outcome::Nothing);
    }
    // "trash any 1 digivolution card from your opponent's Digimon" ×count — a mass label-only pick
    // over every opponent under-card (helper caps at what's available; empty → no-op).
    let ops = trash_any_n_dv_under_opponent(ctx, count, &TRASH_PICK)?;
    Ok(Outcome::Sequence(ops))
}

const OPP_DIGIVOLUTION_TRASHED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::DigivolutionCardTrashed { ref hosts } = ctx.event.clone() else {
            return false;
        };
        if !hosts
            .iter()
            .any(|(_, facts)| facts.owner == 1 - ctx.controller)
        {
            return false; // "from your OPPONENT's Digimon"
        }
        let Some(tamer) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed on an already-suspended / can't-suspend Tamer.
        if is_suspended(ctx.game, &tamer) || ctx.restricted(&tamer, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-057",
    name: "輝月涼音",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Yellow],
    play_cost: CardNumber::new(4),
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
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] For each of your [Ice-Snow] trait Digimon, trash any 1 digivolution card from your opponent's Digimon.",
                "【登場時】特徴に「氷雪型」を持つ自分のデジモン1体ごとに、相手のデジモンの進化元を選んで1枚破棄する。",
                "【登場時】我方每有1隻擁有「冰雪型」特徵的數碼寶貝，選擇並廢除1張對方數碼寶貝的進化元卡。",
                "【登场时】我方场上每存在1只拥有“冰雪型”特征的数码宝贝，选择并丢弃对方数码宝贝的1张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When effects trash digivolution cards from your opponent's Digimon, by suspending this Tamer, gain 1 memory.",
                "【お互いのターン】相手のデジモンの進化元が効果で破棄されたとき、このテイマーをレストさせることで、メモリー+1。",
                "【雙方回合】對方的數碼寶貝進化元因效果被廢除時，使此馴獸師休息，記憶體+1。",
                "【双方的回合】当对方数码宝贝的进化源因效果被丢弃时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_trash_per_ice_snow(ctx),
            },
        ),
        Effect::staged(
            When::DigivolutionCardTrashed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &OPP_DIGIVOLUTION_TRASHED_STAGES,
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

    static ICE: CardDef = CardDef {
        number: "T-ICE",
        name: "アイスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase] (effect index 0): gain 1 memory, but only while the opponent has a
    // Digimon.
    #[test]
    fn start_of_main_gains_only_with_an_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &ICE, &OPP_TOP]);
        let setup = |opp_has: bool| {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding; // advancing out of Breeding opens Main
            g.turn_count = 4;
            g.memory = 3;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["EX11-057"], false));
            if opp_has {
                g.players[1].battle.push(inst(10, &["T-OTOP"], false));
            }
            g
        };
        let mut e = Engine::new(setup(true), &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(
            e.committed().memory,
            4,
            "opponent has a Digimon → +1 memory"
        );
        let mut e = Engine::new(setup(false), &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 3, "no opponent Digimon → no gain");
    }

    // [Security] (effect index 3): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-OTOP"], false));
        g.players[0].security = vec![SecCard::down("EX11-057".into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-057")),
            "Suzune entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [On Play]: 1 [Ice-Snow] Digimon on the field → trash 1 opponent digivolution card.
    #[test]
    fn on_play_trashes_one_per_ice_snow() {
        let reg = Registry::new(vec![&CARD, &ICE, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ICE"], false)); // 1 [Ice-Snow] Digimon
        // The opponent's Digimon with one under-card (T-OUND under T-OTOP).
        g.players[1]
            .battle
            .push(inst(10, &["T-OUND", "T-OTOP"], false));
        g.players[0].hand = vec!["EX11-057".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp survives");
        assert_eq!(
            opp.stack(),
            vec!["T-OTOP".to_string()],
            "the 1 under-card was trashed"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OUND".to_string()),
            "trashed to opponent trash"
        );
    }

    // [All Turns]: an opponent digivolution card is trashed → suspend Suzune → gain 1 memory.
    #[test]
    fn opponent_dv_trashed_suspends_and_gains() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-057"], false)); // Suzune (unsuspended)
        g.players[1].battle.push(inst(2, &[OPP_TOP.number], false));
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-057".into()),
            0,
            crate::LiveEvent::DigivolutionCardTrashed {
                hosts: vec![(2, crate::CardAtEvent::capture(&g, &reg, 2).expect("host"))],
            }, // the OPPONENT's under-card was trashed
            When::DigivolutionCardTrashed,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[2].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "Suzune suspended"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::GainMemory { delta: 1, .. })),
                    "gained 1 memory"
                );
            }
            other => panic!("expected suspend + gain memory, got {other:?}"),
        }
    }

    // Negative: trashing one of YOUR OWN digivolution cards does NOT fire (opponent-side only).
    #[test]
    fn own_dv_trashed_no_trigger() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-057"], false));
        g.players[0].battle.push(inst(2, &[OPP_TOP.number], false));
        let answers: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-057".into()),
            0,
            crate::LiveEvent::DigivolutionCardTrashed {
                hosts: vec![(2, crate::CardAtEvent::capture(&g, &reg, 2).expect("host"))],
            }, // YOUR OWN under-card
            When::DigivolutionCardTrashed,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[2].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "trashing your own digivolution card does not trigger this box"
        );
    }
}
