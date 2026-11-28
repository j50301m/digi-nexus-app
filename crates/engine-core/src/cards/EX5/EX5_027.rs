//! EX5-027 Liollmon（レオルモン） — Digimon / Yellow·Green / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Holy Beast].
//! Digivolve: Yellow·Green Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Frimon]: Cost 0.
//! [Effect]
//!   [On Play] Search your security stack. You may add 1 card with [Leomon] in its name among them
//!     to the hand. If you added a card, ＜Recovery +1 (Deck)＞. Then, shuffle your security stack.
//! [Inherited]
//!   [On Deletion] 1 of your opponent's Digimon gets -2000 DP until the end of their turn.
//! [Security] (none)
//! Q3591: reveal the selected [Leomon] card before it enters the hand.
//! Q3405: inspect the whole security stack privately; disclose only the selected card.

use crate::card_query::catalog::ex5_027 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_027::ADD_GATE;
use crate::decision::prompt::catalog::ex5_027::ADD_PICK;
use crate::decision::prompt::catalog::ex5_027::DEBUFF_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let leomon = CardFilter::any().matches_name(&query::NAME_CONTAINS_LEOMON);
    Ok(Outcome::then_sequence(
        vec![Op::InspectSecurity { player: p }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let Some(index) = ctx.pick_inspected_security_card_gated(
                batch.clone(),
                leomon,
                &ADD_GATE,
                &ADD_PICK,
            )?
            else {
                return Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                    batch,
                }]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::AddInspectedSecurityToHand {
                    batch: batch.clone(),
                    index,
                }],
                move |_, applied| {
                    let mut ops = Vec::new();
                    if applied.count(0) == 1 {
                        ops.push(Op::ToSecurityFromDeck { player: p, n: 1 });
                    }
                    ops.push(Op::FinishSecurityInspection { batch });
                    Ok(Outcome::Sequence(ops))
                },
            ))
        },
    ))
}

fn inherited_on_deletion_debuff(ctx: &Ctx) -> RunResult {
    let dur = until_their_turn_end(ctx);
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -2000,
            duration: dur,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX5-027",
    name: "レオルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Yellow·Green Lv.2 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Frimon]: Cost 0 (bare-bracket exact name).
        DigivolveReq {
            name_exact: Some("フリモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] 1 of your opponent's Digimon gets -2000 DP until the end of their turn.",
                "【消滅時】相手のターン終了まで、相手のデジモン1体をDP-2000。",
                "【消滅時】在對方回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【消灭时】直到对方的回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Search your security stack. You may add 1 card with [Leomon] in its name among them to the hand. If you added a card, ＜Recovery +1 (Deck)＞. Then, shuffle your security stack.",
                "【登場時】自分のセキュリティの内容を全て確認する。その中の名称に「レオモン」を含むカード1枚を手札に加えられる。加えたなら、≪リカバリー+1《デッキ》≫。その後、自分のセキュリティをシャッフルする。",
                "【登場時】確認我方安全區全數卡片的內容。可將其中1張名稱包含「獅子獸」的卡片加入手牌。若有加入手牌，《復活+1《卡組》》。之後，將我方的安全區卡片洗牌。",
                "【登场时】确认我方所有的安防卡牌内容。可以将其中1张名称中包含“狮子兽”的卡牌加入手牌。若选择加入手牌，则《恢复+1〈卡组〉》。此后，将我方的安防卡牌进行洗牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LEO: CardDef = CardDef {
        number: "T-LEO",
        name: "レオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DECKTOP: CardDef = CardDef {
        number: "T-DECKTOP",
        name: "Decktopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn sec(card: &str) -> SecCard {
        SecCard {
            card: (card.to_string()).into(),
            faceup: false,
        }
    }

    #[test]
    fn inspects_privately_then_adds_recovers_and_shuffles() {
        let reg = Registry::new(vec![&CARD, &LEO, &PLAIN, &DECKTOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX5-027".into()];
        g.players[0].security = vec![sec("T-PLAIN"), sec("T-LEO"), sec("T-PLAIN")];
        g.players[0].deck = vec!["T-DECKTOP".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let gate = e.decision().unwrap().clone();
        assert!(matches!(gate.kind, DecisionKind::YesNo));
        assert!(
            e.game().players[0].security.is_empty(),
            "inspection holds the live stack"
        );
        assert_eq!(
            gate.prompt
                .inspection
                .as_ref()
                .unwrap()
                .cards
                .iter()
                .map(|c| c.card.as_str())
                .collect::<Vec<_>>(),
            ["T-PLAIN", "T-LEO", "T-PLAIN"],
            "the controller privately sees every security card"
        );
        assert!(gate.prompt.revealed.is_empty());
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let pick = e.decision().unwrap().clone();
        assert!(
            matches!(pick.kind, DecisionKind::ChooseCards { ref options, min: 1, max: 1, .. } if options == &["T-LEO"])
        );
        let paused = e.game().clone();
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        assert!(e.game().board_equals(&paused));
        assert_eq!(
            e.decision().unwrap(),
            &pick,
            "invalid answer leaves the live game paused"
        );
        let mut restored = Engine::restore(e.snapshot(), &reg);
        let r = restored.answer_choice(Answer::Indices(vec![0]));
        assert_eq!(r, StepResult::Idle);
        let c = restored.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LEO".to_string()),
            "[Leomon] added to hand"
        );
        assert!(
            !c.players[0].security.iter().any(|s| s.card == "T-LEO"),
            "[Leomon] left security"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "Recovery +1 offset the add"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "the deck top went onto security (Recovery)"
        );
        let events = restored.events();
        let revealed = events.iter().position(|event| matches!(event, ClientEvent::Revealed { player: 0, cards } if cards == &["T-LEO"])).unwrap();
        let added = events
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ClientEvent::Moved {
                        from: Zone::Security,
                        to: Zone::Hand,
                        ..
                    }
                )
            })
            .unwrap();
        let recovered = events
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ClientEvent::Moved {
                        to: Zone::Security,
                        ..
                    }
                )
            })
            .unwrap();
        let shuffled = events
            .iter()
            .position(|event| matches!(event, ClientEvent::SecurityShuffled { player: 0 }))
            .unwrap();
        assert!(revealed < added && added < recovered && recovered < shuffled);
    }

    #[test]
    fn may_decline_add_but_still_shuffles() {
        let reg = Registry::new(vec![&CARD, &LEO, &PLAIN, &DECKTOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX5-027".into()];
        g.players[0].security = vec![sec("T-LEO"), sec("T-PLAIN")];
        g.players[0].deck = vec!["T-DECKTOP".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LEO".to_string()),
            "declined: [Leomon] not added"
        );
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-LEO"),
            "declined: [Leomon] stays"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "no Recovery, no add — size unchanged"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-DECKTOP".to_string()),
            "no Recovery: deck top stayed"
        );
        assert!(
            e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::SecurityShuffled { player: 0 }))
        );
    }

    #[test]
    fn no_leomon_no_add() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &DECKTOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX5-027".into()];
        g.players[0].security = vec![sec("T-PLAIN"), sec("T-PLAIN")];
        g.players[0].deck = vec!["T-DECKTOP".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let ack = e.decision().unwrap();
        assert!(matches!(
            ack.kind,
            DecisionKind::ChooseCards { min: 0, max: 0, .. }
        ));
        assert_eq!(
            ack.prompt
                .inspection
                .as_ref()
                .unwrap()
                .cards
                .iter()
                .map(|c| c.card.as_str())
                .collect::<Vec<_>>(),
            ["T-PLAIN", "T-PLAIN"]
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 2, "no add: security whole");
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-DECKTOP".to_string()),
            "no Recovery: deck top stayed"
        );
        assert!(
            e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::SecurityShuffled { player: 0 }))
        );
    }

    #[test]
    fn failed_recovery_still_finishes_and_shuffles() {
        let reg = Registry::new(vec![&CARD, &LEO, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX5-027".into()];
        g.players[0].security = vec![sec("T-LEO"), sec("T-PLAIN")];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LEO".to_string())
        );
        assert_eq!(
            e.committed().players[0].security.len(),
            1,
            "empty deck cannot recover"
        );
        assert!(
            e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::SecurityShuffled { player: 0 }))
        );
    }

    #[test]
    fn inherited_on_deletion_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &LEO, &DELETER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-027", "T-LEO"]));
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            3000,
            "5000 − 2000 debuff"
        );
    }
}
