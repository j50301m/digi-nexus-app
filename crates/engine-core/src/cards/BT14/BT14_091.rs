//! BT14-091 Wave of Reliability（誠実の波濤） — Option / Blue / play 2
//! [Effect]
//!   [Main] Trash any 2 digivolution cards from your opponent's Digimon. Then, if you have a Tamer
//!     with [Joe Kido] in its name, choose 1 of your Digimon. If your opponent has no Digimon with as
//!     many or more digivolution cards as the chosen Digimon, unsuspend it.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect. Then, add this card to the hand.
//!
//! References: §1-3-2, §15-1-5, §15-8-3-7.

use crate::card_query::catalog::bt14_091 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_091::CHOOSE_OWN_PICK;
use crate::decision::prompt::catalog::bt14_091::TRASH_PICK;

/// A battle-area Tamer with [Joe Kido] in its name.
fn controls_joe_kido(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.is_tamer() && d.matches_name(&query::NAME_CONTAINS_1)
    })
}

/// Every (opponent Digimon iid, under-card stack index) pair — the trash candidates. The card label
/// shown is the under-card's name (public, §4-4).
fn opp_digivolution_under_cards(ctx: &Ctx) -> Vec<(Iid, usize, CardId)> {
    let mut out = Vec::new();
    for iid in ctx.all_digimons(Filter::opponent_digimon()) {
        let Some(inst) = ctx.game.instance(&iid) else {
            continue;
        };
        for (i, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            out.push((inst.iid(), i, source_id.to_string()));
        }
    }
    out
}

fn trash_digivolution(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let mut ops: Vec<Op> = Vec::new();
    // "Trash any 2 digivolution cards from your opponent's Digimon."
    let cands = opp_digivolution_under_cards(ctx);
    if !cands.is_empty() {
        let cap = cands.len().min(2) as u8;
        // No "may": §15-1-5 mandatory, §1-3-2 as many as possible — forced at `cap`.
        let picked = ctx.choose_under_locations_prompt(
            &cands
                .iter()
                .map(|&(ref host, position, _)| (host.clone(), position))
                .collect::<Vec<_>>(),
            (cap, cap),
            &TRASH_PICK,
        )?;
        ops.extend(
            Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
                cards: picked,
                count: None,
            })
            .into_ops(),
        );
    }
    Ok(ops)
}

/// "Then, if you have a Tamer with [Joe Kido] in its name, choose 1 of your Digimon. If your
/// opponent has no Digimon with as many or more digivolution cards as the chosen Digimon,
/// unsuspend it." — the counts are read on the board as it stands when this step resolves.
fn joe_kido_unsuspend(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    if !controls_joe_kido(ctx) {
        return Ok(vec![]);
    }
    let Some(chosen) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &CHOOSE_OWN_PICK)?
    else {
        return Ok(vec![]);
    };
    let my_count = digivolution_card_count(ctx.game, &chosen);
    let opp_has_ge = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .any(|iid| digivolution_card_count(ctx.game, iid) >= my_count);
    Ok(if opp_has_ge {
        vec![]
    } else {
        vec![Op::Unsuspend { iid: chosen }]
    })
}

static MAIN_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| trash_digivolution(ctx),
    next: &EffectStage::Process(|ctx, _| Ok(Outcome::Sequence(joe_kido_unsuspend(ctx)?))),
};
static SECURITY_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| trash_digivolution(ctx),
    next: &EffectStage::Then {
        run: |ctx, _| joe_kido_unsuspend(ctx),
        next: &EffectStage::Process(|_, _| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))),
    },
};

pub static CARD: CardDef = CardDef {
    number: "BT14-091",
    name: "誠実の波濤",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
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
                "[Security] Activate this card's [Main] effect. Then, add this card to the hand.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。その後、このカードを手札に加える。",
                "【安全區】發揮此張卡片的【主要】效果。之後，將這張卡片加入手牌。",
                "【安防】发动此卡牌的【主要】效果。此后，此卡牌加入手牌。",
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
                "[Main] Trash any 2 digivolution cards from your opponent's Digimon. Then, if you have a Tamer with [Joe Kido] in its name, choose 1 of your Digimon. If your opponent has no Digimon with as many or more digivolution cards as the chosen Digimon, unsuspend it.",
                "【メイン】相手のデジモンの進化元を選んで2枚破棄する。その後、名称に「城戸丈」を含む自分のテイマーがいるなら、自分のデジモン1体を選ぶ。進化元の枚数が選んだデジモン以上の相手のデジモンがいないなら、そのデジモンをアクティブにする。",
                "【主要】選擇並廢除2張對方數碼寶貝的進化元卡。之後，若場上存在我方名稱包含「城戶丈」的馴獸師，選擇我方1隻數碼寶貝。若場上不存在對方進化元卡張數多於等於選擇的數碼寶貝的數碼寶貝，該數碼寶貝置為活動狀態。",
                "【主要】选择并丢弃对方数码宝贝的2张进化源。此后，若我方场上存在名称中包含“城户丈”的驯兽师，则选择我方的1只数码宝贝。若对方场上不存在进化源张数与选中数码宝贝进化源张数相同或更多的数码宝贝，则将该数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_STAGES,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &SECURITY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static JOE: CardDef = CardDef {
        number: "T-JOE",
        name: "城戸丈",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main] with Joe Kido: trash 2 opp dvc → opp now has fewer → unsuspend the chosen own Digimon.
    #[test]
    fn main_trashes_dvc_then_unsuspends_with_joe() {
        let reg = Registry::new(vec![&CARD, &BLUE, &UNDER, &JOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-JOE"], false)); // Joe Kido (also blue §4-22)
        // chosen own Digimon: a 1-card stack (0 dvc) — suspended, to be unsuspended.
        g.players[0].battle.push(inst(2, &["T-BLUE"], true));
        g.players[0].hand = vec!["BT14-091".into()];
        // opponent Digimon with 2 under-cards (2 dvc) — after trashing both it has 0 ≥ chosen's 0? Yes
        // (0 >= 0). So to make the unsuspend fire, trash BOTH → opp count 0, chosen count 0 → 0>=0 is
        // TRUE → would NOT unsuspend. Use a chosen with MORE dvc than the post-trash opp. Instead, give
        // the chosen Digimon 1 dvc and trash the opp's down to 0 (0 >= 1 false → unsuspend).
        // 1 dvc
        *g.players[0]
            .battle
            .iter_mut()
            .find(|i| i.iid == 2)
            .unwrap()
            .stack_mut() = vec!["T-UND".into(), "T-BLUE".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-UND", "T-UND", "T-BLUE"], false)); // 2 dvc
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // trash both opp under-cards (positions 0,1 in the candidate list)
                DecisionKind::ChooseCards { options, .. } if options.len() == 2 => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // opponent Digimon dropped to 0 dvc (1-card stack).
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(foe.stack().len(), 1, "both opponent under-cards trashed");
        // chosen own Digimon unsuspended (opp 0 < chosen's 1).
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the chosen Digimon unsuspended (no opp Digimon with ≥ its dvc count)"
        );
    }

    // The step-1 trash is BLOCKED (the opponent's stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so the opponent Digimon still holds its 2
    // digivolution cards when the [Joe Kido] clause resolves. The continuation reads the real
    // board: 2 ≥ the chosen Digimon's 1 ⇒ it is NOT unsuspended (a pre-op prediction of "0 left"
    // would have unsuspended it).
    #[test]
    fn blocked_trash_keeps_the_chosen_digimon_suspended() {
        let reg = Registry::new(vec![&CARD, &BLUE, &UNDER, &JOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-JOE"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-UND", "T-BLUE"], true)); // chosen: 1 dvc, suspended
        g.players[0].hand = vec!["BT14-091".into()];
        let mut shielded = inst(10, &["T-UND", "T-UND", "T-BLUE"], false); // 2 dvc
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } if options.len() == 2 => {
                    e.answer_choice(Answer::Indices(vec![0, 1])) // try to trash both under-cards
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            foe.stack().len(),
            3,
            "the trash was blocked — both under-cards remain"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the opponent still has a Digimon with ≥ the chosen Digimon's dvc count ⇒ no unsuspend"
        );
    }

    // [Main] without Joe Kido: only the trash happens (no unsuspend clause).
    #[test]
    fn main_without_joe_only_trashes() {
        let reg = Registry::new(vec![&CARD, &BLUE, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BLUE"], false)); // blue §4-22 colour (NOT Joe)
        g.players[0].hand = vec!["BT14-091".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-UND", "T-BLUE"], false)); // 1 dvc
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(foe.stack().len(), 1, "the chosen under-card trashed");
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK91",
        name: "Attackmon91",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // With no targets and no Joe Kido, the real Main still finishes before the return.
    #[test]
    fn a_body_that_does_nothing_still_adds_this_card_to_the_hand() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK91"], false));
        g.players[0].security = vec!["BT14-091".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|x| x == "BT14-091"),
            "the second printed processing runs on its own"
        );
    }

    #[test]
    fn security_activates_main_then_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &UNDER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK91"], false));
        g.players[1]
            .battle
            .push(inst(2, &["T-UND", "T-ATK91"], false)); // 1 dvc, drives the trash pick
        g.players[0].security = vec!["BT14-091".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT14-091"),
            "the [Security] activation returned it to the hand"
        );
    }
}
