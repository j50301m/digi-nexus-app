//! ST16-15 Lament of Friendship（友情の慟哭） — Purple Option, play cost 3.
//! Effect: While you have a Tamer with [Matt Ishida] in its name, you may use this card without
//!         meeting its color requirements.
//!         [Main] Return 1 Digimon card from your trash to the hand. Then, 1 of your Digimon with
//!         [Garurumon] in its name gains "[On Deletion] Play this card without paying the cost"
//!         until the end of your opponent's turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `color_waiver`: while the controller has a Tamer with [Matt Ishida] in its name, the §4-22
//!   purple requirement is waived (sibling ST15-15 / ST13-15).
//! - `[Main]` / `[Security]` (shared body): (1) return 1 Digimon card from the trash to the hand
//!   (`pick_zone_cards(Trash, Digimon)` → `Op::MoveToHand`); (2) grant 1 of the controller's
//!   [Garurumon]-named Digimon the granted `[On Deletion]` body (effect[2]) until the end of the
//!   opponent's turn (`Duration::UntilNextTurn`). Each pick is independent.
//! - The granted [On Deletion] effect replays the deleted recipient's exact top card.
//!   Q824: changing its name by digivolving or de-digivolving does not remove the grant.

use crate::card_query::catalog::st16_15 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st16_15::GRANT_ON_DELETION;
use crate::decision::prompt::catalog::st16_15::RETURN_DIGIMON;

fn has_matt_tamer(def: &FieldCard<'_>) -> bool {
    def.is_tamer() && def.matches_name(&query::PRINTED_1)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        has_matt_tamer(d)
    })
}

fn main_effect(ctx: &Ctx) -> RunResult {
    // (1) "Return 1 Digimon card from your trash to the hand."
    let filter = CardFilter::any().card_type(CardType::Digimon);
    let picks = ctx.pick_zone_cards_prompt(
        ctx.controller,
        CardZone::Trash,
        filter,
        1,
        1,
        &RETURN_DIGIMON,
    )?;
    if let Some(&idx) = picks.first() {
        return Ok(Outcome::then_sequence(
            vec![Op::MoveToHand {
                player: ctx.controller,
                zone: CardZone::Trash,
                indices: vec![idx],
            }],
            |ctx, _| grant_after_return(ctx),
        ));
    }
    grant_after_return(ctx)
}

fn grant_after_return(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // (2) "Then, 1 of your Digimon with [Garurumon] in its name gains '[On Deletion] Play this card
    //      without paying the cost' until the end of your opponent's turn."
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::your_digimon().matches_name(&query::NAME_CONTAINS_GARURUMON),
        false,
        &GRANT_ON_DELETION,
    )? {
        ops.push(Op::GrantEffect {
            targets: vec![t],
            source: "ST16-15".to_string(),
            effect_idx: 2, // the granted [On Deletion] body below
            expires: Duration::UntilNextTurn,
        });
    }
    Ok(Outcome::Sequence(ops))
}

fn granted_on_deletion(ctx: &Ctx) -> RunResult {
    let Some(idx) = ctx.deleted_card_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: ctx.controller,
        zone: Zone::Trash,
        index: idx,
        payment: Payment::WithoutPaying,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST16-15",
    name: "友情の慟哭",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Return 1 Digimon card from your trash to the hand. Then, 1 of your Digimon with [Garurumon] in its name gains \"[On Deletion] Play this card without paying the cost\" until the end of your opponent's turn.",
                "【メイン】自分のトラッシュから、デジモンカード1枚を手札に戻す。その後、相手のターン終了まで、名称に「ガルルモン」を含む自分のデジモン1体は「【消滅時】このカードをコストを支払わずに登場させる。」の効果を得る。",
                "【主要】從我方廢卡區中，將1張數碼寶貝卡放回手牌。之後，在對方回合結束前，我方1隻名稱包含「加魯魯獸」的數碼寶貝獲得「【消滅時】不需耗費消耗值即可登場。」的效果。",
                "【主要】从我方的废弃区中，将1张数码宝贝卡牌放回到手牌中。此后，直到对方的回合结束为止，我方1只名称中包含“加鲁鲁兽”的数码宝贝获得“【消灭时】不支付费用登场此卡牌。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Play this card without paying the cost",
                "【消滅時】このカードをコストを支払わずに登場させる。",
                "【消滅時】不需耗費消耗值即可登場。",
                "【消灭时】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_effect(ctx), // "[Security] Activate this card's [Main] effect."
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MATT: CardDef = CardDef {
        number: "ST16-14",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Red], // red Tamer — only the waiver lets the purple option be used
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GARU: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A NON-purple Garurumon: it does NOT satisfy the §4-22 purple color requirement, so the
    // purple option is unusable without the Matt-Ishida waiver.
    static BLUE_GARU: CardDef = CardDef {
        number: "T-BGARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TRASH_DIGI: CardDef = CardDef {
        number: "T-TRD",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OPPBIG",
        name: "Oppbig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn waiver_lets_the_purple_option_be_used_with_a_matt_tamer() {
        let reg = Registry::new(vec![&CARD, &MATT, &GARU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST16-14"])); // red Matt → waiver active
        g.players[0].hand = vec!["ST16-15".into()];
        g.players[0].trash = vec!["T-TRD".into()]; // a Digimon to return
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    #[test]
    fn no_matt_means_unusable() {
        let reg = Registry::new(vec![&CARD, &BLUE_GARU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        // A BLUE Garurumon: it does not satisfy the purple color requirement, and there is no Matt
        // Tamer → the waiver is inactive → the purple option can't be used.
        g.players[0].battle.push(stack_of(1, &["T-BGARU"]));
        g.players[0].hand = vec!["ST16-15".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    #[test]
    fn main_returns_digimon_and_grants_garurumon_on_deletion() {
        let reg = Registry::new(vec![&CARD, &MATT, &GARU, &TRASH_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST16-14"])); // Matt (waiver)
        g.players[0].battle.push(stack_of(2, &["T-GARU"])); // a [Garurumon] to grant
        g.players[0].hand = vec!["ST16-15".into()];
        g.players[0].trash = vec!["T-TRD".into()]; // a Digimon to return
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Return the trash Digimon (the only match → index 0).
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert!(e.game().players[0].hand.iter().any(|c| c == "T-TRD"));
        assert!(!e.game().players[0].trash.iter().any(|c| c == "T-TRD"));
        // Grant the [On Deletion] to the Garurumon (iid 2 — the only [Garurumon]).
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TRD"),
            "returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-TRD"),
            "left the trash"
        );
        let garu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("alive");
        assert!(
            garu.installed()
                .iter()
                .any(|i| i.source == "ST16-15" && i.effect_idx == 2),
            "granted [On Deletion] installed"
        );
    }

    // box #1 [Security]: checked on the opponent's attack, the same body returns a Digimon from the
    // DEFENDER's trash to their hand and grants their [Garurumon] the [On Deletion] body.
    #[test]
    fn security_returns_a_trash_digimon_and_grants_the_garurumon_box() {
        let reg = Registry::new(vec![&CARD, &MATT, &GARU, &TRASH_DIGI, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.players[0].battle.push(stack_of(2, &["T-GARU"])); // the grant target
        g.players[0].trash = vec!["T-TRD".into()]; // the return candidate
        g.players[1].battle.push(stack_of(10, &["T-OPPBIG"])); // the attacker
        g.players[0].security = vec!["ST16-15".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TRD"),
            "the trash Digimon was returned to the defender's hand"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-TRD"));
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.installed().iter().any(|x| x.source == "ST16-15"
                    && CARD
                        .effects
                        .get(x.effect_idx)
                        .is_some_and(|e| e.when == When::OnDeletion))),
            "the [Garurumon] carries the granted [On Deletion] box"
        );
    }

    #[test]
    fn granted_deletion_replays_the_recipient_not_the_option_or_another_copy() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["ST16-08"]));
        g.players[0].hand = vec!["ST16-15".into()];
        g.players[0].trash = vec!["ST16-08".into(), "ST16-08".into()];
        g.players[1]
            .battle
            .push(stack_of(2, &["ST1-11"]).with_suspended(true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let before = serde_json::to_value(e.committed()).unwrap();
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "mandatory replay must not ask which trash copy: {:?}",
            e.decision()
        );
        let g = e.committed();
        assert_eq!(g.players[0].battle.len(), 1);
        assert_eq!(
            g.players[0].battle[0].stack_top().map(String::as_str),
            Some("ST16-08")
        );
        assert!(g.players[0].battle[0].played_this_turn);
        assert!(g.players[0].battle[0].installed().is_empty());
        assert_eq!(
            g.players[0]
                .trash
                .iter()
                .filter(|c| *c == "ST16-08")
                .count(),
            1
        );
        assert!(g.players[0].trash.iter().any(|c| c == "ST16-15"));
        let after = serde_json::to_value(g).unwrap();
        assert!(
            before["players"][0]["battle"][0]["stack"][0]["card"]["identity"]["cid"].is_number(),
            "{before}"
        );
        assert_eq!(
            before["players"][0]["battle"][0]["stack"][0]["card"]["identity"]["cid"],
            after["players"][0]["battle"][0]["stack"][0]["card"]["identity"]["cid"]
        );
        assert_eq!(g.memory, 7);
    }
    #[test]
    fn grant_survives_evolving_to_a_non_garurumon_and_replays_only_the_new_top() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["ST16-11"]));
        g.players[0].hand = vec!["ST16-15".into(), "BT2-079".into()];
        g.players[0].deck = vec!["ST1-02".into(); 3];
        g.players[1]
            .battle
            .push(stack_of(2, &["BT1-084"]).with_suspended(true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        for _ in 0..4 {
            let Some(d) = e.decision() else { break };
            let answer = match d.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseCards { .. } => {
                    assert_eq!(d.prompt.inherited_from.as_deref(), Some("ST16-11"));
                    Answer::Indices(vec![0])
                }
                other => panic!("unexpected attack decision: {other:?}"),
            };
            e.answer_choice(answer);
        }
        assert!(e.decision().is_none(), "{:?}", e.decision());
        let g = e.committed();
        assert_eq!(g.players[0].battle.len(), 1);
        assert_eq!(g.players[0].battle[0].stack(), vec!["BT2-079".to_string()]);
        assert!(g.players[0].trash.iter().any(|c| c == "ST16-11"));
        assert!(g.players[0].trash.iter().any(|c| c == "ST16-15"));
    }

    #[test]
    fn an_earlier_replay_consumes_the_exact_deleted_copy_across_restore() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["ST16-08"]));
        g.players[0].hand = vec!["ST16-15".into(), "BT3-109".into()];
        g.players[0].trash = vec!["ST16-08".into(), "ST16-08".into()];
        g.players[1]
            .battle
            .push(stack_of(2, &["ST1-11"]).with_suspended(true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } = &e.decision().unwrap().kind else {
            panic!("expected two granted effects")
        };
        assert_eq!(options.len(), 2);
        let first = options
            .iter()
            .position(|o| o.effect_ref.as_ref().is_some_and(|r| r.card == "BT3-109"))
            .unwrap();
        let snapshot = serde_json::to_string(&e.snapshot()).unwrap();
        let mut e = Engine::restore(serde_json::from_str(&snapshot).unwrap(), &reg);
        assert_eq!(
            e.answer_choice(Answer::Number(first as i32)),
            StepResult::Idle
        );
        let g = e.committed();
        assert_eq!(
            g.players[0].battle.len(),
            1,
            "the other trash copy must not replay"
        );
        assert_eq!(g.players[0].battle[0].stack(), vec!["ST16-08".to_string()]);
        assert_eq!(
            g.players[0]
                .trash
                .iter()
                .filter(|c| *c == "ST16-08")
                .count(),
            1
        );
        assert!(g.players[0].trash.iter().any(|c| c == "ST16-15"));
    }

    #[test]
    fn grant_survives_de_digivolving_to_gabumon_before_deletion() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].deck = vec!["ST1-02".into(); 3];
        g.players[1].deck = vec!["ST1-02".into(); 3];
        g.players[0]
            .battle
            .push(stack_of(1, &["ST6-03", "ST16-08"]));
        g.players[0].hand = vec!["ST16-15".into()];
        g.players[1].battle.push(stack_of(2, &["ST5-02"]));
        g.players[1].hand = vec!["BT5-105".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        for _ in 0..4 {
            if e.committed().phase == Phase::Main {
                break;
            }
            assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        }
        assert_eq!(e.committed().turn, 1);
        assert_eq!(e.committed().phase, Phase::Main);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut result = e.answer_choice(Answer::Iids(vec![1]));
        if result == StepResult::AwaitDecision {
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseNumber { .. }
            ));
            result = e.answer_choice(Answer::Number(1));
        }
        assert_eq!(result, StepResult::Idle, "{:?}", e.decision());
        let g = e.committed();
        assert_eq!(g.players[0].battle.len(), 1);
        assert_eq!(g.players[0].battle[0].stack(), vec!["ST6-03".to_string()]);
        assert_ne!(g.players[0].battle[0].iid, 1);
        assert!(g.players[0].battle[0].installed().is_empty());
        assert!(g.players[0].trash.iter().any(|c| c == "ST16-08"));
    }
}
