use crate::card_query::catalog::ex6_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_063::BARRIER_PICK;
use crate::decision::prompt::catalog::ex6_063::SUSPEND_GATE;

/// "[Angel], [Archangel] or [Three Great Angels] trait" on the played/digivolved card's top.
fn angel_family(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::TRAIT_EXACT_ANGEL)
        || c.matches_trait(&query::TRAIT_EXACT_ARCHANGEL)
        || c.matches_trait(&query::TRAIT_EXACT_3)
}

/// `[Start of Your Main Phase]`/`[On Play]` shared body: 1 of your yellow Digimon gains ＜Barrier＞
/// until the end of your opponent's turn.
fn grant_barrier(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::your_digimon().color(Color::Yellow),
        false,
        &BARRIER_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Barrier,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[Your Turn]` `When::AnyPlayedOrAnyDigivolved`: when one of your Digimon is played or digivolves
/// with an [Angel]/[Archangel]/[Three Great Angels] trait, by suspending this Tamer, gain 1 memory.
const YOUR_TURN_PLAYED_OR_DIGIVOLVED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        // The just-played/digivolved instance + "one of YOUR Digimon" scoping.
        if !your_played_or_digivolved(ctx)
            .into_iter()
            .any(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| angel_family(&d)))
        {
            return false;
        }
        // "by suspending this Tamer" — payable only while this Tamer is unsuspended.
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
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
    number: "EX6-063",
    name: "高石タケル＆八神ヒカリ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Main Phase] [On Play] 1 of your yellow Digimon gains ＜Barrier＞ until the end of your opponent's turn.",
                "【自分のメインフェイズ開始時】【登場時】相手のターン終了まで、黄の自分のデジモン1体は≪防壁≫を得る。",
                "【我方主要階段開始時】【登場時】在對方回合結束前，我方1隻黃色數碼寶貝獲得《壁壘》。",
                "【我方的主要阶段开始时】【登场时】直到对方的回合结束为止，我方的1只黄色数码宝贝获得《屏障》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon is played or digivolves, if that Digimon has the [Angel], [Archangel] or [Three Great Angels] trait, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】自分のデジモンが登場/進化したとき、そのデジモンが特徴に「天使型」/「大天使型」/「三大天使」を持つなら、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】我方數碼寶貝登場/進化時，若該數碼寶貝擁有「天使型」/「大天使型」/「三大天使」特徵，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝拥有“天使型”/“大天使型”/“三大天使”特征，则可将此驯兽师转换为休息状态，并使内存值+1。",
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
                run: |ctx| grant_barrier(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_barrier(ctx),
            },
        ),
        Effect::staged(
            When::AnyPlayedOrAnyDigivolved,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &YOUR_TURN_PLAYED_OR_DIGIVOLVED_STAGES,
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

    // An [Angel] Digimon played from hand — should trigger the [Your Turn] box.
    static ANGEL: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ARCHANGEL],
        ..CardDef::EMPTY
    };
    // A plain yellow Digimon (the ＜Barrier＞ target / a non-Angel play).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase] (effect index 0): the same ＜Barrier＞ grant fires at the phase
    // change.
    #[test]
    fn start_of_main_grants_barrier_to_yellow() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-063"], false)); // the Tamer
        g.players[0].battle.push(inst(2, &["T-PLN"], false)); // the yellow Digimon
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[Answer::Iids(vec![2])]);
        let c = e.committed();
        assert_eq!(c.phase, Phase::Main);
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Barrier),
            "the yellow Digimon gained ＜Barrier＞"
        );
    }

    // [On Play]: a yellow Digimon gains ＜Barrier＞.
    #[test]
    fn on_play_grants_barrier_to_yellow() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-PLN"], false)); // the ＜Barrier＞ target
        g.players[0].hand = vec!["EX6-063".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 2, Property::Barrier),
            "the yellow Digimon gained ＜Barrier＞"
        );
    }

    // [Your Turn]: playing an [Archangel] Digimon → may suspend to gain 1 memory.
    #[test]
    fn playing_angel_suspends_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ANGEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-063"], false)); // T.K.&Kari (Tamer, unsuspended)
        g.players[0].hand = vec!["T-ANG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the suspend gate
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer was suspended (the cost)"
        );
        // memory: 6 - 3 (play ANGEL) + 1 (gain) = 4.
        assert_eq!(c.memory, 4, "gained 1 memory off the [Archangel] play");
    }

    // [Your Turn] negative: playing a NON-Angel Digimon offers nothing.
    #[test]
    fn playing_non_angel_no_trigger() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-063"], false));
        g.players[0].hand = vec!["T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("a non-Angel play must not offer the suspend gate")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the Tamer stays unsuspended — no trigger"
        );
        assert_eq!(c.memory, 3, "only the play cost: 6 - 3 = 3, no gain");
    }

    // [Security]: a checked T.K.&Kari enters the field for free as a Tamer.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"], false)); // attacker
        g.players[0].security = vec![SecCard::down("EX6-063".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["EX6-063".to_string()]),
            "T.K.&Kari entered the field as a Tamer from security"
        );
    }
}
