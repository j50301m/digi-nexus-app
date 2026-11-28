//! BT19-090 Meteor Rock Soul（リュウセイロックダマシー） — Red Option, play cost 3, [Xros Heart].
//! Effect: [Main] Activate 1 of the effects below.
//!           ・You may play 1 [Xros Heart] trait Digimon card with 4000 DP or less from under your
//!             Tamers without paying the cost.
//!           ・By unsuspending 1 of your [Shoutmon EX6] and 1 of your [ShootingStarmon], 1 of your
//!             Digimon may attack a player.
//! Inherited: (none)
//! Security: [Security] You may play 1 [Xros Heart] trait Digimon card with 4000 DP or less from
//!           under your Tamers without paying the cost.
//! Q&A: Q3159 — the "by unsuspending 1 [Shoutmon EX6] and 1 [ShootingStarmon]" cost requires BOTH to
//!   be unsuspended; you can't unsuspend only one (§15-7-3 — a "by doing X" cost can't be partially
//!   paid).

use crate::card_query::catalog::bt19_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_090::EX6_PICK;
use crate::decision::prompt::catalog::bt19_090::MODE_PROMPT;
use crate::decision::prompt::catalog::bt19_090::PLAY_GATE;
use crate::decision::prompt::catalog::bt19_090::PLAY_PICK;
use crate::decision::prompt::catalog::bt19_090::STAR_PICK;

use crate::decision::prompt::catalog::bt19_090::ATTACK_PICK;

use crate::decision::prompt::catalog::bt19_090::MODE_PLAY_XROS_HEART;
use crate::decision::prompt::catalog::bt19_090::MODE_UNSUSPEND_ATTACK;

/// The ≤4000 DP [Xros Heart] Digimon cards stored under the controller's battle-area Tamers, as
/// `(tamer, stack_idx, card)` triples (each strictly below its Tamer's top).
fn xros_heart_under_tamer(ctx: &Ctx) -> Vec<(Iid, usize, CardId)> {
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(ctx.controller) {
        let is_tamer =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !is_tamer {
            continue;
        }
        for (stack_idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            let ok = d.printed_card_type() == CardType::Digimon
                && d.dp().matches(|dp| dp <= 4000)
                && crate::card_query::catalog::bt19_090::TRAIT_EXACT_1.matches(&d);
            if ok {
                cands.push((inst.iid(), stack_idx, source_id.to_string()));
            }
        }
    }
    cands
}

/// Shared body (mode 0 + [Security]): "you may play 1 ≤4000 DP [Xros Heart] Digimon from under your
/// Tamers without paying the cost" — one optional card selection.
fn play_xros_heart_under_tamer(ctx: &Ctx) -> RunResult {
    let cands = xros_heart_under_tamer(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }

    let Some(card) = ctx
        .for_play(
            ctx.controller,
            CardZone::UnderTamer,
            ctx.choose_under_locations_prompt(
                &cands
                    .iter()
                    .map(|&(ref host, position, _)| (host.clone(), position))
                    .collect::<Vec<_>>(),
                (1, 1),
                &PLAY_PICK,
            ),
        )?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayUnderTamerCardAsDigimon {
        card,
    }]))
}

fn attack_a_player(ctx: &Ctx) -> RunResult {
    let candidates = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Player))
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(candidates, 0, 1, &ATTACK_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker,
        scope: OptionalAttackScope::Player,
        end_of_turn: false,
    }]))
}

static PLAY_UNDER: EffectStage = EffectStage::If {
    condition: |ctx, _| !xros_heart_under_tamer(ctx).is_empty(),
    then: &EffectStage::Optional {
        prompt: &PLAY_GATE,
        then: &EffectStage::Process(|ctx, _| play_xros_heart_under_tamer(ctx)),
    },
};

static MAIN: StagedProgram = StagedProgram {
    turn: TurnScope::Unmarked,
    uses_per_turn: 0,
    condition: None,
    // Declining the optional play alternative also remains legal when the cost route is payable.
    stages: &EffectStage::SelectionAlternative(SelectionAlternative {
        prompt: &MODE_PROMPT,
        processing: (
            &MODE_PLAY_XROS_HEART,
            ProcessingSelection::PlayUnderTamer {
                candidates: |ctx| {
                    xros_heart_under_tamer(ctx)
                        .into_iter()
                        .map(|(host, position, _)| (host, position))
                        .collect()
                },
            },
        ),
        payment: (
            &MODE_UNSUSPEND_ATTACK,
            SelectionPayment::unsuspend_together(
                CostClauseId::By(0),
                &[
                    CostPlacementHost::Field {
                        candidates: |ctx| {
                            ctx.all_digimons(
                                Filter::your_digimon().matches_name(&query::NAME_EXACT_1),
                            )
                        },
                        prompt: &EX6_PICK,
                        auto_single: false,
                    },
                    CostPlacementHost::Field {
                        candidates: |ctx| {
                            ctx.all_digimons(
                                Filter::your_digimon().matches_name(&query::NAME_EXACT_2),
                            )
                        },
                        prompt: &STAR_PICK,
                        auto_single: false,
                    },
                ],
                &EffectStage::Process(|ctx, _| attack_a_player(ctx)),
            ),
        ),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-090",
    name: "リュウセイロックダマシー",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::XROS_HEART],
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
                "[Main] Activate 1 of the effects below.・You may play 1 [Xros Heart] trait Digimon card with 4000 DP or less from under your Tamers without paying the cost. ・By unsuspending 1 of your [Shoutmon EX6] and 1 of your [ShootingStarmon], 1 of your Digimon may attack a player.",
                "【メイン】以下の効果から1つを発揮する。・自分のテイマーの下から、特徴に「クロスハート」を持つDP4000以下のデジモンカード1枚をコストを支払わずに登場できる。・自分の「シャウトモンEX6」と「シューティングスターモン」1体ずつをアクティブにすることで、自分のデジモン1体でプレイヤーにアタックできる。",
                "【主要】發揮以下其中1種効果。・從我方馴獸師下面，1張擁有「Xros Heart」特徵DP值4000以下的數碼寶貝卡不需耗費消耗值即可登場。・將我方「咆哮獸EX6」和「流星獸」各1隻置為活動狀態，並可以使用我方1隻數碼寶貝攻擊玩家。",
                "【主要】发动以下的1个效果。\n·可以从我方驯兽师的下方，不支付费用登场1张拥有“Xros Heart”特征且DP不高于4000的数码宝贝卡牌。\n·可将我方的1只“高吼兽EX6”和1只“流星兽”转换为活跃状态，并可以用我方的1只数码宝贝攻击玩家。",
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
                "[Security] You may play 1 [Xros Heart] trait Digimon card with 4000 DP or less from under your Tamers without paying the cost.",
                "【セキュリティ】自分のテイマーの下から、特徴に「クロスハート」を持つDP4000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方馴獸師下面，1張擁有「Xros Heart」特徵DP值4000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方驯兽师的下方，不支付费用登场1张拥有“Xros Heart”特征且DP不高于4000的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(MAIN),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_UNDER,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red Tamer (the red colour source + the under-Tamer host).
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "工藤タイキ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SHOUT: CardDef = CardDef {
        number: "T-SH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000), // ≤ 4000
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static EX6: CardDef = CardDef {
        number: "T-EX6",
        name: "シャウトモンEX6",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static STAR: CardDef = CardDef {
        number: "T-STAR",
        name: "シューティングスターモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL_OPT: CardDef = CardDef {
        number: "T-FOPT",
        name: "Filleropt",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main] mode 0: play a ≤4000 DP [Xros Heart] Digimon from under a Tamer for free.
    #[test]
    fn main_mode0_plays_xros_heart_from_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &SHOUT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-090".into()];
        g.players[0].battle.push(inst(1, &["T-SH", "T-TM"], false)); // Shoutmon stored under a red Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TM".to_string()],
            "Shoutmon left from under the Tamer"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-SH".to_string()]),
            "Shoutmon played to the field for free"
        );
    }

    // [Main] mode 1: unsuspend 1 [Shoutmon EX6] and 1 [ShootingStarmon], then 1 of your Digimon attacks
    // a player.
    #[test]
    fn main_mode1_unsuspends_both_and_attacks_player() {
        let reg = Registry::new(vec![&CARD, &EX6, &STAR, &ATTACKER, &FILL_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-090".into()];
        g.players[0].battle.push(inst(2, &["T-EX6"], true)); // suspended Shoutmon EX6 (red source)
        g.players[0].battle.push(inst(3, &["T-STAR"], true)); // suspended ShootingStarmon
        g.players[0].battle.push(inst(4, &["T-ATK"], false)); // the attacker
        g.players[1].security = vec!["T-FOPT".into()]; // 1 harmless security (clean player attack)
        g.players[1].battle.push(inst(10, &["T-ATK"], true));
        g.players[1].deck = vec!["T-FOPT".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut cd = 0;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    cd += 1;
                    if min == 0 {
                        assert_eq!(e.game().memory, -1);
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .filter(|i| [2, 3].contains(&i.iid))
                                .all(|i| !i.suspended)
                        );
                    }
                    assert_eq!(min, if cd == 3 { 0 } else { 1 });
                    assert!(
                        !options.contains(&10),
                        "no enemy target in a Player-only attack"
                    );
                    // 1st = EX6 pick, 2nd = ShootingStarmon pick, 3rd = attacker pick.
                    let pick = match cd {
                        1 => 2,
                        2 => 3,
                        _ => 4,
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. } => {
                    cd = 2;
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(cd, 3);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "Shoutmon EX6 unsuspended"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended,
            "ShootingStarmon unsuspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 4)
                .unwrap()
                .suspended,
            "the attacker attacked (and suspended on declaration)"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the player attack checked the 1 security"
        );
    }

    // Ruling 98 (BT2-028 / BT2-032): an already-active Digimon does not "become active", so with
    // the [ShootingStarmon] already unsuspended the two-part cost cannot be executed — no attack.
    #[test]
    fn main_mode1_cannot_pay_with_an_already_active_half() {
        let reg = Registry::new(vec![&CARD, &EX6, &STAR, &ATTACKER, &FILL_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-090".into()];
        g.players[0].battle.push(inst(2, &["T-EX6"], true)); // suspended
        g.players[0].battle.push(inst(3, &["T-STAR"], false)); // ALREADY active — cannot pay
        g.players[0].battle.push(inst(4, &["T-ATK"], false));
        g.players[1].security = vec!["T-FOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            assert_ne!(
                e.decision().expect("d").prompt.label.as_ref(),
                Some(ATTACK_PICK.text()),
                "short payment cannot offer its benefit"
            );
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].security.is_empty(),
            "no attack happened — the security is untouched: {:?}",
            c.players[1].security
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|inst| inst.iid == 2)
                .unwrap()
                .suspended,
            "a known unpayable cost must not execute its payable half"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "no payment was attempted"
        );
    }

    // Q3159: mode 1 with only a [Shoutmon EX6] (no [ShootingStarmon]) is unpayable → a no-op (EX6 stays
    // suspended, no attack).
    #[test]
    fn main_mode1_requires_both() {
        let reg = Registry::new(vec![&CARD, &EX6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-090".into()];
        g.players[0].battle.push(inst(2, &["T-EX6"], true)); // only EX6, suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "EX6 stays suspended (the cost couldn't be paid without a [ShootingStarmon])"
        );
    }

    // [Security]: the mode-0 body — play a ≤4000 DP [Xros Heart] Digimon from under a Tamer for free.
    #[test]
    fn security_plays_xros_heart_from_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &SHOUT, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"], false)); // p1 attacker
        g.players[0].battle.push(inst(2, &["T-SH", "T-TM"], false)); // Shoutmon under a red Tamer
        g.players[0].security = vec!["BT19-090".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-SH".to_string()]),
            "Shoutmon played from under the Tamer for free by the [Security] effect"
        );
    }
    #[test]
    fn declining_player_attack_keeps_both_unsuspend_costs_paid() {
        let reg = Registry::new(vec![&CARD, &EX6, &STAR, &FILL_OPT]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-090".into()];
        g.players[0].battle = vec![inst(2, &["T-EX6"], true), inst(3, &["T-STAR"], true)];
        g.players[1].security = vec!["T-FOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_attack_gate = false;
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            result = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon {
                    options, min: 1, ..
                } => e.answer_choice(Answer::Iids(options.into_iter().take(1).collect())),
                DecisionKind::ChooseDigimon { min: 0, .. }
                    if d.prompt.label.as_ref() == Some(ATTACK_PICK.text()) =>
                {
                    saw_attack_gate = true;
                    assert!(e.game().players[0].battle.iter().all(|i| !i.suspended));
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert!(saw_attack_gate);
        assert_eq!(e.committed().memory, 2);
        assert!(e.committed().players[0].battle.iter().all(|i| !i.suspended));
        assert_eq!(e.committed().players[1].security.len(), 1);
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
        );
    }
    #[test]
    fn main_alternatives_select_complete_subjects_and_allow_declining_play() {
        let reg = Registry::new(vec![&CARD, &TAMER, &SHOUT, &EX6, &STAR, &FILL_OPT]);
        for choice in [None, Some(vec![0]), Some(vec![1, 2])] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 50;
            g.players[0].hand = vec!["BT19-090".into()];
            g.players[0].battle = vec![
                inst(1, &["T-SH", "T-TM"], false),
                inst(2, &["T-EX6"], true),
                inst(3, &["T-STAR"], true),
            ];
            g.players[1].security = vec!["T-FOPT".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            let decision = e.decision().expect("combined decision").clone();
            assert!(matches!(decision.kind, DecisionKind::Optional { .. }));
            let DecisionKind::ChooseGrouped {
                combos, locations, ..
            } = decision.kind.selection_kind()
            else {
                panic!("one grouped selection");
            };
            assert_eq!(combos, &[vec![0], vec![1, 2]]);
            assert_eq!(
                locations
                    .iter()
                    .flatten()
                    .map(|location| location.iid)
                    .collect::<Vec<_>>(),
                vec![1, 2, 3]
            );
            for invalid in [vec![1], vec![0, 1], vec![0, 1, 2]] {
                e.resume(Answer::Optional(Some(Box::new(Answer::Indices(invalid)))));
                assert_eq!(
                    e.decision().expect("invalid selection stays pending").kind,
                    decision.kind
                );
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .filter(|inst| [2, 3].contains(&inst.iid))
                        .all(|inst| inst.suspended)
                );
            }
            e = Engine::restore(e.snapshot(), &reg);
            let is_payment = choice.as_ref().is_some_and(|indices| indices.len() == 2);
            let played = choice.as_ref().is_some_and(|indices| indices == &[0]);
            let result = e.resume(Answer::Optional(
                choice.map(|indices| Box::new(Answer::Indices(indices))),
            ));
            if is_payment {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(
                    e.decision()
                        .expect("attack after payment")
                        .prompt
                        .label
                        .as_ref(),
                    Some(ATTACK_PICK.text())
                );
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .filter(|inst| [2, 3].contains(&inst.iid))
                        .all(|inst| !inst.suspended)
                );
                assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
            } else {
                assert_eq!(result, StepResult::Idle);
            }
            let board = e.committed();
            assert_eq!(board.memory, 2);
            assert_eq!(
                board.players[0]
                    .battle
                    .iter()
                    .any(|inst| inst.stack_top().map(String::as_str) == Some("T-SH")),
                played
            );
            assert!(
                board.players[0]
                    .battle
                    .iter()
                    .filter(|inst| [2, 3].contains(&inst.iid))
                    .all(|inst| inst.suspended != is_payment)
            );
            assert_eq!(board.players[1].security.len(), 1);
        }
    }
    #[test]
    fn blocked_unsuspend_cost_does_not_hide_the_play_alternative() {
        static LOCKED_STAR: CardDef = CardDef {
            number: "T-LOCKED-STAR",
            name: "シューティングスターモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Restrict(Restriction::Unsuspend)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &SHOUT, &EX6, &LOCKED_STAR]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-090".into()];
        g.players[0].battle = vec![
            inst(1, &["T-SH", "T-TM"], false),
            inst(2, &["T-EX6"], true),
            inst(3, &["T-LOCKED-STAR"], true),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseGrouped {
            options, combos, ..
        } = e.decision().expect("play selection").kind.selection_kind()
        else {
            panic!("grouped selection");
        };
        assert_eq!(options, &["T-SH".to_string()]);
        assert_eq!(combos, &[vec![0]]);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .filter(|inst| [2, 3].contains(&inst.iid))
                .all(|inst| inst.suspended)
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|inst| inst.stack_top().map(String::as_str) == Some("T-SH"))
        );
    }
}
