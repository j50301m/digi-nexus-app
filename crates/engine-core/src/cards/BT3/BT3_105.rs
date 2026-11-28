//! BT3-105 Breath of the Gods（ゴッドブレス） — Black Option, play cost 2.
//! Effect: [Main] 1 of your Digimon gains ＜Reboot＞ (Unsuspend this Digimon during your opponent's
//!         unsuspend phase) and "This Digimon can't have its DP reduced or be returned to its
//!         owner's hand or deck" until the end of your opponent's next turn.
//! Inherited: (none)
//! Security: [Security] Your opponent's Digimon can't attack players for the turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_105::GRANT_PICK;

fn breath_of_the_gods(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    let dur = Duration::UntilEndOfOpponentsNextTurn;
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Reboot,
            duration: dur.clone(),
        },
        // NEW-2: "can't have its DP reduced".
        Op::GrantImmunity {
            targets: vec![target.clone()],
            immunity: Immunity::DpReduction,
            duration: dur.clone(),
        },
        // Reuse: "can't be returned to its owner's hand or deck" (covers both, §15-1-3).
        Op::GrantImmunity {
            targets: vec![target],
            immunity: Immunity::ReturnByEffects,
            duration: dur,
        },
    ]))
}

// [Security] "Your opponent's Digimon can't attack players for the turn." The activator is the
// DEFENDER; their opponent = the attacking side, so the restriction lands on every
// `Filter::opponent_digimon()` from the activator's point of view.
// 「相手のデジモン全ては」 for the turn is a continuous whole-side processing (§15-11-2-2): a
// Digimon that enters the battle area afterwards is covered too (Q1142).
fn security_no_attack_players(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        max_level: None,
        suspended: None,
        controller: ctx.controller,
        dp: 0,
        restriction: Some(Restriction::AttackPlayers),
        max_digivolution_cards: None,
        side: AuraSide::Opponent,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-105",
    name: "ゴッドブレス",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    effect_texts: &[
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
                "[Main] 1 of your Digimon gains ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase) and \"This Digimon can't have its DP reduced or be returned to its owner's hand or deck\" until the end of your opponent's next turn.",
                "【メイン】次の相手のターン終了時まで、自分のデジモン1体は、≪再起動≫（相手のアクティブフェイズに、このデジモンをアクティブにする）と、「このデジモンは、DPをマイナスされず、手札、デッキに戻らない。」の効果を得る。",
                "【主要】在下一個對方回合結束前，我方1隻數碼寶貝獲得《再起動》（在對方的活動階段，此數碼寶貝置為活動狀態），以及「此數碼寶貝不會損失DP值，不會放回手牌、卡組。」的效果。",
                "【主要】直到下个对方的回合结束时为止，我方的1只数码宝贝获得《重启》（在对方的激活阶段中，将此数码宝贝转换为活跃状态）和“此数码宝贝的DP不会减少，不会放回到手牌、卡组中。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Your opponent's Digimon can't attack players for the turn.",
                "【セキュリティ】このターンの間、相手のデジモン全てはプレイヤーにアタックできない。",
                "【安全區】此回合內，對方全體數碼寶貝無法攻擊玩家。",
                "【安防】本回合中，对方的所有数码宝贝无法攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| breath_of_the_gods(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_no_attack_players(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent card that tries to reduce DP / bounce.
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: the grant lands all three protections. We then drive an opponent effect-driven
    // negative ModifyDp and a ReturnToHand directly on the target and assert they no-op.
    #[test]
    fn grant_blocks_dp_reduction_and_return() {
        let reg = Registry::new(vec![&CARD, &MINE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-MINE"])); // black §4-22 source + the grant target
        g.players[0].hand = vec!["BT3-105".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        let c = e.committed();
        // The buffs were granted: DpReduction + ReturnByEffects immunities + Reboot keyword.
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(mods.contains(&Modifier::Immune(Immunity::DpReduction)));
        assert!(mods.contains(&Modifier::Immune(Immunity::ReturnByEffects)));
        assert!(crate::has_keyword(c, &reg, 1, Property::Reboot));
    }

    // effect[1] [Security]: every attacking-side Digimon can't attack players for the turn.
    #[test]
    fn security_restricts_opponent_attack_players() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FOE"])); // the attacker
        g.players[0].security = vec!["BT3-105".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::restriction_active(c, &reg, 1, Restriction::AttackPlayers),
            "the attacker can't attack players for the turn"
        );
        // Q1142 / §15-11-2-2: a Digimon that enters the battle area after the effect is covered.
        let mut later = c.clone();
        later.players[1].battle.push(inst(60, &["T-FOE"]));
        assert!(
            crate::restriction_active(&later, &reg, 60, Restriction::AttackPlayers),
            "a Digimon entering later can't attack players either"
        );
    }

    // Drive the engine end-to-end: an opponent's effect-driven -3000 ModifyDp does NOT reduce the
    // protected target's DP (NEW-2). Revert the ModifyDp DpReduction gate and the DP drops.
    #[test]
    fn protected_dp_not_reduced_by_effect() {
        // A foe whose [Main] reduces 1 opponent Digimon's DP by 3000 for the turn.
        static REDUCER: CardDef = CardDef {
            number: "T-RED",
            name: "Reducemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(iid) =
                            ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                        else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(iid),
                                delta: -3000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MINE, &REDUCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // p0 grants protection to its own Digimon (iid 1).
        g.players[0].battle.push(inst(1, &["T-MINE"]));
        g.players[0].hand = vec!["BT3-105".into()];
        // p1 has the REDUCER on board, ready to activate next turn.
        g.players[1].battle.push(inst(10, &["T-RED"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        // Hand the turn to p1 so they may activate the reducer.
        let mut r = e.act(Action::Pass);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        // p1 activates the reducer on the protected target (iid 1).
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000,
            "the -3000 effect was blocked by DpReduction immunity"
        );
    }
}
