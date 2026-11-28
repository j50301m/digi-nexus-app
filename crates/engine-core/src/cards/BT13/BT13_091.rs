//! BT13-091 Belphemon: Rage Mode（ベルフェモン：レイジモード） — Digimon / Purple / Lv.6 / DP 14000 / play 14 / Mega / Virus
//! Traits: Demon Lord · Seven Great Demon Lords
//! Digivolve: Purple Lv.5 cost 6
//! [Effect]
//!   [Start of Your Main Phase] Delete all of your opponent's level 5 or lower Digimon. Then, if you
//!     have 6 or fewer cards in your hand, this Digimon gets +3000 DP and gains ＜Security Attack +1＞
//!     for the turn.
//!   [End of Attack][Once Per Turn] By deleting 1 of your other Digimon, unsuspend this Digimon.
//! [Inherited]
//!   [End of Opponent's Turn] If this Digimon is [Belphemon: Sleep Mode], trash the top card of this
//!     Digimon.
//! [Security] (none)
//! Q&A: none.

use crate::card_query::catalog::bt13_091 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_091::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt13_091::UNSUSPEND_PICK;

// [Start of Your Main Phase]: delete all opp Lv≤5; then if hand ≤ 6, self +3000 DP + ＜Sec.A+1＞.
fn start_main(ctx: &Ctx) -> RunResult {
    let first: Vec<Op> = Simultaneous::Delete {
        targets: ctx.all_digimons(Filter::opponent_digimon().max_level(5)),
    }
    .into_ops();
    if first.is_empty() {
        start_main_buff(ctx)
    } else {
        Ok(Outcome::then_sequence(first, |ctx, _| start_main_buff(ctx)))
    }
}

fn start_main_buff(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.hand_len(ctx.controller) <= 6
        && let Some(me) = ctx.self_iid.clone()
    {
        ops.push(Op::ModifyDp {
            iid: me.clone(),
            delta: 3000,
            duration: Duration::ThisTurn,
        });
        ops.push(Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        });
    }
    Ok(Outcome::Sequence(ops))
}

// [End of Attack][OPT]: by deleting 1 of your OTHER Digimon, unsuspend this Digimon.
const END_OF_ATTACK_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&UNSUSPEND_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            let others = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
            if others.is_empty() {
                return Vec::new();
            }
            others
        },
        prompt: &UNSUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

// [Inherited][End of Opponent's Turn]: if the carrier IS [Belphemon: Sleep Mode], trash its top card.
fn inherited_eot_trash_top(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon" = the carrier; its current top must be named [Belphemon: Sleep Mode].
    if !ctx.matches_name(&me, &query::PRINTED_1) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashTopOfStack { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-091",
    name: "ベルフェモン：レイジモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 6,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] By deleting 1 of your other Digimon, unsuspend this Digimon.",
                "【アタック終了時】[ターンに1回]他の自分のデジモン1体を消滅させることで、このデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］消滅我方1隻其他的數碼寶貝，並將此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]可消灭我方的另1只数码宝贝，并将此数码宝贝转换为活跃状态。",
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
                "[Start of Your Main Phase] Delete all of your opponent's level 5 or lower Digimon. Then, if you have 6 or fewer cards in your hand, this Digimon gets +3000 DP and gains ＜Security Attack +1＞ for the turn.",
                "【自分のメインフェイズ開始時】Lv.5以下の相手のデジモン全てを消滅させる。その後、自分の手札が6枚以下なら、このターンの間、このデジモンをDP+3000し、≪セキュリティアタック+1≫を得る。",
                "【我方主要階段開始時】消滅對方全數Lv.5以下的數碼寶貝。之後，若我方手牌6張以下時，在這個回合，此數碼寶貝的DP值+3000，並獲得《安全區攻擊+1》。",
                "【我方的主要阶段开始时】消灭对方所有等级不高于Lv.5的数码宝贝。此后，若我方持有的手牌不多于6张，则本回合中，此数码宝贝的DP＋3000，并获得《安防攻击+1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] If this Digimon is [Belphemon: Sleep Mode], trash the top card of this Digimon.",
                "【相手のターン終了時】このデジモンが「ベルフェモン:スリープモード」なら、このデジモンに重ねられているカードを上から1枚破棄する。",
                "【對方回合結束時】若此數碼寶貝是「貝爾菲獸：睡眠型態」，從上面廢除1張疊放在此數碼寶貝的卡片。",
                "【对方的回合结束时】若此数码宝贝为“贝尔菲兽：沉睡形态”，则丢弃重叠在此数码宝贝最上方的1张卡牌。",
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
                run: |ctx| start_main(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_ATTACK_UNSUSPEND_STAGES,
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_eot_trash_top(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Oppsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SLEEP: CardDef = CardDef {
        number: "T-SLEEP",
        name: "ベルフェモン：スリープモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main]: delete all opp Lv≤5; hand ≤ 6 → self +3000 + ＜Sec.A+1＞.
    #[test]
    fn start_main_mass_delete_and_buff() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-091"]));
        g.players[1].battle.push(inst(20, &["T-OPP5"])); // Lv.5 — deleted
        g.players[1].battle.push(inst(21, &["T-OPP6"])); // Lv.6 — survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // Breeding → Main fires StartOf(Main)
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp Lv.5 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "opp Lv.6 survived"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            17000,
            "14000 + 3000 (hand ≤ 6)"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "gained ＜Security Attack +1＞"
        );
    }

    // [End of Attack][OPT]: delete another Digimon → unsuspend self.
    #[test]
    fn end_of_attack_deletes_other_to_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-091"])); // the attacker (will suspend on attack)
        g.players[0].battle.push(inst(2, &["BT13-091"])); // another Digimon to delete
        g.players[1].security = vec!["T-OPP5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other Digimon was deleted"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(!me.suspended, "Belphemon unsuspended itself");
    }

    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting 1 of your other Digimon" cost was
    // not executed ⇒ this Digimon is NOT unsuspended (it stays suspended from having attacked).
    #[test]
    fn evaded_sacrifice_withholds_the_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP5, &EVADER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-091"]));
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[1].security = vec!["T-OPP5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(
            me.suspended,
            "§15-7-2: the cost was not executed ⇒ no unsuspend"
        );
    }

    // Inherited [End of Opponent's Turn]: a Sleep Mode (over a buried Rage Mode) trashes its top.
    #[test]
    fn inherited_trashes_sleep_top_at_opp_turn_end() {
        let reg = Registry::new(vec![&CARD, &SLEEP, &OPP5]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn (so p0's [End of Opponent's Turn] fires at its end)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        // p0's instance: Rage Mode (carrier of the inherited box) under a Sleep Mode top.
        g.players[0].battle.push(inst(1, &["BT13-091", "T-SLEEP"]));
        g.players[1].battle.push(inst(20, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        // End the opponent's turn (p1 passes).
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT13-091"),
            "the Sleep Mode top was trashed → Rage Mode is the active top again"
        );
    }
}
