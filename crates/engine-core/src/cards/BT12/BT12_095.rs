//! BT12-095 Tai Kamiya（八神太一） — Tamer / Black / play 3
//! Traits: (none)
//! [Effect]
//!   [Start of Your Main Phase][On Play] 1 of your Digimon with [Agumon] or [Greymon] in its name
//!     gets +1000 DP and gains ＜Blocker＞ until the end of your opponent's turn.
//!   [Your Turn] When one of your Digimon digivolves into a Digimon with [Greymon] or [Omnimon] in
//!     its name, by suspending this Tamer, gain 1 memory.
//!   [Security] Play this card without paying the cost.
//! [Inherited] (none)
//!
//! References: .

use crate::card_query::catalog::bt12_095 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_095::GRANT_PICK;
use crate::decision::prompt::catalog::bt12_095::SUSPEND_GATE;

/// "your Digimon with [Agumon] or [Greymon] in its name."
fn agumon_or_greymon_targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            ctx.matches_name(iid, &query::NAME_CONTAINS_AGUMON)
                || ctx.matches_name(iid, &query::PRINTED_1)
        })
        .collect()
}

fn grant_blocker_dp(ctx: &Ctx) -> RunResult {
    let targets = agumon_or_greymon_targets(ctx);
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &GRANT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = Duration::UntilNextTurn; // "until the end of your opponent's turn"
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: target.clone(),
            delta: 1000,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Blocker,
            duration: dur,
        },
    ]))
}

const DIGIVOLVE_INTO_GREYMON_OMNIMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Digivolved { iid, .. } = &ctx.event else {
            return false;
        };
        let dgm = iid.clone();
        // "one of YOUR Digimon digivolves into a Digimon with [Greymon]/[Omnimon] in its name" — read
        // the new top (the digivolved-into card).
        if crate::find_instance(ctx.game, &dgm).is_none_or(|(o, _)| o != ctx.controller) {
            return false;
        }
        if !(ctx.matches_name(&dgm, &query::PRINTED_1)
            || ctx.matches_name(&dgm, &query::NAME_CONTAINS_OMNIMON))
        {
            return false;
        }
        // §15-7-2: the suspend cost must be payable.
        if common::is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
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
    number: "BT12-095",
    name: "八神太一",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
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
                "[Start of Your Main Phase][On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase][On Play] 1 of your Digimon with [Agumon] or [Greymon] in its name gets +1000 DP and gains ＜Blocker＞ until the end of your opponent's turn.",
                "【自分のメインフェイズ開始時】【登場時】次の相手のターン終了まで、名称に「アグモン」か「グレイモン」を含む自分のデジモン1体をDP+1000し、≪ブロッカー≫を得る。",
                "【我方主要階段開始時】【登場時】在下一個對方回合結束前，我方1隻名稱包含「亞古獸」或「暴龍獸」的數碼寶貝的DP值+1000，並獲得《格擋》。",
                "【我方的主要阶段开始时】【登场时】直到下个对方的回合结束为止，我方1只名称中包含“亚古兽”或“暴龙兽”的数码宝贝DP+1000，并获得《阻挡者》效果。",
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
                "[Your Turn] When one of your Digimon digivolves into a Digimon with [Greymon] or [Omnimon] in its name, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】自分のデジモンが名称に「グレイモン」か「オメガモン」を含むデジモンに進化したとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】我方數碼寶貝進化成名稱包含「暴龍獸」或「奧米加獸」的數碼寶貝時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方数码宝贝进化成名称中包含“暴龙兽”或“奥米加兽”的数码宝贝时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
                run: |ctx| grant_blocker_dp(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_blocker_dp(ctx),
            },
        ),
        // "When ONE OF YOUR Digimon digivolves …" is an OBSERVER on the Tamer (a different instance
        // from the digivolving Digimon), so it must ride the `WhenYouDigivolve` broadcast sweep —
        // `WhenDigivolving` is subject-keyed to the digivolving instance's OWN box and never reaches
        // this Tamer.
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DIGIVOLVE_INTO_GREYMON_OMNIMON_STAGES,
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

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main]: an Agumon gets +1000 DP and ＜Blocker＞.
    #[test]
    fn start_main_grants_dp_and_blocker() {
        let reg = Registry::new(vec![&CARD, &AGUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-095"]));
        g.players[0].battle.push(on_field(2, &["T-AGU"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000 + 1000,
            "Agumon got +1000 DP"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "Agumon gained ＜Blocker＞"
        );
    }

    // effect[1] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_grants_dp_and_blocker() {
        let reg = Registry::new(vec![&CARD, &AGUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT12-095".into()];
        g.players[0].battle.push(on_field(2, &["T-AGU"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000 + 1000,
            "Agumon got +1000 DP from the [On Play]"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "Agumon gained ＜Blocker＞"
        );
    }

    // [Your Turn] when your Digimon digivolves into a [Greymon]-name → suspend Tamer, gain 1 memory.
    #[test]
    fn digivolve_into_greymon_suspends_and_gains() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &GREYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-095"])); // the Tamer
        g.players[0].battle.push(on_field(2, &["T-AGU"])); // the source
        g.players[0].hand = vec!["T-GREY".into()];
        g.players[0].deck = vec!["T-AGU".into(); 3]; // §8-1-3 draw
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Digivolve into Greymon cost 2 (−2); +1 from the box. The memory net is benefit-only here.
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem - 2 + 1,
            "gained 1 memory on the digivolve"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-PLN"]));
        g.players[0].security = vec!["BT12-095".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-095")),
            "the Tamer played from security for free"
        );
    }
}
