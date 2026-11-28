//! EX11-054 Owen Dreadnought（オーウェン・ドレッドノート） — Tamer / Red / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When your Digimon are played or digivolve, if any of them have the [Reptile] or
//!     [Dragonkin] trait, by suspending this Tamer, ＜Draw 1＞. After, 1 of your Digimon with
//!     ＜Progress＞ gets +3000 DP for the turn.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5908 — the part after "After" ("1 of your ＜Progress＞ Digimon gets +3000 DP") can be
//!   processed ONLY if the "by suspending this Tamer" cost was met; declining the suspend skips it.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_054::DP_PICK;
use crate::decision::prompt::catalog::ex11_054::SUSPEND_GATE;

fn reptile_or_dragonkin(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex11_054::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex11_054::TRAIT_EXACT_2.matches(&d)
}

/// The subject Digimon of the play/digivolve event (the just-played / just-digivolved instance).
fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Turn]
    }
    // "If you have 2 or less memory, set it to 3" — memory read from the controller's perspective.
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const PLAYED_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if !your_played_or_digivolved(ctx).into_iter().any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| reptile_or_dragonkin(&d))
        }) {
            return false;
        }
        // §15-7 "by suspending this Tamer" (fail-closed on already-suspended / can't-suspend).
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
            Ok(Outcome::then_sequence(
                vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }],
                move |ctx, _applied| {
                    let mut ops = Vec::new();
                    // Q5908: "After, 1 of your ＜Progress＞ Digimon gets +3000 DP" rides the paid suspend.
                    // The target set may be empty, so the labeled pick just no-ops then.
                    let progress_cands: Vec<Iid> = ctx
                        .all_digimons(Filter::your_digimon())
                        .into_iter()
                        .filter(|iid| ctx.has_keyword(iid, Property::Progress))
                        .collect();
                    if !progress_cands.is_empty()
                        && let Some(target) = ctx
                            .pick_from_iids_prompt(progress_cands, 1, 1, &DP_PICK)?
                            .first()
                            .cloned()
                    {
                        ops.push(Op::ModifyDp {
                            iid: target,
                            delta: 3000,
                            duration: Duration::ThisTurn,
                        });
                    }
                    Ok(ops_or_nothing(ops))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-054",
    name: "オーウェン・ドレッドノート",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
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
                "[All Turns] When your Digimon are played or digivolve, if any of them have the [Reptile] or [Dragonkin] trait, by suspending this Tamer, ＜Draw 1＞. After, 1 of your Digimon with ＜Progress＞ gets +3000 DP for the turn.",
                "【お互いのターン】自分のデジモンが登場/進化したとき、そのデジモンが特徴に「爬虫類型」/「竜人型」を持つなら、このテイマーをレストさせることで、≪1ドロー≫。さらに、ターン終了まで、≪プログレス≫を持つ自分のデジモン1体をDP+3000。",
                "【雙方回合】我方數碼寶貝登場/進化時，若該數碼寶貝擁有「爬蟲類型」/「龍人型」特徵，使此馴獸師休息，《1抽》。而且，在回合結束前，我方1隻持有《提升》的數碼寶貝的DP值+3000。",
                "【双方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝拥有“爬虫类型”/“龙人型”特征，则可将此驯兽师转换为休息状态，并《抽1张卡》。接着，直到回合结束为止，我方1只拥有《进程》效果的数码宝贝DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::AnyPlayedOrAnyDigivolved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAYED_OR_DIGIVOLVE_STAGES,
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

    // A [Reptile] Digimon that carries ＜Progress＞ (so it can take the +3000 DP).
    static REPT: CardDef = CardDef {
        number: "T-REPT",
        name: "Reptmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::REPTILE],
        properties: &[Property::Progress],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: memory ≤ 2 sets it to 3 (drive the Unsuspend-phase start hook).
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 3;
        g.memory = 2; // ≤ 2 from p0's view
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-054"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Security] (effect index 2): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &REPT]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-REPT"], false));
        g.players[0].security = vec![SecCard::down("EX11-054".into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-054")),
            "Owen entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [All Turns]: playing a [Reptile] Digimon → suspend Owen → Draw 1 + a ＜Progress＞ Digimon gets +3000.
    #[test]
    fn play_reptile_suspends_draws_and_buffs() {
        let reg = Registry::new(vec![&CARD, &REPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // enough to hard-play REPT (cost 4)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-054"], false)); // Owen (unsuspended)
        g.players[0].battle.push(inst(2, &["T-REPT"], false)); // an existing ＜Progress＞ [Reptile]
        g.players[0].hand = vec!["T-REPT".into()]; // the copy we hard-play (fires the box)
        g.players[0].deck = vec!["T-REPT".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut buffed = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(
                        e.game().players[0].deck.len(),
                        2,
                        "Draw resolved before the DP pick"
                    );
                    assert_eq!(
                        e.game().players[0].hand.len(),
                        1,
                        "the drawn card is live at the DP pause"
                    );
                    buffed = true;
                    e.answer_choice(Answer::Iids(vec![2])) // the existing ＜Progress＞ [Reptile] takes +3000
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(buffed, "a ＜Progress＞ Digimon was picked for +3000 DP");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Owen suspended as the cost"
        );
        // The ＜Progress＞ [Reptile] (iid 2, base DP 5000) got +3000 for the turn.
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            8000,
            "＜Progress＞ Digimon at +3000 DP"
        );
    }
}
