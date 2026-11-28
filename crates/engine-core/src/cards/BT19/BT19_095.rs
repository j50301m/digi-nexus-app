//! BT19-095 Knight Device（ナイト・デヴァイス） — Option / Green / play cost 3 / [Device].
//! Effect:
//!   While you don't have [Knight Device] in the battle area, you may ignore this card's color
//!     requirements.
//!   When this card is trashed from the battle area, 1 of your Digimon gains ＜Piercing＞ and gets
//!     +4000 DP for the turn.
//!   [Main] 1 of your Digimon gains ＜Piercing＞ and gets +4000 DP for the turn. Then, place this card
//!     in the battle area.
//! Inherited: (none)
//! Security: [Security] Suspend 2 of your opponent's Digimon or Tamers. Then, add this card to the hand.
//!
//! References: Q3170.

use crate::card_query::catalog::bt19_095 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_095::BUFF_PICK;
use crate::decision::prompt::catalog::bt19_095::SEC_SUSPEND;

/// The shared buff: "1 of your Digimon gains ＜Piercing＞ and gets +4000 DP for the turn." Used by BOTH
/// the `{Trash}` reactor and the [Main].
fn buff_one_own(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let dur = Duration::ThisTurn;
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? else {
        return Ok(Vec::new()); // no Digimon of yours to buff
    };
    Ok(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Piercing,
            duration: dur.clone(),
        },
        Op::ModifyDp {
            iid: target,
            delta: 4000,
            duration: dur,
        },
    ])
}

/// The opponent's battle-area "Digimon or Tamer" instances — the suspend-target set the AND-only
/// `Filter` can't express.
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

fn waiver(pctx: &PersistentCtx) -> bool {
    !controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.matches_name(&query::PRINTED_1)
    })
}

// N3 "When this card is trashed from the battle area" reactor.
fn on_trashed_from_battle(ctx: &Ctx) -> RunResult {
    let Event::OptionTrashedFromBattle { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.owner == ctx.controller) {
        return Ok(Outcome::Nothing); // "this card" = one of YOUR Options
    }
    Ok(Outcome::Sequence(buff_one_own(ctx)?))
}

// [Main]: the same buff, then place this card in the battle area.
fn main_effect(ctx: &Ctx) -> RunResult {
    let mut ops = buff_one_own(ctx)?;
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

// [Security]: suspend up to 2 opponent Digimon or Tamers, then add this card to the hand.
fn security(ctx: &Ctx) -> RunResult {
    let targets = opponent_digimon_or_tamer(ctx);
    let mut ops: Vec<Op> = Vec::new();
    if !targets.is_empty() {
        let n = targets.len().min(2) as u8;
        let chosen = ctx.pick_from_iids_prompt(targets, n, n, &SEC_SUSPEND)?;
        let batch_targets = chosen;
        ops.extend(
            Simultaneous::Suspend {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-095",
    name: "ナイト・デヴァイス",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::DEVICE],
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your Digimon gains ＜Piercing＞ and gets +4000 DP for the turn. Then, place this card in the battle area.",
                "【メイン】ターン終了まで、自分のデジモン1体は≪貫通≫を得て、DP+4000。その後、このカードをバトルエリアに置く。",
                "【主要】在回合結束前，我方1隻數碼寶貝獲得《貫通》、DP值+4000。之後，將這張卡片放置在戰鬥區。",
                "【主要】直到回合结束为止，我方的1只数码宝贝获得《贯通》效果，且DP+4000。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 2 of your opponent's Digimon or Tamers. Then, add this card to the hand.",
                "【セキュリティ】相手のデジモン/テイマー2体をレストさせる。その後、このカードを手札に加える。",
                "【安全區】使對方2隻數碼寶貝/馴獸師休息。之後，將這張卡片加入手牌。",
                "【安防】将对方的2只数码宝贝/驯兽师转换为休息状态。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from the battle area, 1 of your Digimon gains ＜Piercing＞ and gets +4000 DP for the turn.",
                "このカードがバトルエリアから破棄されたとき、ターン終了まで、自分のデジモン1体は≪貫通≫を得て、DP+4000。",
                "這張卡片從戰鬥區中被廢除時，在回合結束前，我方1隻數碼寶貝獲得《貫通》、DP值+4000。",
                "当此卡牌从战斗区中被丢弃时，直到回合结束为止，我方的1只数码宝贝获得《贯通》效果，且DP+4000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OptionTrashedFromBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_trashed_from_battle(ctx),
            },
        ),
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
                run: |ctx| security(ctx),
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
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPPTAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose [When Attacking] trashes 1 of your own battle Options (the BT19-062 idiom).
    static TRASHER: CardDef =
        CardDef {
            number: "T-TRASH",
            name: "Trashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let me = ctx.controller;
                        let opt = ctx
                            .game
                            .battle(me)
                            .find(|i| {
                                top_card_def(ctx.game, ctx.registry, i.iid())
                                    .is_some_and(|d| d.is_option())
                            })
                            .map(|i| i.iid());
                        Ok(match opt {
                            Some(iid) => crate::OutcomeData::Sequence(vec![
                                crate::OpData::TrashOptionInBattle { iid },
                            ]),
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &MINE, &OPP, &OPPTAMER, &TRASHER])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: buff 1 of your Digimon (+＜Piercing＞ +4000) AND place the Option in the battle area.
    #[test]
    fn main_buffs_own_and_places_in_battle() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MINE"]));
        g.players[0].hand = vec!["BT19-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        let c = e.committed();
        assert_eq!(
            effective_dp(c, &reg, 1),
            8000,
            "+4000 DP applied (4000 → 8000)"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "＜Piercing＞ granted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-095")),
            "the Option was placed in the battle area"
        );
    }

    // N3: trashing Knight Device from the battle area fires its buff on one of YOUR Digimon (own trashing).
    #[test]
    fn trashed_from_battle_fires_buff() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-TRASH"])); // attacker that trashes own Option
        g.players[0]
            .battle
            .push(inst(5, &["BT19-095"]).with_effect_placement()); // Knight Device in the battle area
        g.players[0].battle.push(inst(7, &["T-MINE"])); // the buff target (your Digimon)
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![7]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "Knight Device was trashed from battle"
        );
        assert_eq!(
            effective_dp(c, &reg, 7),
            8000,
            "N3 reactor applied +4000 to your Digimon"
        );
        assert!(
            crate::has_keyword(c, &reg, 7, Property::Piercing),
            "N3 reactor also granted ＜Piercing＞"
        );
    }

    // [Security]: the security OWNER (p1) suspends up to 2 of THEIR opponent's (p0's) Digimon/Tamers and
    // adds this card to their hand.
    #[test]
    fn security_suspends_two_and_to_hand() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OPP"])); // p0's attacker (a Digimon of p1's opponent)
        g.players[0].battle.push(inst(4, &["T-OT"])); // p0's Tamer (the second suspend target)
        g.players[1].security = vec!["BT19-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let picks: Vec<crate::Iid> = options.into_iter().take(2).collect();
                    e.answer_choice(Answer::Iids(picks))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The [Security] owner is p1. Suspend targets are p1's opponent = p0's cards (iids 1 and 4).
        assert!(
            c.players[1].hand.iter().any(|x| x == "BT19-095"),
            "the card was added to p1's hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 4)
                .is_some_and(|i| i.suspended),
            "the opponent's Tamer was suspended by the [Security]"
        );
    }
    #[test]
    fn knight_device_current_turn_buff_does_not_reach_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.players[owner].battle = vec![witness::instance(1, &["ST1-03"])];
            game.players[owner].hand = vec!["BT19-095".into()];
            let base_dp = crate::effective_dp(&game, &registry, 1);
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::UseOption {
                        player: owner,
                        hand_idx: 0,
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::Idle
            );
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 1),
                base_dp + 4000
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Piercing
            ));
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 1),
                base_dp,
                "this-turn DP ends before the opponent's turn"
            );
            assert!(!crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Piercing
            ));
        }
    }
}
