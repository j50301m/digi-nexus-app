//! EX4-063 Henry Wong & Shu-Chong Wong（李健良＆李小春） — Tamer / Green·Yellow / play cost 4.
//! [Effect]
//!   [Start of Your Main Phase] If you have 1 or fewer Digimon in play, you may play 1 [Terriermon]
//!     or [Lopmon] from your hand without paying the cost. Digimon played by this effect can't
//!     digivolve and are deleted at the next end of your opponent's turn.
//!   [Your Turn] When one of your Digimon with [Terriermon] or [Lopmon] in its digivolution cards
//!     would digivolve, by suspending this Tamer, reduce the digivolution cost by 1.
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5724 — the played Digimon is deleted ONLY at the end of the opponent's FIRST turn after it
//!   was played (a later prevention stops it on subsequent turns); if not deleted it is still
//!   prevented from digivolving. Q5725 — the end-of-turn delete and any end-of-turn trigger resolve
//!   simultaneously (turn player chooses the order).

use crate::card_query::catalog::ex4_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_063::PLAY_GATE;
use crate::decision::prompt::catalog::ex4_063::REDUCE_GATE;

/// "[Terriermon] or [Lopmon]" — §2-3-1-2 EXACT names (`name_is`, so an `also_named` holder such
/// as "Terriermon Assistant" qualifies; "Lopmon (X Antibody)" does NOT — its suffix is part of
/// the printed name, and §2-3-1-4 covers `ACE` only).
fn terriermon_or_lopmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::PRINTED_1.matches(&d) || query::PRINTED_2.matches(&d))
}

/// Whether `iid` has a [Terriermon]/[Lopmon] digivolution card (under the top).
fn has_terriermon_lopmon_under(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| terriermon_or_lopmon(d))
}

fn start_of_main_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    // "If you have 1 or fewer Digimon in play".
    if ctx.all_digimons(Filter::your_digimon()).len() > 1 {
        return Ok(Outcome::Nothing);
    }
    let play =
        play_one_card_from_zones_gated(ctx, &[Zone::Hand], terriermon_or_lopmon, &PLAY_GATE)?;
    let Outcome::Sequence(ops) = play else {
        return Ok(Outcome::Nothing);
    };
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // The riders bind to the instance the play REALLY created (`applied.played()`), so a play the
    // board blocked leaves nothing to restrict or schedule.
    Ok(Outcome::then_sequence(ops, |ctx, applied| {
        let Some(played_iid) = applied.played().first().cloned() else {
            return Ok(Outcome::Nothing);
        };
        // Q5724: the first deletion attempt is consumed; the digivolution restriction remains.
        Ok(Outcome::Sequence(vec![
            Op::Restrict {
                iid: played_iid.clone(),
                restriction: Restriction::Digivolve,
                duration: Duration::Permanent,
            },
            Op::ScheduleFutureLeave {
                repeat: false,
                iid: played_iid,
                when_turn_count: ctx.game.turn_count(),
                kind: FutureLeaveKind::Delete,
                at: FutureLeaveAt::OpponentTurnEnd,
            },
        ]))
    }))
}

static DIGIVOLVE_DISCOUNT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        // "a Digimon with [Terriermon]/[Lopmon] in its digivolution cards".
        if !ctx
            .digivolving_digimon_sources()
            .iter()
            .any(|source| has_terriermon_lopmon_under(ctx, source.clone()))
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&REDUCE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(1)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX4-063",
    name: "李健良＆李小春",
    card_type: CardType::Tamer,
    colors: &[Color::Green, Color::Yellow],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Main Phase] If you have 1 or fewer Digimon in play, you may play 1 [Terriermon] or [Lopmon] from your hand without paying the cost. Digimon played by this effect can't digivolve and are deleted at the next end of your opponent’s turn.",
                "【自分のメインフェイズ開始時】自分のデジモンが1体以下なら、自分の手札から「テリアモン」か「ロップモン」1枚をコストを支払わずに登場できる。この効果で登場したデジモンは進化できず、次の相手のターン終了時に消滅する。",
                "【我方主要階段開始時】若我方數碼寶貝在1隻以下，從我方手牌中1張「大耳獸」或「黑大耳獸」不需耗費消耗值即可登場。以此效果登場的數碼寶貝無法進化，並在下一個對方回合結束時消滅。",
                "【我方的主要阶段开始时】若我方场上存在的数码宝贝不多于1只，则可以从我方的手牌中不支付费用登场1张“梗犬兽”或“垂耳兔兽”。通过此效果登场的数码宝贝无法进化，在下个对方的回合结束时消灭。",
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
                "[Your Turn] When one of your Digimon with [Terriermon] or [Lopmon] in its digivolution cards would digivolve, by suspending this Tamer, reduce the digivolution cost by 1.",
                "【自分のターン】進化元に「テリアモン」か「ロップモン」を持つ自分のデジモンが進化するとき、このテイマーをレストさせることで、支払う進化コスト-1。",
                "【我方回合】我方進化元有「大耳獸」或「黑大耳獸」的數碼寶貝進化時，使此馴獸師休息，耗費進化消耗值-1。",
                "【我方的回合】当我方进化源中存在“梗犬兽”或“垂耳兔兽”的数码宝贝将要进化时，可将此驯兽师转换为休息状态，并使需支付的进化费用-1。",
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
                run: |ctx| start_of_main_play(ctx),
            },
        ),
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DIGIVOLVE_DISCOUNT_STAGES,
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

    static TERRIERMON: CardDef = CardDef {
        number: "T-TERR",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A green Lv.4 in hand the played Terriermon could (but for the lock) digivolve into.
    static GARGOMON: CardDef = CardDef {
        number: "T-GARG",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase] with ≤1 Digimon: play a [Terriermon] for free; it gets the
    // can't-digivolve restriction and a scheduled end-of-opponent-turn deletion.
    // A plain attacker whose security check reveals the Tamer below.
    static SEC_ATK: CardDef = CardDef {
        number: "T-SATK",
        name: "Secattackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [Security] (effect index 2): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &SEC_ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[1].battle.push(inst(9, &["T-SATK"], false));
        g.players[0].deck = vec!["T-SATK".into(); 3];
        g.players[0].security = vec![SecCard::down("EX4-063".into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-063")),
            "Henry Wong & Shu-Chong Wong entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
    }

    #[test]
    fn start_of_main_plays_terriermon_locked_and_scheduled() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &GARGOMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX4-063"], false)); // Tamer (not a Digimon)
        g.players[0].hand = vec!["T-TERR".into()];
        let mut e = Engine::new(g, &reg);
        // Advance to the Main phase → [Start of Your Main Phase] fires.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The play "you may" pick (which [Terriermon] to play) needs an index answer.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // accept the play gate
            };
        }
        let c = e.committed();
        let played_iid = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["T-TERR".to_string()])
            .expect("Terriermon played for free")
            .iid;
        assert!(
            crate::state::restriction_active(c, &reg, played_iid, Restriction::Digivolve),
            "the played Terriermon can't digivolve"
        );
        assert!(
            c.pending_future_leaves.iter().any(|f| f.iid == played_iid),
            "a future deletion was scheduled for the played Digimon"
        );
    }

    // "[Terriermon]"/"[Lopmon]" are §2-3-1-2 BARE brackets, so the real BT16-067
    // "Lopmon (X Antibody)" is NOT a [Lopmon]. Holding only the X form is holding no candidate, so
    // the [Start of Your Main Phase] play never happens. Uses the REAL registry entry, so re-adding
    // its `also_named` turns this red.
    #[test]
    fn lopmon_x_antibody_is_not_a_bare_bracket_lopmon() {
        use crate::cards::card_bt16_067::CARD as LOPMON_X;
        // Engine first, so a re-implanted alias fails HERE (on observable behaviour)
        // instead of short-circuiting on the name assertions moved below.
        let reg = Registry::new(vec![&CARD, &LOPMON_X, &TERRIERMON, &GARGOMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX4-063"], false));
        g.players[0].hand = vec!["BT16-067".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
        assert_eq!(r, StepResult::Idle, "no pick was left pending");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT16-067"),
            "the X form stayed in hand — it is not a [Lopmon]"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-067")),
            "and nothing was free-played"
        );

        assert!(
            !crate::test_name_is(&LOPMON_X, "ロップモン"),
            "exact name does not match"
        );
        assert!(
            crate::test_name_contains(&LOPMON_X, "ロップモン"),
            "but §2-3-1-3 still would"
        );
        assert!(
            !terriermon_or_lopmon(LiveCard::loose(&LOPMON_X)),
            "so this card's free-play filter rejects it"
        );
        assert!(
            terriermon_or_lopmon(LiveCard::loose(&TERRIERMON)),
            "a plain [Terriermon] still qualifies"
        );
    }

    // [Your Turn] WouldDigivolve: a source with a [Terriermon] digivolution card digivolving → the
    // Tamer offers "suspend to reduce by 1"; paying it cuts the cost and suspends the Tamer.
    // A Lv.5 green hand target (line: green Lv.4 cost 3).
    static RAPID: CardDef = CardDef {
        number: "T-RAPID",
        name: "ラピッドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn digivolve_discount_suspends_tamer_to_cut_one() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &GARGOMON, &RAPID, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        // A source (Gargomon over a Terriermon digivolution card) that will digivolve.
        g.players[0]
            .battle
            .push(inst(1, &["T-TERR", "T-GARG"], false));
        g.players[0].battle.push(inst(5, &["EX4-063"], false)); // the Tamer reducer
        g.players[0].hand = vec!["T-RAPID".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the reduce gate
        }
        let c = e.committed();
        assert_eq!(c.memory, 8 - 2, "3 − 1 = 2 paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }
}
