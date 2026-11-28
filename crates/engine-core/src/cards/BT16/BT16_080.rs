//! BT16-080 Shroudmon（シュラウドモン） — Digimon / Purple·Yellow / Lv.6 / DP 13000 / play 13 / digivolve Purple·Yellow
//!   5 from Lv.5 / Mega / Virus / [Wizard].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Pulsemon] in text: Cost 5
//!         [When Digivolving] [End of Attack] [Once Per Turn] If you have 3 or more security cards,
//!           1 of your opponent's Digimon gets -7000 DP for the turn. If you have 3 or fewer, delete
//!           1 of their unsuspended Digimon.
//!         [All Turns] When this Digimon would leave the battle area by an opponent's effect, if you
//!           have 3 or more security cards, by trashing the top card of your security stack, prevent
//!           it from leaving.
//!         [On Deletion] ＜Recovery +1 (Deck)＞ until there are 3 cards in your security stack.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2666 — with EXACTLY 3 security, BOTH halves of the [When Digivolving][End of Attack] box fire.
//!      Q2667 — the [On Deletion] ＜Recovery＞ repeats until there are 3 security cards (no-op if
//!              already 3+).
//!
//! - effect[0]/[1] `[When Digivolving]`/`[End of Attack]` (same `run`, `[Once Per Turn]`): TWO
//!   INDEPENDENT sec-count branches (Q2666 — at exactly 3 BOTH run): if 3+ sec → 1 opponent Digimon
//!   -7000 DP for the turn; if ≤3 sec → delete 1 of their UNSUSPENDED Digimon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_080::DELETE_UNSUSPENDED;
use crate::decision::prompt::catalog::bt16_080::MINUS_7000;
use crate::decision::prompt::catalog::bt16_080::PREVENT_GATE;

/// `[When Digivolving]`/`[End of Attack]`: TWO INDEPENDENT sec-count branches (Q2666 — at exactly 3
/// BOTH run): 3+ → 1 opponent Digimon -7000 DP for the turn; ≤3 → delete 1 of their UNSUSPENDED.
fn sec_count_box(ctx: &Ctx) -> RunResult {
    let sec = ctx.game.security_len(ctx.controller);
    let mut ops = Vec::new();
    if sec >= 3
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_7000)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -7000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        return delete_unsuspended(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        delete_unsuspended(ctx)
    }))
}

fn delete_unsuspended(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.security_len(ctx.controller) <= 3
        && let Some(target) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().suspended(false),
            false,
            &DELETE_UNSUSPENDED,
        )?
    {
        ops.push(Op::Delete { iid: target });
    }
    Ok(ops_or_nothing(ops))
}

/// `[All Turns]` self-leave prevent: when THIS Digimon would leave the battle area by an opponent's
/// effect and you have 3+ security, pay "trash the top card of your security stack" to prevent it.
static LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        // The leaver must be THIS Digimon.
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false;
        }
        // "by an opponent's effect" — only when the leave IS caused by the controller's opponent.
        if by_player != Some(1 - ctx.controller) {
            return false;
        }
        // "if you have 3 or more security cards" — gate + the §15-7 cost (trash the security top) needs ≥1.
        let sec = ctx.game.security_len(ctx.controller);
        if sec < 3 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

/// `[On Deletion]` ＜Recovery (Deck)＞ until there are 3 security cards (Q2667 — no-op at 3+).
fn on_deletion_recover(ctx: &Ctx) -> RunResult {
    let sec = ctx.game.security_len(ctx.controller);
    let need = 3usize.saturating_sub(sec);
    if need == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: need as u8,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-080",
    name: "シュラウドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // Printed Purple·Yellow Lv.5 cost-5 = TWO single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // Lv.5 w/[Pulsemon] in text: Cost 5 (`in_text`).
        DigivolveReq {
            level: Some(5),
            cost: 5,
            in_text: Some(TextToken::Pulsemon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [End of Attack] [Once Per Turn]",
                "【進化時】【アタック終了時】[ターンに1回]",
                "【進化時】【攻擊結束時】［每回合1次］",
                "【进化时】【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [End of Attack] [Once Per Turn] If you have 3 or more security cards, 1 of your opponent's Digimon gets -7000 DP for the turn. If you have 3 or fewer, delete 1 of their unsuspended Digimon.",
                "【進化時】【アタック終了時】[ターンに1回]自分のセキュリティが3枚以上なら、ターン終了まで、相手のデジモン1体をDP-7000。自分のセキュリティが3枚以下なら、アクティブ状態の相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊結束時】［每回合1次］若我方安全區卡片有3張以上，在回合結束前，對方1隻數碼寶貝的DP值-7000。若我方安全區卡片在3張以下，消滅對方1隻活動狀態的數碼寶貝。",
                "【进化时】【攻击结束时】[每回合1次]若我方持有3张或更多的安防卡牌，则直到回合结束为止，对方1只数码宝贝的DP-7000。若我方持有的安防卡牌不多于3张，则消灭对方1只活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Recovery +1 (Deck)＞ until there are 3 cards in your security stack.",
                "【消滅時】自分のセキュリティが3枚になるように、≪リカバリー+1《デッキ》≫。",
                "【消滅時】《復活+1《卡組》》，使我方安全區卡片有3張。",
                "【消灭时】《恢复+1〈卡组〉》直到我方安防卡牌变为3张。",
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
                "[All Turns] When this Digimon would leave the battle area by an opponent's effect, if you have 3 or more security cards, by trashing the top card of your security stack, prevent it from leaving.",
                "【お互いのターン】相手の効果でこのデジモンがバトルエリアを離れるとき、自分のセキュリティが3枚以上なら、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】此數碼寶貝因對方的效果離開戰鬥區時，若我方安全區卡片有3張以上，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】当此数码宝贝因对方的效果将要离开战斗区时，若我方持有3张或更多的安防卡牌，则可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| sec_count_box(ctx),
        };
        &[
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::EndOfAttack),
            Effect::staged(
                When::WouldLeave,
                StagedEffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &LEAVE_PREVENT_STAGES,
                },
            ),
            Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| on_deletion_recover(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC_LV5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // An opponent Option that returns iid 1 (Shroudmon) to its owner's hand — a non-your-effect leave.
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncermon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(1),
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving] at EXACTLY 3 security → BOTH: -7000 DP AND delete an unsuspended opp.
    #[test]
    fn exactly_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &SRC_LV5, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SRC5"], false)); // Lv.5 Purple source
        g.players[0].hand = vec!["BT16-080".into()];
        g.players[1].battle.push(inst(8, &["T-OPP"], false)); // -7000 target (unsuspended)
        g.players[1].battle.push(inst(9, &["T-OPP"], false)); // delete target (unsuspended)
        g.players[0].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&MINUS_7000) =>
                {
                    e.answer_choice(Answer::Iids(vec![8]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 8),
                        1000,
                        "the first DP step precedes this choice"
                    );
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 8),
            1000,
            "8000 - 7000 (3+ branch)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "unsuspended opp deleted (≤3 branch)"
        );
    }

    // [All Turns] self-leave prevent: opp bounces Shroudmon, you have 3+ sec → pay (trash sec), prevented.
    #[test]
    fn prevents_own_leave_by_trashing_security() {
        let reg = Registry::new(vec![&CARD, &SRC_LV5, &FILLER, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts on their turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-SRC5", "BT16-080"], false)); // Shroudmon on top (iid 1)
        g.players[0].security = vec!["T-FILL".into(); 4]; // 3+ → can pay
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay: trash security top to prevent
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shroudmon did NOT leave"
        );
        assert_eq!(
            c.players[0].security.len(),
            3,
            "paid: trashed 1 security top"
        );
    }

    // [All Turns] self-leave prevent NOT offered with <3 security (opp bounce succeeds).
    #[test]
    fn no_prevent_below_three_security() {
        let reg = Registry::new(vec![&CARD, &SRC_LV5, &FILLER, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-SRC5", "BT16-080"], false));
        g.players[0].security = vec!["T-FILL".into(); 2]; // <3 → no offer
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut any_gate = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(!any_gate, "no prevent offer below 3 security");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shroudmon left (bounced)"
        );
    }

    // [On Deletion] ＜Recovery (Deck)＞ until 3 security (Q2667): from 1 → recover up to 3.
    #[test]
    fn on_deletion_recovers_until_three_security() {
        let reg = Registry::new(vec![&CARD, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-080"], false));
        g.players[0].security = vec!["T-FILL".into()]; // 1 → recover up to 3
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shroudmon was deleted"
        );
        assert_eq!(
            c.players[0].security.len(),
            3,
            "recovered from 1 up to 3 security"
        );
    }

    // A self-Option that deletes the controller's own iid 1 (to drive Shroudmon's [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    // box1 [End of Attack] at EXACTLY 3 security → BOTH: -7000 DP AND delete an unsuspended opp.
    #[test]
    fn end_of_attack_exactly_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-080"], false)); // unsuspended attacker
        g.players[1].battle.push(inst(8, &["T-OPP"], false)); // -7000 target
        g.players[1].battle.push(inst(9, &["T-OPP"], false)); // delete target
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()]; // survive the attack past [End of Attack]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&MINUS_7000) =>
                {
                    e.answer_choice(Answer::Iids(vec![8]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 8),
                        1000,
                        "the first DP step precedes this choice"
                    );
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 8),
            1000,
            "8000 - 7000 (3+ branch)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "unsuspended opp deleted (≤3 branch)"
        );
    }
}
