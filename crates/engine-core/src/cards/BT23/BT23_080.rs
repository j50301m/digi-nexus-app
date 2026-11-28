//! BT23-080 Yu Nogi（乃木優） — Tamer / Blue+Yellow / play cost 4 / [CS].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [All Turns] When any of your Digimon with the [CS] trait would be deleted, by returning this
//!     Tamer to the bottom of the deck, place 1 of those Digimon as the top security card.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5355 — when this card's [All Turns] effect places the would-be-deleted Digimon on top of
//!   the security stack, the deletion is PREVENTED: the attacking Digimon never "deleted an
//!   opponent's Digimon in battle", so its [When this Digimon deletes …] / battle-win chain does
//!   NOT trigger or activate.

use crate::card_query::catalog::bt23_080 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_080::PREVENT_GATE;

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Q5355: moving the would-be-deleted Digimon to security prevents its deletion.
static CS_DELETE_TO_SECURITY_FACT: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                m.kind == LeaveKind::Deleted
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && d.is_digimon
                            && d.matches_trait(&query::TRAIT_EXACT_CS)
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        let Some(_me) = ctx.self_iid.clone() else {
            return Ok(None);
        };
        if targets.is_empty() {
            return Ok(None);
        }
        Ok(Some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let targets = _input.captured().clone();

            use crate::decision::prompt::catalog::bt23_080::PICK;
            let live: Vec<Iid> = targets
                .iter()
                .filter(|&iid| ctx.game.instance(iid).is_some())
                .cloned()
                .collect();
            let Some(iid) = (match live.as_slice() {
                [only] => Some(only.clone()),
                _ => ctx
                    .pick_from_iids_prompt(live, 1, 1, &PICK)?
                    .first()
                    .cloned(),
            }) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
                iid,
                top: true,
                face_up: false,
            }]))
        }),
    }),
);
const CS_DELETE_TO_SECURITY_STAGES: EffectStage = CS_DELETE_TO_SECURITY_FACT.stage();

pub static CARD: CardDef = CardDef {
    number: "BT23-080",
    name: "乃木優",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Yellow],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::CS],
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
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
                "[All Turns] When any of your Digimon with the [CS] trait would be deleted, by returning this Tamer to the bottom of the deck, place 1 of those Digimon as the top security card.",
                "【お互いのターン】特徴に「CS」を持つ自分のデジモンが消滅するとき、このテイマーをデッキの下に戻すことで、そのデジモン1体をセキュリティの上に置く。",
                "【雙方回合】我方擁有「CS」特徵的數碼寶貝即將消滅時，將此馴獸師放回卡組下面，並將其中1隻數碼寶貝放置在安全區上面。",
                "【双方的回合】当我方拥有“CS”特征的数码宝贝将要被消灭时，可将此驯兽师放回到卡组最下方，并将其中的1只数码宝贝置于安防区最上方。",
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
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &CS_DELETE_TO_SECURITY_STAGES,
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

    static CSMON: CardDef = CardDef {
        number: "T-CS",
        name: "CSmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The attacker: wins on DP; its `WhenWinningBattle` draw is the Q5355 canary (it must NOT
    // fire when the loser's deletion was prevented — the loser was never deleted).
    static WINNER: CardDef = CardDef {
        number: "T-WIN",
        name: "Winmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(8),
        effects: &[Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A p1 Main driver BOUNCING the fixed iid 2 — an effect leave that must NOT trigger the box.
    static BOUNCE2: CardDef = CardDef {
        number: "T-BOUNCE2",
        name: "Bounce2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(2),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A p1 Main driver DELETING the fixed iid 2 BY EFFECT — an effect deletion that MUST offer
    // the prevent (kind == Deleted with by_player == Some(opponent), battle == false).
    static DELETER2: CardDef = CardDef {
        number: "T-DELETER2",
        name: "Delete2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    /// The opponent's turn (p1 acts): memory is p0-view, so it must be NEGATIVE.
    fn opp_turn_game() -> Game {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 40;
        g
    }

    // Q5355: a battle loss is prevented — the [CS] Digimon lands as the TOP security card FACE
    // DOWN, this Tamer goes to the deck BOTTOM, and the attacker's WhenWinningBattle canary
    // does NOT fire.
    #[test]
    fn q5355_prevented_battle_deletion_blocks_winning_battle_chain() {
        let reg = Registry::new(vec![&CARD, &CSMON, &WINNER, &FILLER]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-080"], false));
        g.players[0].battle.push(inst(2, &["T-CS"], true)); // the suspended attack target
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(9, &["T-WIN"], false));
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the prevent gate
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [CS] Digimon left the battle area (to security)"
        );
        assert_eq!(c.players[0].security.len(), 2);
        let top = c.players[0].security.last().expect("security top");
        assert_eq!(top.card, "T-CS", "…as the TOP security card");
        assert!(!top.faceup, "…FACE DOWN (§3-1-3-5)");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer left the field (cost)"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT23-080"),
            "the Tamer went to the deck BOTTOM"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the attacker stays"
        );
        // Q5355: the deletion was prevented — no WonBattle chain, the canary never drew.
        assert_eq!(
            c.players[1].hand.len(),
            0,
            "Q5355: WhenWinningBattle does not fire when the deletion was prevented"
        );
    }

    // The canary is trustworthy: DECLINING the gate lets the battle deletion land and the
    // attacker's WhenWinningBattle fires.
    #[test]
    fn declined_gate_deletes_and_fires_winning_battle() {
        let reg = Registry::new(vec![&CARD, &CSMON, &WINNER, &FILLER]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-080"], false));
        g.players[0].battle.push(inst(2, &["T-CS"], true));
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(9, &["T-WIN"], false));
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the prevent gate
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-CS"),
            "declined → the [CS] Digimon was deleted to the trash"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer stays (no cost paid)"
        );
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "WhenWinningBattle fires on a real battle deletion (control)"
        );
    }

    // A non-[CS] Digimon's deletion never offers the gate.
    #[test]
    fn non_cs_digimon_not_offered() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &WINNER, &FILLER]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-080"], false));
        g.players[0].battle.push(inst(2, &["T-PLAIN"], true));
        g.players[1].battle.push(inst(9, &["T-WIN"], false));
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle,
            "no gate for a non-[CS] leaver"
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLAIN"),
            "the plain Digimon was deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer stays"
        );
    }

    // An EFFECT deletion (by the opponent's effect: kind == Deleted, battle == false,
    // by_player == Some(1)) now offers the prevent — the exact-`LeaveKind` gate covers what the
    // old battle/rule-only heuristic could not.
    #[test]
    fn effect_deletion_offers_the_prevent() {
        let reg = Registry::new(vec![&CARD, &CSMON, &DELETER2, &FILLER]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-080"], false));
        g.players[0].battle.push(inst(2, &["T-CS"], false));
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(9, &["T-DELETER2"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the prevent gate
        }
        let c = e.committed();
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-CS"),
            "the effect deletion was PREVENTED (not trashed)"
        );
        assert_eq!(
            c.players[0]
                .security
                .last()
                .map(|s| (s.card.as_str(), s.faceup)),
            Some(("T-CS", false)),
            "the [CS] Digimon landed as the TOP security card, face down"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT23-080"),
            "the Tamer paid the cost to the deck BOTTOM"
        );
    }

    // An effect BOUNCE of a [CS] Digimon is a leave but NOT a deletion — the box must never
    // offer (a bounce is `LeaveKind::ReturnedToHandOrDeck` ≠ `Deleted`; a bounce converted into
    // a security placement would be an illegal game state).
    #[test]
    fn effect_bounce_is_not_a_deletion_no_offer() {
        let reg = Registry::new(vec![&CARD, &CSMON, &BOUNCE2, &FILLER]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-080"], false));
        g.players[0].battle.push(inst(2, &["T-CS"], false));
        g.players[1].battle.push(inst(9, &["T-BOUNCE2"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 9 }),
            StepResult::Idle,
            "a bounce never offers the deletion prevent"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CS"),
            "the [CS] Digimon was bounced to the hand as instructed"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer stays"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec![SecCard::down("BT23-080".into())];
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-080")),
            "Yu Nogi played from security for free"
        );
    }

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory (engine-driven).
    #[test]
    fn start_of_main_gains_memory() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-080"], false));
        g.players[1].battle.push(inst(9, &["T-PLAIN"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "gained 1 memory");
    }

    #[test]
    fn blocked_cost_and_blocked_benefit_keep_distinct_results() {
        static PROTECTED_TAMER: CardDef = CardDef {
            number: "T-PROTECTED-YU",
            name: "乃木優",
            card_type: CardType::Tamer,
            colors: &[Color::Blue, Color::Yellow],
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::CS],
            effects: CARD.effects,
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::ReturnByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        static PROTECTED_CS: CardDef = CardDef {
            number: "T-PROTECTED-CS",
            name: "CSmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            traits: &[crate::TypeTrait::CS],
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::ReturnByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        for cost_blocked in [true, false] {
            let reg = Registry::new(vec![
                &CARD,
                &CSMON,
                &PROTECTED_TAMER,
                &PROTECTED_CS,
                &WINNER,
                &FILLER,
            ]);
            let mut g = opp_turn_game();
            let tamer = if cost_blocked {
                "T-PROTECTED-YU"
            } else {
                "BT23-080"
            };
            let target = if cost_blocked {
                "T-CS"
            } else {
                "T-PROTECTED-CS"
            };
            g.players[0].battle = vec![inst(1, &[tamer], false), inst(2, &[target], true)];
            g.players[0].deck = vec!["T-FILL".into(); 2];
            g.players[1].battle.push(inst(9, &["T-WIN"], false));
            g.players[1].deck = vec!["T-FILL".into(); 2];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Digimon(2),
            });
            for _ in 0..10 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::Optional { .. }
                ));
                e = Engine::restore(e.snapshot(), &reg);
                result = e.answer_choice(Answer::Bool(true));
            }
            assert_eq!(result, StepResult::Idle);
            let c = e.committed();
            assert!(c.players[0].security.is_empty());
            assert!(c.players[0].trash.iter().any(|card| card == target));
            assert_eq!(c.players[0].battle.iter().any(|i| i.iid == 1), cost_blocked);
            assert_eq!(
                c.players[0].deck.iter().any(|card| card == tamer),
                !cost_blocked
            );
            assert_eq!(c.players[1].hand.len(), 1);
        }
    }
}
