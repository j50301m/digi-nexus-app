//! EX4-018 MailBirdramon（メイルバードラモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Machine]/[Blue Flare].
//! Digivolve: Blue/Black Lv.3: Cost 3 (§4-24 dual-colour = two single-colour OR lines).
//! [Effect]
//!   [On Play] 1 of your opponent's Digimon with the lowest level gains "[When Attacking] Lose 2
//!     memory" until the end of your opponent's turn.
//!   [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//! Q&A:
//!   Q3459 — the SPECIFIED target keeps the granted effect until the end of the opponent's turn even
//!     if a different Digimon later becomes the lowest level.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_018::GRANT_PICK;

fn on_play_grant_lowest(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    // levelled opponent Digimon only (a level-less 0-DP top is excluded from "lowest level").
    let min_lv = CardNumber::lowest(opps.iter().map(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));
    if !min_lv.exists() {
        return Ok(Outcome::Nothing);
    }
    let ties: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
                == min_lv
        })
        .collect();
    let target = if ties.len() == 1 {
        ties.first().cloned()
    } else {
        ctx.pick_from_iids_prompt(ties, 1, 1, &GRANT_PICK)?
            .first()
            .cloned()
    };
    match target {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::GrantEffect {
            targets: vec![iid],
            source: "EX4-018".to_string(),
            effect_idx: 2, // the granted [When Attacking] Lose 2 memory body
            expires: Duration::UntilEndOfOpponentsNextTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

fn granted_when_attacking_lose_memory(ctx: &Ctx) -> RunResult {
    // Runs with `controller` = the recipient's owner (the opponent), so the opponent loses 2 memory.
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -2,
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "EX4-018",
    name: "メイルバードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    prints_save: true,
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::BLUE_FLARE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] 1 of your opponent’s Digimon with the lowest level gains \"[When Attacking] Lose 2 memory\" until the end of your opponent's turn.",
                "【登場時】次の相手のターン終了まで、最もLv.の低い相手のデジモン1体に「【アタック時】メモリー-2。」の効果を与える。",
                "【登場時】在下一個對方回合結束前，造成對方1隻Lv.最低的數碼寶貝「【攻擊時】記憶體-2。」的效果。",
                "【登场时】直到下个对方的回合结束为止，给与对方1只Lv.最低的数码宝贝“【攻击时】内存值-2。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Lose 2 memory",
                "【アタック時】メモリー-2。",
                "【攻擊時】記憶體-2。",
                "【攻击时】内存值-2。",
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
                run: |ctx| on_play_grant_lowest(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_when_attacking_lose_memory(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A Tamer to receive the ＜Save＞d card, and a Tamer whose [Main] deletes instance 1.
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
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
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [On Deletion] ＜Save＞ (effect index 1): the deleted MailBirdramon goes under your Tamer.
    #[test]
    fn on_deletion_save_places_self_under_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC, &LOW, &HIGH, &TAMER, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-018"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].battle.push(inst(3, &["T-KILL"])); // also a Tamer → the destination is a pick
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 3 },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "MailBirdramon was deleted"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack()),
            Some(vec!["EX4-018".to_string(), "T-TAM".to_string()]),
            "＜Save＞ placed it under the Tamer"
        );
    }

    // The GRANTED [When Attacking] body (effect index 2): the opponent's lowest-level Digimon
    // carries it, so THEIR attack costs THEM 2 memory.
    #[test]
    fn granted_when_attacking_costs_the_opponent_two_memory() {
        let reg = Registry::new(vec![&CARD, &SRC, &LOW, &HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX4-018".into()];
        g.players[0].security = vec![SecCard::down("T-SRC".into())];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        g.players[1].battle.push(inst(10, &["T-LOW"])); // level 3 — the unique lowest
        g.players[1].battle.push(inst(11, &["T-HIGH"])); // level 5
        g.players[1].deck = vec!["T-LOW".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            e.committed().memory,
            8 - 5,
            "the printed play cost was paid"
        );
        act_scripted(&mut e, Action::Pass, &[]); // hand the turn over
        let before = e.committed().memory;
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.memory - before,
            2,
            "the granted box moved 2 memory off the attacking opponent (P0-VIEW: +2)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-5 one is untouched — the grant went to the lowest-level Digimon"
        );
    }

    #[test]
    fn on_play_grants_lose_memory_to_lowest_level_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC, &LOW, &HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 5; // afford the cost-5 hard play (the [On Play] effect fires only on a PLAY)
        g.players[0].hand = vec!["EX4-018".into()];
        g.players[1].battle.push(inst(10, &["T-LOW"])); // level 3 — lowest
        g.players[1].battle.push(inst(11, &["T-HIGH"])); // level 5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // The lowest-level opponent (iid 10) got the granted box installed.
        let low = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert!(
            low.installed()
                .iter()
                .any(|g| g.source == "EX4-018" && g.effect_idx == 2),
            "the granted [When Attacking] Lose 2 memory was installed on the lowest-level opponent"
        );
        let high = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("still on field");
        assert!(
            !high.installed().iter().any(|g| g.source == "EX4-018"),
            "the higher-level opponent was NOT granted the effect"
        );
    }
    #[test]
    fn security_played_mailbirdramon_granted_attack_runs_through_next_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::kaiser_game(owner, "EX4-018", "BT10-025");
            game.players[owner].security = vec![SecCard::down("ST2-15".into()); 4];
            let before = game.memory;
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::Idle
            );
            assert_eq!(
                engine.game().memory,
                before,
                "the initial attack's When Attacking timing has already passed"
            );
            for _ in 0..2 {
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
            }
            let before = engine.game().memory;
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player
                    }
                ),
                StepResult::Idle
            );
            assert_eq!(
                engine.game().memory,
                before + if owner == 0 { 2 } else { -2 },
                "the recipient loses2 during the next opponent turn, not the caster"
            );
            for _ in 0..2 {
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
            }
            let before = engine.game().memory;
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player
                    }
                ),
                StepResult::Idle
            );
            assert_eq!(
                engine.game().memory,
                before,
                "the later opponent turn no longer has the granted effect"
            );
        }
    }
}
