//! BT11-040 Sukamon（スカモン） — Yellow/Black Digimon, Lv.4, DP 1000, play cost 3, Champion, [Abnormal], Virus.
//! Digivolve: Yellow/Black Lv.3: Cost 2.
//! Effect: [On Deletion] Reveal the top 3 cards of your deck. Add 1 card with [Chuumon], [Sukamon],
//!           or [Etemon] in its name among them to your hand. Trash the rest.
//! Inherited: [All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with
//!           [Sukamon] in its name, prevent that deletion.
//! Security: (none)
//!
//! - digivolve: the printed Yellow/Black Lv.3 cost 2 line authored as TWO single-colour OR lines.
//!
//! References: Q2073, Q2074, §15-8-5.

use crate::card_query::catalog::bt11_040 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_040::DELETE_COST_PICK;
use crate::decision::prompt::catalog::bt11_040::PREVENT_GATE;

/// "1 card with [Chuumon], [Sukamon], or [Etemon] in its name" — the reveal-add predicate.
fn chuumon_sukamon_etemon(c: &impl CardFacts) -> bool {
    c.matches_name(&query::NAME_CONTAINS_1)
        || c.matches_name(&query::PRINTED_1)
        || c.matches_name(&query::NAME_CONTAINS_ETEMON)
}

/// Both players' field Digimon with [Sukamon] in their name, EXCLUDING `me` (the carrier). Q2073:
/// the cost may delete an OPPONENT's [Sukamon], so scan both sides.
fn other_sukamon_targets(ctx: &Ctx, me: Iid) -> Vec<Iid> {
    let mut out = Vec::new();
    for __seat in 0..2usize {
        for inst in ctx.game.battle(__seat) {
            if inst.iid() == me {
                continue; // "1 OTHER"
            }
            // Field-Digimon TYPE off the printed top, but the NAME through the instance-aware single
            // source so an opponent Digimon CHANGED into [Sukamon] by M1 (BT11-043, Q2073) is a valid
            // sacrifice target here.
            let is_sukamon = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon())
                && ctx.matches_name(&inst.iid(), &query::PRINTED_1);
            if is_sukamon {
                out.push(inst.iid());
            }
        }
    }
    out
}

fn on_deletion_reveal(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest(ctx, 3, chuumon_sukamon_etemon)
}

static INHERITED_WOULD_BE_DELETED_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // `When::WouldBeDeleted` is subject-keyed (the deleted instance), so iid == host; guard anyway.
        // Unqualified `[All Turns]` ⇒ react to ANY cause (no Cause::Battle gate).
        if iid != host {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                other_sukamon_targets(ctx, host)
            },
            read: None,
            prompt: &DELETE_COST_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-040",
    name: "スカモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ABNORMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Reveal the top 3 cards of your deck. Add 1 card with [Chuumon], [Sukamon], or [Etemon] in its name among them to your hand. Trash the rest.",
                "【消滅時】自分のデッキの上から3枚オープンする。その中の名称に「チューモン」か「スカモン」か「エテモン」を含むカード1枚を手札に加える。残りは破棄する。",
                "【消滅時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「老鼠獸」或「大便獸」或「悟空獸」的卡片加入手牌。廢除其餘卡片。",
                "【消灭时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“吱吱兽(啾啾兽)”或“大便兽”或“猿猴兽”的卡牌加入手牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with [Sukamon] in its name, prevent that deletion.",
                "【お互いのターン】このデジモンが消滅するとき、名称に「スカモン」を含む他のデジモン1体を消滅させることで、消滅しない。",
                "【雙方回合】此數碼寶貝將消滅時，消滅1隻其他名稱包含「大便獸」的數碼寶貝，即不會消滅。",
                "【双方的回合】当此数码宝贝将要被消灭时，可消灭另1只名称中包含“大便兽”的数码宝贝，并使此数码宝贝不会被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_reveal(ctx),
            },
        ),
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &INHERITED_WOULD_BE_DELETED_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SUKA_NAME: CardDef = CardDef {
        number: "T-SN",
        name: "スカモン大王",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ABNORMAL],
        ..CardDef::EMPTY
    };
    static CHUU: CardDef = CardDef {
        number: "T-CHUU",
        name: "チューモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Deletion]: reveal 3 (CHUU + 2 OTHER), add the Chuumon-name card, trash the rest.
    #[test]
    fn on_deletion_reveal_adds_named_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &CHUU, &OTHER, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks p0's Sukamon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-040"], true)); // 1000, suspended → attackable
        g.players[1].battle.push(inst(10, &["T-BIG"], false)); // 15000 attacker
        // deck top (tail) → offset 0 = CHUU, offset 1/2 = OTHER.
        g.players[0].deck = vec!["T-OTH".into(), "T-OTH".into(), "T-CHUU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options
                        .iter()
                        .position(|c| c == "T-CHUU")
                        .expect("candidate");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CHUU"),
            "added the [Chuumon]-name card"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-OTH").count(),
            2,
            "the rest were trashed"
        );
    }

    // Inherited [All Turns] prevent: a buried Sukamon prevents the carrier's battle deletion by
    // deleting ANOTHER [Sukamon] (the opponent's — Q2073).
    #[test]
    fn inherited_prevent_by_deleting_opponent_sukamon() {
        let reg = Registry::new(vec![&CARD, &SUKA_NAME, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        // p0's KingSukamon (6000) with a BT11-040 buried (its inherited prevent). 2-card stack so it
        // is an attackable Digimon target; suspended.
        g.players[0]
            .battle
            .push(inst(1, &["BT11-040", "T-SN"], true));
        // The OPPONENT (p1) controls a Sukamon-name Digimon → the cost may delete it (Q2073).
        g.players[1].battle.push(inst(20, &["T-SN"], false));
        g.players[1].battle.push(inst(10, &["T-BIG"], false)); // 15000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    // the only [Sukamon] cost target is the opponent's (iid 20).
                    assert!(
                        options.contains(&20),
                        "the opponent's Sukamon is a valid cost target"
                    );
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the prevent gate was offered");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier survived (deletion prevented)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent's Sukamon was deleted as the cost"
        );
    }

    // M1 cross-interaction (Q2073): an opponent Digimon CHANGED into [Sukamon] by an override buff is a
    // valid cost target for the prevent. Revert `other_sukamon_targets` to the printed `name_contains`
    // and this FAILS: "Othermon" (the printed name) isn't a [Sukamon], so the prevent is never offered.
    #[test]
    fn inherited_prevent_targets_m1_overridden_sukamon() {
        let reg = Registry::new(vec![&CARD, &SUKA_NAME, &BIG, &OTHER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT11-040", "T-SN"], true));
        // The opponent's "Othermon" overridden to original name [Sukamon] (M1) — a valid cost target.
        let mut foe = inst(20, &["T-OTH"], false);
        foe.buffs_mut().push(crate::Buff::rule(
            crate::BuffKind::OverrideCardInfo {
                name: Some("スカモン".to_string()),
                colors: Vec::new(),
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(foe);
        g.players[1].battle.push(inst(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&20),
                        "the M1-overridden [Sukamon] is a valid cost target"
                    );
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_gate,
            "the prevent gate was offered (the overridden Digimon counts as [Sukamon])"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier survived"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the overridden [Sukamon] was deleted as cost"
        );
    }

    // No other [Sukamon] available → the prevent isn't offered; the carrier is deleted.
    #[test]
    fn inherited_no_prevent_without_other_sukamon() {
        let reg = Registry::new(vec![&CARD, &SUKA_NAME, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT11-040", "T-SN"], true));
        g.players[1].battle.push(inst(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(gates, 0, "no other [Sukamon] → no prevent offered");
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "carrier deleted"
        );
    }

    #[test]
    fn two_single_colour_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 2)
        );
    }

    // §15-7-2 (Q5599): the opponent's [Sukamon] — the only cost target — can't be deleted by
    // effects. The cost goes unpaid, so the carrier is NOT saved.
    #[test]
    fn an_undeletable_sukamon_lets_the_carrier_be_deleted() {
        let reg = Registry::new(vec![&CARD, &SUKA_NAME, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT11-040", "T-SN"], true));
        let mut sac = inst(20, &["T-SN"], false);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(sac);
        g.players[1].battle.push(inst(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 40, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the immune [Sukamon] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the carrier was deleted"
        );
    }
}
