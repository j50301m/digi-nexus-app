//! BT21-086 Marcus Damon（大門大） — Tamer / Yellow·Red / play cost 4 / [Hero].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [On Play] 1 of your [Marcus Damon]s may suspend.
//!   [All Turns] [Once Per Turn] When this Tamer suspends, 1 of your Digimon gains ＜Piercing＞ and
//!     +3000 DP for the turn. Then, 1 of your opponent's Digimon gets -3000 DP for the turn.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: (no official Q&A)
//!
//! - effect[0] `[Start of Your Main Phase]` (turn-player-only): if the opponent has ≥1 Digimon, +1 memory.
//!
//! - effect[3] `[Security]`: play this Tamer for free.
//!
//! References: §4-13.

use crate::card_query::catalog::bt21_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_086::BUFF_PICK;
use crate::decision::prompt::catalog::bt21_086::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt21_086::ON_PLAY_GATE;
use crate::decision::prompt::catalog::bt21_086::ON_PLAY_PICK;

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// "1 of your [Marcus Damon]s may suspend."
fn on_play_suspend_marcus(ctx: &ActivationCtx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| {
            !i.suspended()
                && top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_tamer() && d.matches_name(&query::NAME_EXACT_1))
        })
        .map(|i| i.iid())
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&ON_PLAY_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &ON_PLAY_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns] [Once Per Turn]` when THIS Tamer suspends.
fn on_this_suspends(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Tamer suspends"
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? else {
        return debuff_opponent(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![
            Op::GrantKeyword {
                targets: vec![target.clone()],
                keyword: Kw::Piercing,
                duration: Duration::ThisTurn,
            },
            Op::ModifyDp {
                iid: target,
                delta: 3000,
                duration: Duration::ThisTurn,
            },
        ],
        |ctx, _| debuff_opponent(ctx),
    ))
}

fn debuff_opponent(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-086",
    name: "大門大",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow, Color::Red],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::HERO],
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] 1 of your [Marcus Damon]s may suspend.",
                "【登場時】自分の「大門大」1体をレストできる。",
                "【登場時】我方1隻「大門大」可以休息。",
                "【登场时】可以将我方场上的1张“大门大”转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Tamer suspends, 1 of your Digimon gains ＜Piercing＞ and +3000 DP for the turn. Then, 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【お互いのターン】[ターンに1回]このテイマーがレストしたとき、ターン終了まで、自分のデジモン1体は≪貫通≫を得て、DP+3000。その後、ターン終了まで、相手のデジモン1体をDP-3000。",
                "【雙方回合】［每回合1次］此馴獸師休息時，在回合結束前，我方1隻數碼寶貝獲得《貫通》、DP值+3000。之後，在回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【双方的回合】[每回合1次]当此驯兽师转换为休息状态时，直到回合结束为止，我方的1只数码宝贝获得《贯通》效果，且DP+3000。此后，直到回合结束为止，对方1只数码宝贝的DP-3000。",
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
                run: |ctx| on_play_suspend_marcus(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_this_suspends(ctx),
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

    static YOURS: CardDef = CardDef {
        number: "T-YOURS",
        name: "Yoursmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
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

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires StartOf(Main)
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-086"], false));
        g.players[1].battle.push(inst(2, &["T-OPP"], false));
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory - mem_before, 1, "+1 memory");
    }

    // [On Play]: suspend this Marcus → the suspend trigger grants ＜Piercing＞ + +3000 DP to a friendly
    // Digimon and -3000 DP to an opponent Digimon (all for the turn).
    #[test]
    fn on_play_suspend_fires_buff_and_debuff() {
        let reg = Registry::new(vec![&CARD, &YOURS, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-YOURS"], false));
        g.players[1].battle.push(inst(3, &["T-OPP"], false));
        g.players[0].hand = vec!["BT21-086".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // pick the friendly Digimon (iid 2) for the buff, the opponent (iid 3) for the debuff.
                    let pick = if options.contains(&2) { 2 } else { options[0] };
                    if options.contains(&3) {
                        assert_eq!(
                            crate::effective_dp(e.game(), &reg, 2),
                            4000 + 3000,
                            "the opponent is selected after the friendly grant applied"
                        );
                    }
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some("BT21-086"))
                .is_some_and(|i| i.suspended),
            "Marcus suspended via [On Play]"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Piercing),
            "friendly gained ＜Piercing＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            4000 + 3000,
            "friendly +3000 DP"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 3),
            5000 - 3000,
            "opponent -3000 DP"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-OPP"], false));
        g.players[0].security = vec!["BT21-086".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-086")),
            "Marcus Damon played from security for free"
        );
    }
}
