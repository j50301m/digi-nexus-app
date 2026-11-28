//! BT15-095 Impact of Knowledge（知識の激突） — Option / Green / play 3
//! [Effect]
//!   [Main] Suspend 1 of your opponent's Digimon. Then, if you have a Tamer with [Izzy Izumi] in its
//!     name, until the end of your opponent's turn, 1 of their Digimon gains "[On Deletion] Trash the
//!     top card of your security stack."
//! [Inherited] (none)
//! [Security] Suspend 1 of your opponent's Digimon. Then, add this card to the hand.
//! Q&A: Q2591 — once granted (conditions met at activation), the body persists until the opponent's
//!   turn-end even if you LATER lose the [Izzy Izumi] Tamer (a granted duration is fixed at grant time).
//!
//! Whole-card ownership. Boxes:
//!
//! - effect[2] GRANTED `[On Deletion]`: "Trash the top card of YOUR security stack." The grant runs
//!   with `controller` = the recipient's owner (the opponent), so "your" = the opponent → trash the
//!   OPPONENT's own security top (the BT14-095 grant-runs-as-recipient idiom).
//!
//! - `[Security]`: suspend 1 opponent Digimon, then add this card to hand.

use crate::card_query::catalog::bt15_095 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_095::GRANT_PICK;
use crate::decision::prompt::catalog::bt15_095::SUSPEND_PICK;

/// Whether the controller has a battle-area Tamer with [Izzy Izumi] in its name.
fn controls_izzy(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
            && ctx.matches_name(&i.iid(), &query::NAME_CONTAINS_1)
    })
}

fn main_body(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| grant_with_izzy(ctx),
        ));
    }
    grant_with_izzy(ctx)
}

fn grant_with_izzy(ctx: &Ctx) -> RunResult {
    if !controls_izzy(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantEffect {
                targets: vec![iid],
                source: "BT15-095".into(),
                effect_idx: 2,
                expires: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

fn security_body(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Suspend 1 of your opponent's Digimon." (the security version has NO Izzy clause)
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    // "Then, add this card to the hand."
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

/// effect[2] GRANTED `[On Deletion]`: "Trash the top card of YOUR security stack." Runs with
/// `controller` = the recipient's owner (the opponent), so trash THAT player's security top.
fn granted_on_deletion_trash_security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-095",
    name: "知識の激突",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 1 of your opponent's Digimon. Then, add this card to the hand.",
                "【セキュリティ】相手のデジモン1体をレストさせる。その後、このカードを手札に加える。",
                "【安全區】使對方1隻數碼寶貝休息。之後，將這張卡片加入手牌。",
                "【安防】将对方的1只数码宝贝转换为休息状态。此后，此卡牌加入手牌。",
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
                "[Main] Suspend 1 of your opponent's Digimon. Then, if you have a Tamer with [Izzy Izumi] in its name, until the end of your opponent's turn, 1 of their Digimon gains \"[On Deletion] Trash the top card of your security stack.\"",
                "【メイン】相手のデジモン1体をレストさせる。その後、名称に「泉光子郎」を含む自分のテイマーがいるなら、相手のターン終了まで、相手のデジモン1体に「【消滅時】自分のセキュリティを上から1枚破棄する。」の効果を与える。",
                "【主要】使對方1隻數碼寶貝休息。之後，若場上存在我方名稱包含「泉光子郎」的馴獸師，在對方回合結束前，造成對方1隻數碼寶貝「【消滅時】從我方安全區最上面廢除1張卡片。」的效果。",
                "【主要】将对方的1只数码宝贝转换为休息状态。此后，若我方场上存在名称中包含“泉光子郎”的驯兽师，则直到对方的回合结束为止，给与对方的1只数码宝贝“【消灭时】丢弃我方安防区最上方的1张卡牌。”效果。",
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
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_body(ctx),
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static IZZY: CardDef = CardDef {
        number: "T-IZZY",
        name: "泉光子郎",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GRN3: CardDef = CardDef {
        number: "T-G3",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] with [Izzy Izumi]: suspend an opponent Digimon, then grant another the [On Deletion] body.
    #[test]
    fn main_suspends_and_grants_with_izzy() {
        for initially_suspended in [false, true] {
            let reg = Registry::new(vec![&CARD, &IZZY, &FOE]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, "T-IZZY")); // Izzy Tamer (green §4-22)
            g.players[0].hand = vec!["BT15-095".into()];
            g.players[1]
                .battle
                .push(inst(10, "T-FOE").with_suspended(initially_suspended));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { .. } => {
                        if e.decision().unwrap().prompt.label.as_ref() == Some(&GRANT_PICK) {
                            assert!(e.game().players[1].battle[0].suspended);
                        }
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            let c = e.committed();
            let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
            assert!(foe.suspended, "the opponent Digimon was suspended");
            assert!(
                foe.installed()
                    .iter()
                    .any(|i| i.source == "BT15-095" && i.effect_idx == 2),
                "with Izzy, the opponent Digimon got the granted [On Deletion] body"
            );
        }
    }

    // [Main] without [Izzy Izumi]: suspend only — no grant.
    #[test]
    fn main_suspends_only_without_izzy() {
        let reg = Registry::new(vec![&CARD, &GRN3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-G3")); // green, NOT Izzy
        g.players[0].hand = vec!["BT15-095".into()];
        g.players[1].battle.push(inst(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(foe.suspended, "suspended");
        assert!(
            !foe.installed().iter().any(|i| i.source == "BT15-095"),
            "no Izzy → no grant"
        );
    }

    // effect[2]: a granted opponent Digimon, when deleted, trashes the OPPONENT's OWN security top.
    #[test]
    fn granted_on_deletion_trashes_owner_security() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        let mut foe = inst(10, "T-FOE");
        foe.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT15-095".into(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(foe);
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        // A stand-in [Main] that deletes iid 10.
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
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
                            iid: ctx.game.test_reference(10),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE, &DELETER]);
        g.players[0].battle.push(inst(1, "T-DEL"));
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
            "the granted Digimon was deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's OWN security top was trashed on deletion"
        );
    }

    // [Security]: suspend 1 opponent Digimon, then add this card to hand.
    #[test]
    fn security_suspends_and_adds_self() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-FOE")); // p1 attacker (an opponent Digimon to suspend)
        g.players[0].security = vec!["BT15-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "[Security] suspended"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT15-095".to_string()),
            "Impact of Knowledge added to hand"
        );
    }
}
