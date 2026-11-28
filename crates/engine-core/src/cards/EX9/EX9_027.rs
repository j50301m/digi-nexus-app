//! EX9-027 Kokeshimon（コケシモン） — Yellow/Purple Digimon, Lv.4, DP 4000, play cost 4, Champion,
//!   [Puppet]/[LIBERATOR], Data.
//! Digivolve: Yellow/Purple Lv.3: Cost 3.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[Puppet] trait: Cost 2.
//! [Effect]
//!   [When Digivolving] [On Deletion] By trashing 1 card in your hand, 1 of your opponent's Digimon
//!     gets -4000 DP for the turn.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by deleting 1 of
//!     your other Digimon, end that attack.
//! [Security] (none)
//! Q&A:
//!   Q4779 — the inherited "by deleting 1 of your other Digimon" is a COST (§15-7): if you can't
//!           delete such a Digimon, the attack is NOT ended.
//!   Q4780 — "end the attack" transitions straight to the end-of-attack timing.
//!   Q4781 — it ends even an effect-immune attacker's attack (a timing change, not targeting).
//!
//! - digivolve: printed Yellow/Purple Lv.3 line = §4-24 two single-colour OR lines (cost 3); the SDC
//!   "Lv.3 w/[Puppet] trait: Cost 2" = a trait-gated line (no colour).
//!
//! References: §15-7-4, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_027::DEBUFF_GATE;
use crate::decision::prompt::catalog::ex9_027::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex9_027::END_COST_PICK;
use crate::decision::prompt::catalog::ex9_027::END_GATE;
use crate::decision::prompt::catalog::ex9_027::TRASH_COST_PICK;

/// `[When Digivolving]`/`[On Deletion]`: by trashing 1 hand card (cost), 1 opponent Digimon gets
/// -4000 DP for the turn.
const TRASH_THEN_DEBUFF_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DEBUFF_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2: the target is chosen only once the cost was actually paid.
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: target,
                delta: -4000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

/// Inherited `[Opponent's Turn][Once Per Turn]`: when an opponent's Digimon attacks, by deleting 1
/// of your OTHER Digimon, end the attack.
const INHERITED_END_ATTACK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&END_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // §15-7 cost candidates: your OTHER Digimon. No payable cost → the "by" fails (Q4779).
            let cost_cands = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &END_COST_PICK,
    }),
    benefit: &EffectStage::Process(|_ctx, _| Ok(Outcome::Sequence(vec![Op::EndTheAttack]))),
});

pub static CARD: CardDef = CardDef {
    number: "EX9-027",
    name: "コケシモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24: the printed Yellow/Purple Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Puppet] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["パペット型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by deleting 1 of your other Digimon, end that attack.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、他の自分のデジモン1体を消滅させることで、そのアタックを終了する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，消滅我方1隻其他的數碼寶貝，並使該攻擊結束。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可消灭我方的另1只数码宝贝，并结束该次攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [On Deletion] By trashing 1 card in your hand, 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【進化時】【消滅時】自分の手札1枚を破棄することで、ターン終了まで、相手のデジモン1体をDP-4000。",
                "【進化時】【消滅時】廢除我方手牌1張，在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【进化时】【消灭时】可丢弃我方的1张手牌，直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_THEN_DEBUFF_STAGES,
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_THEN_DEBUFF_STAGES,
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_END_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HC",
        name: "Handcardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 top so Kokeshimon's INHERITED [Opponent's Turn] is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Securitymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: by trashing 1 hand card, 1 opponent Digimon gets -4000 DP for the turn.
    #[test]
    fn when_digivolving_trashes_hand_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP, &HANDCARD]);
        // trash hand[0] → pick opp iid 10 as the debuff target.
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![10]),
        ];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-027"]));
        g.players[0].hand = vec!["T-HC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-027".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[0].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashFromHand { player: 0, .. })),
            "trashes 1 hand card (cost), got {ops:?}"
        );
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::ModifyDp {
                    iid: 10,
                    delta: -4000,
                    duration: crate::DurationData::ThisTurn,
                }
            )),
            "gives the opponent Digimon -4000 DP for the turn, got {ops:?}"
        );
    }

    // effect[0] `[When Digivolving]` end-to-end: the digivolve registration trashes a hand card and
    // the opponent's 7000 DP Digimon reads 3000 for the turn.
    #[test]
    fn when_digivolving_end_to_end_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HC"])); // Yellow Lv.3 ⇒ the sole matching cost-3 line
        g.players[0].hand = vec!["EX9-027".into(), "T-HC".into()];
        g.players[0].deck = vec!["T-HC".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // trash 1 hand card (cost)
                Answer::Iids(vec![10]),                                     // the debuff target
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("EX9-027")
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000 - 4000,
            "the opponent's Digimon took -4000 DP for the turn"
        );
        assert_eq!(c.players[0].trash.len(), 1, "the cost card was trashed");
        assert_eq!(c.memory, 3 - 3, "the Yellow Lv.3 line cost 3");
    }

    // effect[1] `[On Deletion]` end-to-end: Kokeshimon attacks into a bigger Digimon and dies — its
    // own deletion is what fires the box, so the survivor ends the exchange at 3000 DP.
    #[test]
    fn on_deletion_end_to_end_debuffs_the_survivor() {
        let reg = Registry::new(vec![&CARD, &OPP, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-027"])); // 4000 DP
        g.players[0].hand = vec!["T-HC".into()];
        let mut prey = inst(10, &["T-OPP"]); // 7000 DP — it wins the battle
        prey.suspended = true;
        g.players[1].battle.push(prey);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[
                Answer::Indices(vec![0]), // §15-7-4: accept the hand-trash cost
                Answer::Indices(vec![0]), // trash 1 hand card (cost)
                Answer::Iids(vec![10]),   // the debuff target
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Kokeshimon lost the battle — that deletion is the trigger"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000 - 4000,
            "[On Deletion] still debuffed the Digimon that killed it"
        );
        assert!(c.players[0].hand.is_empty(), "the cost card was trashed");
    }

    // Empty hand → the cost is unpayable → the effect is skipped (no debuff).
    #[test]
    fn empty_hand_skips_effect() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let answers: [Answer; 0] = [];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-027"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-027".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[0].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "empty hand → the cost is unpayable → nothing happens"
        );
    }

    // §15-7-4: trashing the hand card is the player's choice — declining ends the effect, so nothing
    // is trashed and nothing is debuffed.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &HANDCARD]);
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Indices(vec![0]))),
        )];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-027"]));
        g.players[0].hand = vec!["T-HC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-027".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[0].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "declined → no trash, no debuff"
        );
    }

    // Inherited [Opponent's Turn]: by deleting 1 of your OTHER Digimon, end the opponent's attack.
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

    // §15-7-2 (Q4775): the sacrifice evades ⇒ the "by deleting 1 of your other Digimon"
    // cost was not executed ⇒ the attack is NOT ended and the security check happens as usual.
    #[test]
    fn an_evaded_sacrifice_does_not_end_the_attack() {
        let reg = Registry::new(vec![&CARD, &TOP, &EVADER, &OPP4, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-027", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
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
        assert_eq!(
            c.players[0].security.len(),
            1,
            "§15-7-2: the cost was not executed ⇒ the attack was NOT ended (one security checked)"
        );
    }

    #[test]
    fn inherited_ends_attack_by_deleting_other() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER, &OPP4, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-027", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-OTH"])); // the OTHER Digimon (cost)
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![2],
                        "only the OTHER friendly Digimon is a cost target"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other Digimon deleted (cost)"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the attack ended before the security check"
        );
    }
}
