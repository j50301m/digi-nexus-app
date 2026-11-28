//! BT24-057 Docmon（ドクモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / Sup./Appmon / Life / [Doctor].
//! Digivolve: 黒 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [On Play] [On Deletion] Until your opponent's turn ends, 1 of their Digimon can't attack
//!     players.
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect] [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Inherited] (none)
//! Q&A: Q5643 (answer blank in the scrape) — asks whether the link effect activates when the
//!   linked-to Digimon is deleted by an effect; the box below is authored to fire on the HOST's
//!   deletion (the §4-3-5 link-effect reading the question presumes).
//!
//! - BT21 App-card convention: form pieces ("Sup.", "Appmon") + the App attribute ("Life") fold
//!   into `traits`.
//! - `[Security]` = the O3 `Op::PlayThisSecurityCardEndOfBattle` (ST7-06): the revealed Docmon
//!   FIRST fights its §13-1-8-3 Security-Digimon battle, THEN enters for free, firing `[On Play]`.
//! - effect[1]/[2] `[On Play]`/`[On Deletion]` (shared body): MANDATORY pick of 1 opponent Digimon
//!   → `Op::Restrict { AttackPlayers }` until their turn ends (the ST7 O2 restriction).
//! - effect[3] `[Link Effect] [On Deletion]` (`ActiveAt::Link` + `When::OnDeletion`): ＜De-Digivolve
//!   1＞ 1 opponent Digimon when the linked host is deleted (§4-3-5 / Q5648). Live via M18
//!   (`Sim::enqueue_deletion_triggers` scans the deleted instance's `links`, enqueuing the link
//!   cards' `ActiveAt::Link` `OnDeletion` boxes with `iid: None`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_057::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt24_057::NO_ATTACK_PICK;

/// `[Security]`: at the end of the battle, play this card for free (O3).
fn security_play_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

/// `[On Play]`/`[On Deletion]`: 1 opponent Digimon can't attack players until their turn ends.
fn restrict_attack_players(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &NO_ATTACK_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: target,
        restriction: Restriction::AttackPlayers,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[Link Effect] [On Deletion]`: ＜De-Digivolve 1＞ 1 opponent Digimon (fires when the linked-to
/// HOST is deleted — live via M18 deletion-sweep-scans-`links`).
fn link_on_deletion_dedigivolve(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-057",
    name: "ドクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),

    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DOCTOR],
    attribute: Attribute::Life,
    form: Form::AppSuper,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] Until your opponent's turn ends, 1 of their Digimon can't attack players.",
                "【登場時】【消滅時】相手のターン終了まで、相手のデジモン1体はプレイヤーにアタックできない。",
                "【登場時】【消滅時】在對方回合結束前，對方1隻數碼寶貝無法攻擊玩家。",
                "【登场时】【消灭时】直到对方的回合结束为止，对方的1只数码宝贝无法攻击玩家。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【消滅時】相手のデジモン1体を≪退化1≫。",
                "【消滅時】將對方1隻數碼寶貝《退化1》。",
                "【消灭时】将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_end_of_battle(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| restrict_attack_players(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| restrict_attack_players(ctx),
            },
        ),
        // [Link Effect][On Deletion] — live via M18 (deletion sweep scans `links`).
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_on_deletion_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Security] O3: the revealed Docmon fights the §13-1-8-3 security battle FIRST (its 4000
    // deletes the ≤4000 checker), THEN enters the field for free and fires its [On Play]
    // (restricting the surviving opponent attacker's ally).
    #[test]
    fn security_battles_then_plays_then_on_play() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SM"])); // the checker, 3000 (< 4000 → deleted)
        g.players[0].battle.push(inst(2, &["T-SM"])); // the [On Play] restriction target
        g.players[1].security = vec!["BT24-057".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the checker lost the security battle"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-057")),
            "Docmon entered the field at the end of the battle"
        );
        let victim = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("victim");
        assert!(
            victim
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::AttackPlayers))),
            "[On Play] fired: the opponent's Digimon can't attack players"
        );
    }

    // [On Play] from a normal hand play: 1 opponent Digimon can't attack players.
    #[test]
    fn on_play_restricts_attack_players() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-057".into()];
        g.players[1].battle.push(inst(10, &["T-SM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::AttackPlayers))),
            "the opponent's Digimon can't attack players until their turn ends"
        );
    }

    // [On Deletion] (the Top box): deleting Docmon by an opponent effect fires the same
    // restriction — its owner picks the opponent's Digimon.
    #[test]
    fn on_deletion_restricts_attack_players() {
        // A p1 [Main] deleter that targets Docmon at iid 1.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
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
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DEL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-057"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Docmon was deleted"
        );
        let deleter = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("deleter");
        assert!(
            deleter
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::AttackPlayers))),
            "[On Deletion] fired: the deleter can't attack players"
        );
    }

    // [Link Effect][On Deletion] (M18): BT24-057 linked onto a host — deleting the host fires the
    // link box's ＜De-Digivolve 1＞. Revert-proof: without the M18 `links` scan the box never fires.
    #[test]
    fn link_on_deletion_dedigivolves_when_host_deleted() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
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
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // A Lv.4 opponent Digimon over a Lv.3 under-card (§16-12: a Lv.4+ top can be de-digivolved).
        static OPP4: CardDef = CardDef {
            number: "T-OPP4",
            name: "Opp4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static OPP3: CardDef = CardDef {
            number: "T-OPP3",
            name: "Opp3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DEL, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 40;
        // Player 0's host (iid 1) carries BT24-057 as a link card; player 1 deletes it.
        let mut host = inst(1, &["T-OPP3"]);
        host.links_mut().push("BT24-057".into());
        g.players[0].battle.push(host);
        g.players[1].battle.push(inst(9, &["T-DEL"])); // the deleter
        g.players[1].battle.push(inst(20, &["T-OPP3", "T-OPP4"])); // the de-digivolve target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("target survives");
        assert_eq!(
            target.stack(),
            vec!["T-OPP3".to_string()],
            "the deleted host's [Link Effect][On Deletion] ＜De-Digivolve 1＞ peeled the top (M18)"
        );
    }
}
