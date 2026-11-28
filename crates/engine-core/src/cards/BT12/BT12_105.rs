//! BT12-105 Spiking Strike（スパイキングフィニッシュ） — Green Option, play cost 3.
//! Effect: [Main] Until the end of your opponent's turn, 1 of your opponent's Digimon gains
//!         "[On Deletion] Trash the top card of your security stack." Then, if you have a blue Digimon
//!         in play, you may play 1 green level 4 or lower Digimon card with the [Free] trait from your
//!         hand without paying the cost.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//! Q&A: Q2241 — the granted "[On Deletion] trash the top of YOUR security stack" trashes the security
//!      of the granted Digimon's OWNER (the opponent). Trashing it before a security check can drop
//!      the opponent to 0 security and win the game.
//!
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_105::GRANT_PICK;

/// A green Lv.4-or-lower [Free] Digimon (the play-free candidate).
/// §2-3-2: [Free] is the attribute cell, which is a trait like the type cell — `base_traits` answers it.
fn green_le4_free(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && d.has_color(Color::Green)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt12_105::TRAIT_EXACT_1.matches(&d)
}

/// "a blue Digimon in play" — a field Digimon whose colours include blue.
fn blue_digimon(d: &impl CardFacts) -> bool {
    d.has_color(Color::Blue)
}

fn main_spiking_strike(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)?
        .map(|iid| Op::GrantEffect {
            targets: vec![iid],
            source: "BT12-105".into(),
            effect_idx: 1,
            expires: Duration::UntilEndOfOpponentsNextTurn,
        })
        .into_iter()
        .collect::<Vec<_>>();
    if ops.is_empty() {
        then_play_green_free(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            then_play_green_free(ctx)
        }))
    }
}

fn then_play_green_free(ctx: &Ctx) -> RunResult {
    if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| blue_digimon(d)) {
        return Ok(Outcome::Nothing);
    }
    common::play_one_card_from_zones_step(ctx, &[Zone::Hand], |d| green_le4_free(&d))
}

/// Granted `[On Deletion]` body: "Trash the top card of YOUR security stack" — `ctx.controller` is
/// the host's OWNER (the opponent who controls the granted Digimon), so this trashes THAT player's
/// security top (Q2241).
fn granted_on_deletion_trash_security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-105",
    name: "スパイキングフィニッシュ",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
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
                "[Main] Until the end of your opponent's turn, 1 of your opponent's Digimon gains \"[On Deletion] Trash the top card of your security stack.\" Then, if you have a blue Digimon in play, you may play 1 green level 4 or lower Digimon card with the [Free] trait from your hand without paying the cost.",
                "【メイン】次の相手のターン終了まで、相手のデジモン1体に「【消滅時】自分のセキュリティを上から1枚破棄する。」の効果を与える。その後、青の自分のデジモンがいるとき、自分の手札から、特徴に「フリー」を持つ緑のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【主要】在下一個對方回合結束前，造成對方1隻數碼寶貝「【消滅時】從我方安全區最上面廢除1張卡片。」的效果。之後，場上存在我方藍色數碼寶貝時，從我方手牌中，1張擁有「自由種」特徵綠色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【主要】直到下个对方的回合结束为止，给与对方的1只数码宝贝“【消灭时】丢弃我方安防区最上方的1张卡牌。”效果。此后，当我方的场上存在蓝色数码宝贝时，可以从我方的手牌中，不支付费用登场1张拥有“自由”特征且等级不高于Lv.4的绿色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Trash the top card of your security stack.",
                "【消滅時】自分のセキュリティを上から1枚破棄する。",
                "【消滅時】從我方安全區最上面廢除1張卡片。",
                "【消灭时】丢弃我方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_spiking_strike(ctx),
        }),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion_trash_security(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_spiking_strike(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN: CardDef = CardDef {
        number: "T-GREEN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN_FREE4: CardDef = CardDef {
        number: "T-GF4",
        name: "GreenFree4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        // the attribute cell, as on every real [Free] card — §2-3-2 makes it a trait, so `base_traits` sees it.
        attribute: Attribute::Free,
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
    // A p0 Digimon whose [Main] deletes iid 10 (to fire the granted [On Deletion]).
    fn delete_iid_10(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(10),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_iid_10(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    // [Main]: grant the [On Deletion] body to an opponent Digimon; deleting it trashes the opponent's
    // own security top (Q2241).
    #[test]
    fn main_grants_on_deletion_that_trashes_owners_security() {
        let reg = Registry::new(vec![&CARD, &GREEN, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-105".into()];
        g.players[0].battle.push(inst(1, &["T-GREEN"])); // §4-22 green
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("alive");
        assert!(
            foe.installed()
                .iter()
                .any(|i| i.source == "BT12-105" && i.effect_idx == 1),
            "the [On Deletion] body is installed on the opponent Digimon"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "no deletion yet → security untouched"
        );
    }

    // The granted body itself: firing the [On Deletion] trashes the host owner's security top.
    #[test]
    fn granted_body_trashes_host_owner_security() {
        let mut g = game();
        g.turn = 0; // p0's turn
        // p1's Digimon carries the granted [On Deletion]; p1 has 2 security.
        let mut foe = inst(10, &["T-FOE"]);
        foe.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT12-105".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(foe);
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        // A p0 Digimon with a [Main] that deletes the foe, so the granted [On Deletion] fires.
        let reg = Registry::new(vec![&CARD, &FOE, &DELETER]);
        g.players[0].battle.push(inst(1, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the host owner's (p1's) security top was trashed"
        );
    }

    // [Main] with a blue Digimon: also play a green Lv.4 [Free] for free.
    #[test]
    fn main_with_blue_plays_green_free() {
        let reg = Registry::new(vec![&CARD, &GREEN, &BLUE, &GREEN_FREE4, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-105".into(), "T-GF4".into()];
        g.players[0].battle.push(inst(1, &["T-GREEN"])); // §4-22 green
        g.players[0].battle.push(inst(2, &["T-BLUE"])); // a blue Digimon
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        e.game().players[1].battle[0]
                            .installed()
                            .iter()
                            .any(|i| i.source == "BT12-105" && i.effect_idx == 1)
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GF4")),
            "green Lv.4 [Free] played for free (blue Digimon present)"
        );
    }

    // Regression: "a blue Digimon in play" is the Digimon's CURRENT colour. The
    // printed-green source an effect made blue (§2-2 gained colour, Q1728) IS blue, so the
    // play-free clause is offered. (The printed read answered "green" and skipped it.) The hand
    // candidate predicate (`green_le4_free`) reads a LOOSE hand card, where current = printed —
    // no observable change there.
    #[test]
    fn main_offers_the_play_with_a_digimon_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &GREEN, &GREEN_FREE4, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-105".into(), "T-GF4".into()];
        let mut src = inst(1, &["T-GREEN"]); // printed GREEN (also the §4-22 source)
        src.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(src);
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[
                Answer::Iids(vec![10]),
                Answer::Bool(true),
                Answer::Indices(vec![0]),
            ],
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GF4")),
            "the source is blue NOW ⇒ the green Lv.4 [Free] was played for free"
        );
    }

    // effect[2] [Security]: activates the same [Main] body — grants the [On Deletion] body.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = game();
        g.turn = 1; // p1 attacks; p0's security is BT12-105
        // §16-16: memory must NOT already be on p0's side, or the attack becomes illegal.
        g.memory = 0;
        g.players[1].battle.push(inst(1, &["T-FOE"])); // p1 attacker (the grant target)
        g.players[0].security = vec!["BT12-105".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let attacker = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(
            attacker
                .installed()
                .iter()
                .any(|i| i.source == "BT12-105" && i.effect_idx == 1),
            "[Security] installed the granted [On Deletion] body on the attacker"
        );
    }
    #[test]
    fn security_spiking_strike_granted_deletion_uses_caster_next_opponent_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            for after_expiry in [false, true] {
                let mut game = witness::game(1 - owner);
                game.players[owner].security = vec![SecCard::down("BT12-105".into())];
                let mut blocker = witness::instance(1, &["BT2-065"]);
                blocker.suspended = true;
                game.players[owner].battle = vec![blocker];
                game.players[1 - owner].battle = vec![witness::instance(10, &["ST1-03"])];
                game.players[1 - owner].security = vec![SecCard::down("ST1-03".into())];
                let mut engine = Engine::new(game, &registry);
                assert_eq!(
                    witness::act(
                        &mut engine,
                        &registry,
                        Action::Attack {
                            attacker: 10,
                            target: crate::AttackTargetData::Player
                        }
                    ),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                    StepResult::Idle
                );
                for _ in 0..if after_expiry { 4 } else { 2 } {
                    assert_eq!(
                        witness::act(&mut engine, &registry, Action::Pass),
                        StepResult::Idle
                    );
                }
                assert_eq!(
                    witness::act(
                        &mut engine,
                        &registry,
                        Action::Attack {
                            attacker: 10,
                            target: crate::AttackTargetData::Player
                        }
                    ),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                    StepResult::Idle
                );
                assert!(
                    engine.game().players[1 - owner]
                        .battle
                        .iter()
                        .all(|i| i.iid != 10)
                );
                assert_eq!(
                    engine.game().players[1 - owner].security.len(),
                    usize::from(after_expiry),
                    "Q2241: the granted recipient trashes its owner's security only while the caster's next-opponent deadline is live"
                );
            }
        }
    }
}
