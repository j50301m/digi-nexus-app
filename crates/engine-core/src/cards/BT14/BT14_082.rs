//! BT14-082 Tai Kamiya（八神太一） — Tamer / Red / play 3.
//! [Effect] [Start of Your Main Phase] 1 of your Digimon with the [Vaccine] trait gets +2000 DP for
//!   the turn.
//!   [Your Turn] When a card is removed from your opponent's security stack, by suspending this
//!   Tamer, gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q2455 — during a security check the [Your Turn] reactor activates AFTER the revealed card's
//!   [Security] effect (and, for a Digimon, before the Security-Digimon battle).
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_082::BUFF_PICK;
use crate::decision::prompt::catalog::bt14_082::SUSPEND_GATE;

/// "1 of your Digimon with the [Vaccine] trait" — Vaccine printed as the ATTRIBUTE (referenced by
/// "[Vaccine] trait"), or a rule-trait-granted [Vaccine].
fn vaccine_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt14_082::TRAIT_EXACT_1.matches(&d)
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of Your Main Phase]
    }
    // Build the [Vaccine] candidate iids (Filter can't express attribute-or-trait, so build manually).
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| vaccine_digimon(&d))
        })
        .collect();
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &BUFF_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

const ON_OPP_SECURITY_REMOVED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
            return false;
        };
        // "your OPPONENT's security stack."
        if !players.contains(&(1 - ctx.controller)) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7: suspend-self cost — unavailable if already suspended / can't suspend / declined.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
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
    number: "BT14-082",
    name: "八神太一",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] 1 of your Digimon with the [Vaccine] trait gets +2000 DP for the turn.",
                "【自分のメインフェイズ開始時】ターン終了まで、特徴に「ワクチン種」を持つ自分のデジモン1体をDP+2000。",
                "【我方主要階段開始時】在回合結束前，我方1隻擁有「疫苗種」特徵的數碼寶貝的DP值+2000。",
                "【我方的主要阶段开始时】直到回合结束为止，我方1只拥有“疫苗种”特征的数码宝贝DP+2000。",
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
                "[Your Turn] When a card is removed from your opponent's security stack, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】相手のセキュリティが減ったとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】對方安全區卡片減少時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当对方的安防卡牌减少时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_OPP_SECURITY_REMOVED_STAGES,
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

    static VAC: CardDef = CardDef {
        number: "T-VAC",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        attribute: Attribute::Vaccine,
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase]: a [Vaccine] Digimon gets +2000 DP for the turn.
    #[test]
    fn start_of_main_buffs_vaccine_digimon() {
        let reg = Registry::new(vec![&CARD, &VAC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-082"], false)); // Tai
        g.players[0].battle.push(inst(2, &["T-VAC"], false)); // the [Vaccine] Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // Breeding → Main fires StartOf(Main)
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            effective_dp(c, &reg, 2),
            5000 + 2000,
            "[Vaccine] Digimon got +2000 DP"
        );
    }

    // [Security]: play Tai for free.
    #[test]
    fn security_plays_tai_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        g.players[1].battle.push(inst(1, &["T-FILL"], false));
        g.players[0].security = vec!["BT14-082".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT14-082")),
            "Tai played from security for free"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK82",
        name: "Attackmon82",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [Your Turn]: attacking the opponent player removes 1 of their security cards → by suspending
    // Tai (the reactor's cost), gain 1 memory.
    #[test]
    fn opp_security_removed_by_own_attack_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT14-082"], false)); // Tai
        g.players[0].battle.push(inst(2, &["T-ATK82"], false)); // the attacker
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // suspend Tai to gain 1
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Tai suspended as the cost"
        );
        assert_eq!(c.memory, 6, "+1 from the opp-security-removed reactor");
    }
}
