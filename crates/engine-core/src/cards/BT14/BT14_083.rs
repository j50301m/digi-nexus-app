//! BT14-083 Joe Kido（城戸丈） — Tamer / Blue / play 3.
//! [Effect] [On Play] Trash any 1 digivolution card of 1 of your opponent's Digimon.
//!   [Your Turn] When a digivolution card of an opponent's Digimon is trashed, by suspending this
//!   Tamer, gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_083::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt14_083::TARGET_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    // Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TARGET_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    // The chosen Digimon's digivolution cards (the stack strictly below the top).
    // The engine builds the pick over the whole pile, face-down cards included (§4-3-2).
    Ok(Outcome::Sequence(vec![Op::TrashChosenDigivolution {
        iid: target,
        count: Declared::Fixed(1),
        digiburst: false,
        selected: None,
    }]))
}

/// `[Your Turn]` — when an OPPONENT's digivolution card is trashed, by suspending this Tamer gain 1.
const OPPONENT_DIGIVOLUTION_TRASHED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::DigivolutionCardTrashed { ref hosts } = ctx.event.clone() else {
            return false;
        };
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        if !hosts
            .iter()
            .any(|(_, facts)| facts.owner == 1 - ctx.controller)
        {
            return false; // "an OPPONENT's Digimon"
        }
        let Some(tamer) = ctx.self_iid.clone() else {
            return false;
        };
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
    number: "BT14-083",
    name: "城戸丈",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Trash any 1 digivolution card of 1 of your opponent's Digimon.",
                "【登場時】相手のデジモン1体の進化元を選んで1枚破棄する。",
                "【登場時】選擇並廢除1張對方1隻數碼寶貝的進化元卡。",
                "【登场时】选择并丢弃对方1只数码宝贝的1张进化源。",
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
                "[Your Turn] When a digivolution card of an opponent's Digimon is trashed, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】相手のデジモンの進化元が破棄されたとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】對方數碼寶貝的進化元被廢除時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当对方数码宝贝的进化源被丢弃时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::DigivolutionCardTrashed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &OPPONENT_DIGIVOLUTION_TRASHED_STAGES,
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

    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Topfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: trash a digivolution card of an opponent's Digimon — and the [Your Turn] reactor
    // fires on it (same turn), so suspending Joe gains 1 memory.
    #[test]
    fn on_play_trashes_opp_dvc_and_reactor_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TOP5, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT14-083".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-UNDER", "T-TOP5"], false)); // opp Digimon w/ 1 dvc
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend Joe to gain 1
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-UNDER"),
            "opp digivolution card trashed"
        );
        // memory 5 − 3 (Joe Kido play cost) + 1 (Joe reactor) = 3; Joe is suspended (the cost).
        assert_eq!(c.memory, 3, "+1 from the reactor on the [On Play] trash");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT14-083") && i.suspended),
            "Joe Kido suspended as the cost"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK83",
        name: "Attackmon83",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [Security]: play Joe Kido for free.
    #[test]
    fn security_plays_joe_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        g.players[1].battle.push(inst(1, &["T-ATK83"], false));
        g.players[0].security = vec!["BT14-083".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Joe's [On Play]: the bare attacker is still offered (Q2007); nothing to trash.
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![1]);
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT14-083")),
            "Joe Kido played from security for free"
        );
    }
}
