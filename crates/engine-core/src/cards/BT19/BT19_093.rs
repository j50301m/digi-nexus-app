//! BT19-093 Queen Device（クイーン・デヴァイス） — Option / Yellow / play cost 3 / [Device].
//! Effect:
//!   While you don't have [Queen Device] in the battle area, you may ignore this card's color
//!     requirements.
//!   When this card is trashed from the battle area, until the end of your opponent's turn, 1 of their
//!     Digimon can't activate [When Digivolving] effects and gets -3000 DP.
//!   [Main] Until the end of your opponent's turn, 1 of their Digimon can't activate [When Digivolving]
//!     effects and gets -3000 DP. Then, place this card in the battle area.
//! Inherited: (none)
//! Security: [Security] Give 2 of your opponent's Digimon ＜Security A. -2＞ for the turn. Then, add
//!   this card to the hand.
//!
//! References: Q3166, Q5546-Q5550.

use crate::card_query::catalog::bt19_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_093::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt19_093::SEC_PICK;

/// The shared debuff: "until the end of your opponent's turn, 1 of their Digimon can't activate
/// [When Digivolving] effects and gets -3000 DP." Used by BOTH the `{Trash}` reactor and the [Main].
fn debuff_one_opp(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let dur = until_their_turn_end(ctx);
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Vec::new()); // no opponent Digimon to debuff
    };
    Ok(vec![
        Op::ModifyDp {
            iid: target.clone(),
            delta: -3000,
            duration: dur.clone(),
        },
        Op::Restrict {
            iid: target,
            restriction: Restriction::WhenDigivolvingEffects,
            duration: dur,
        },
    ])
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
    Ok(Outcome::Sequence(debuff_one_opp(ctx)?))
}

// [Main]: the same debuff, then place this card in the battle area.
fn main_effect(ctx: &Ctx) -> RunResult {
    let mut ops = debuff_one_opp(ctx)?;
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

// [Security]: give 2 opponent Digimon ＜Security A. -2＞ for the turn, then add this card to the hand.
fn security(ctx: &Ctx) -> RunResult {
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
    let mut ops: Vec<Op> = Vec::new();
    if !opp_digimon.is_empty() {
        let n = opp_digimon.len().min(2) as u8;
        let targets = ctx.pick_from_iids_prompt(opp_digimon, n, n, &SEC_PICK)?;
        if !targets.is_empty() {
            ops.push(Op::GrantKeyword {
                targets,
                keyword: Kw::SecurityAttack(-2),
                duration: Duration::ThisTurn,
            });
        }
    }
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-093",
    name: "クイーン・デヴァイス",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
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
                "[Main] Until the end of your opponent's turn, 1 of their Digimon can't activate [When Digivolving] effects and gets -3000 DP. Then, place this card in the battle area.",
                "【メイン】相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、DP-3000。その後、このカードをバトルエリアに置く。",
                "【主要】在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果、DP值-3000。之後，將這張卡片放置在戰鬥區。",
                "【主要】直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果，且DP-3000。此后，将此卡牌置于战斗区。",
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
                "[Security] Give 2 of your opponent's Digimon ＜Security A. -2＞ for the turn. Then, add this card to the hand.",
                "【セキュリティ】ターン終了まで、相手のデジモン2体に≪Sアタック-2≫を与える。その後、このカードを手札に加える。",
                "【安全區】在回合結束前，造成對方2隻數碼寶貝《S攻擊-2》。之後，將這張卡片加入手牌。",
                "【安防】直到回合结束为止，给与对方的2只数码宝贝《安防攻击-2》效果。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from the battle area, until the end of your opponent's turn, 1 of their Digimon can't activate [When Digivolving] effects and gets -3000 DP.",
                "このカードがバトルエリアから破棄されたとき、相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、DP-3000。",
                "這張卡片從戰鬥區中被廢除時，在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果、DP值-3000。",
                "当此卡牌从战斗区中被丢弃时，直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果，且DP-3000。",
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
    // A Digimon whose [When Attacking] trashes 1 of your own battle Options — drives the N3 trash of
    // Queen Device (the BT19-062 Cyberdramon idiom).
    static TRASHER: CardDef =
        CardDef {
            number: "T-TRASH",
            name: "Trashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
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
        Registry::new(vec![&CARD, &OPP, &TRASHER])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: debuff 1 opponent Digimon (−3000 + can't activate [When Digivolving]) AND place the Option
    // in the battle area.
    #[test]
    fn main_debuffs_and_places_in_battle() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-093".into()];
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        assert_eq!(
            effective_dp(c, &reg, 2),
            2000,
            "-3000 DP applied (5000 → 2000)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-093")),
            "the Option was placed in the battle area"
        );
    }

    // N3: trashing Queen Device from the battle area fires its debuff on an opponent Digimon (the card's
    // OWN trashing — the common, correct case).
    #[test]
    fn trashed_from_battle_fires_debuff() {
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
            .push(inst(5, &["BT19-093"]).with_effect_placement()); // Queen Device in the battle area
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        g.players[1].security = vec![SecCard::down("T-OPP".into())]; // attacker (9000) survives vs 5000 sec
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "Queen Device was trashed from battle"
        );
        assert_eq!(
            effective_dp(c, &reg, 2),
            2000,
            "N3 reactor applied -3000 to the opponent Digimon"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Restrict(Restriction::WhenDigivolvingEffects))),
            "N3 reactor also applied the [When Digivolving] restriction"
        );
    }

    // [Security]: give up to 2 opponent Digimon ＜Security A. -2＞ and add this card to the hand.
    #[test]
    fn security_secatk_minus_two_and_to_hand() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OPP"])); // p0 attacks p1's security
        g.players[0].battle.push(inst(3, &["T-OPP"])); // p0 Digimon (opponent of the security owner)
        g.players[1].security = vec!["BT19-093".into()];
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
        assert!(
            c.players[1].hand.iter().any(|x| x == "BT19-093"),
            "the card was added to the security owner's hand"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(-2)),
            "the opponent's Digimon got ＜Security A. -2＞"
        );
    }
}
