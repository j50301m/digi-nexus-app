//! BT12-018 Gallantmon（デュークモン） — digimon / red / Lv.6 / DP 12000 / play 12 / Mega / Virus / [Holy Warrior]·[Royal Knight].
//! Digivolve: colors red; cost 4; level 5.
//! Effect: ≪突進≫（このデジモンがアタックしたとき、アタックの対象を最もDPの高いアクティブ状態の相手のデジモン1体に変更できる）【進化時】DP6000以下の相手のデジモン1体を消滅させる。【アタック時】DP6000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、相手のセキュリティを上から1枚破棄する。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_018::DELETE_PICK;

fn delete_6000_candidates(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| ctx.dp(iid) <= CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus()))
        .collect()
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let cands = delete_6000_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
    {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid: iid.clone() }])),
        None => Ok(Outcome::Nothing),
    }
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let cands = delete_6000_candidates(ctx);
    let target = if cands.is_empty() {
        None
    } else {
        ctx.pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
    };
    // "If no opponent's Digimon was deleted by this effect" — read from the applied report.
    delete_or_else(ctx, target, move |_ctx| {
        Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
            player: opp,
            n: 1,
        }]))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT12-018",
    name: "デュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【進化時】DP6000以下の相手のデジモン1体を消滅させる。",
                "【進化時】消滅對方1隻DP值6000以下的數碼寶貝。",
                "【进化时】消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Delete 1 of your opponent's Digimon with 6000 DP or less. If no opponent's Digimon was deleted by this effect, trash the top card of your opponent's security stack.",
                "【アタック時】DP6000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】消滅對方1隻DP值6000以下的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【攻击时】消灭对方1只DP不高于6000的数码宝贝。当通过此效果没有消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FOE5K: CardDef = CardDef {
        number: "T-F5K",
        name: "Foe5kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE10K: CardDef = CardDef {
        number: "T-F10K",
        name: "Foe10kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving] deletes a ≤6000 opponent Digimon.
    #[test]
    fn digivolving_deletes_6000() {
        let reg = Registry::new(vec![&CARD, &RED5, &FOE5K, &FOE10K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R5"], false));
        g.players[0].hand = vec!["BT12-018".into()];
        g.players[0].deck = vec!["T-R5".into()];
        g.players[1].battle.push(inst(10, &["T-F5K"], false));
        g.players[1].battle.push(inst(11, &["T-F10K"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "5000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "10000 foe survives"
        );
    }

    // [When Attacking] with NO ≤6000 target → trash the opponent's top security card instead.
    // Attack a SUSPENDED >6000 Digimon directly: there is no unsuspended opponent Digimon so ＜Raid＞
    // auto-declines, and attacking a Digimon (not the player) means the attack performs no §13 player
    // security check — so the ONLY thing that touches security is the effect's trash. Memory on the
    // turn player's (p0) side so the turn doesn't auto-pass mid-resolution.
    #[test]
    fn attacking_with_no_target_trashes_security() {
        let reg = Registry::new(vec![&CARD, &FOE10K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-018"], false));
        // 10000 > 6000 → not deletable; SUSPENDED so it can be attacked directly AND is not a ＜Raid＞
        // (highest-DP UNSUSPENDED) candidate.
        g.players[1].battle.push(inst(11, &["T-F10K"], true));
        g.players[1].security = vec!["T-F10K".into(), "T-F10K".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(11),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            // No ChooseDigimon expected (no ≤6000 target, no ＜Raid＞ candidate). Decline any yes/no.
            r = if matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChoosePendingEffect { .. }
            ) {
                e.answer_choice(Answer::Number(0))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no ≤6000 target → effect trashed 1 security"
        );
    }

    // [When Attacking] WITH a ≤6000 target → delete it (and NO security trash by the effect).
    // The deletable foe is SUSPENDED and is also the attack target; there is no unsuspended opponent
    // Digimon so ＜Raid＞ auto-declines, and attacking a Digimon performs no §13 player security check —
    // so security is touched only if the effect (wrongly) trashes it.
    #[test]
    fn attacking_deletes_and_does_not_trash_security() {
        let reg = Registry::new(vec![&CARD, &FOE5K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-018"], false));
        // 5000 ≤ 6000 → deletable; SUSPENDED so it can be the direct attack target and is not a ＜Raid＞
        // candidate (＜Raid＞ retargets only to UNSUSPENDED Digimon).
        g.players[1].battle.push(inst(10, &["T-F5K"], true));
        g.players[1].security = vec!["T-F5K".into(), "T-F5K".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The only ChooseDigimon is the effect's mandatory "delete 1 ≤6000" pick.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "5000 foe deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "a target was deleted → security NOT trashed"
        );
    }

    // (Q1814's family): the only ≤6000 target can't be deleted by effects — the pick is
    // still mandatory, the deletion is prevented, and "no opponent's Digimon was deleted by this
    // effect" is read from the applied report ⇒ the opponent's top security card is trashed.
    #[test]
    fn attacking_trashes_security_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IMMUNE, &FOE10K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-018"], false));
        // 5000 ≤ 6000 → the only (forced) delete target, but immune; SUSPENDED so it is neither
        // the attack target nor a ＜Raid＞ candidate — the battle never touches it.
        g.players[1].battle.push(inst(10, &["T-IMM"], true));
        // The direct attack target: 10000 > 6000 (never a delete candidate), SUSPENDED; attacking a
        // Digimon performs no §13 player security check, so only the effect can touch security.
        g.players[1].battle.push(inst(11, &["T-F10K"], true));
        g.players[1].security = vec!["T-F10K".into(), "T-F10K".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(11),
        });
        let mut picked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune target is still offered");
                    picked = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            picked,
            "the delete pick is mandatory even for an immune target"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "chosen but not deleted ⇒ the top security card is trashed"
        );
    }
}
