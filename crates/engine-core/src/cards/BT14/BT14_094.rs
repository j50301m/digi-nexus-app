//! BT14-094 Heaven's Knuckle（ヘブンズナックル） — Option / Yellow / play 4
//! [Effect]
//!   [Main] Activate 1 of the effects below:
//!     ・1 of your opponent's Digimon gets -6000 DP for the turn.
//!     ・By deleting 1 of your [Angemon], place 1 of your opponent's Digimon at the bottom of their
//!       security stack.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect.
//! Q&A: Q2471 the second mode's "by deleting 1 of your [Angemon]" cost can be paid even if your
//!   opponent has no Digimon. Choosing the mode does not pay or force its optional By cost;
//!   after payment, an empty opposing field simply leaves no placement target. The mode picker only offers the [Angemon] mode when an [Angemon] exists to pay.

use crate::card_query::catalog::bt14_094 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_094::ANGEMON_DELETE_PICK;
use crate::decision::prompt::catalog::bt14_094::MINUS_PICK;
use crate::decision::prompt::catalog::bt14_094::MODE_ANGEMON;
use crate::decision::prompt::catalog::bt14_094::MODE_DP_MINUS;
use crate::decision::prompt::catalog::bt14_094::MODE_PROMPT;
use crate::decision::prompt::catalog::bt14_094::PLACE_PICK;

/// An [Angemon]-named Digimon the controller has in play (the delete-cost candidate, exact name).
fn own_angemon(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_ANGEMON))
        .collect()
}

static MAIN_MODES_STAGES: EffectStage = EffectStage::Choose {
    choose: |ctx, _| {
        // Mode 1 ("by deleting 1 of your [Angemon]") is offered only when an [Angemon] exists to pay.
        let angemons = own_angemon(ctx);
        let mut mode_pts: Vec<&PromptRef> = vec![&MODE_DP_MINUS];
        if !angemons.is_empty() {
            mode_pts.push(&MODE_ANGEMON);
        }
        ctx.pick_mode_prompt(&mode_pts, &MODE_PROMPT)
    },
    branches: &[
        &EffectStage::Process(|ctx, _| {
            // "1 of your opponent's Digimon gets -6000 DP for the turn."
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: target,
                delta: -6000,
                duration: Duration::ThisTurn,
            }]))
        }),
        &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Required,
            payment: CostPlan::One(CostPart::DeleteField {
                may_decline: true,
                candidates: own_angemon,
                prompt: &ANGEMON_DELETE_PICK,
                read: None,
            }),
            benefit: &EffectStage::Process(|ctx, _input| {
                {
                    Ok(
                        match ctx.pick_digimon_prompt(
                            Filter::opponent_digimon(),
                            false,
                            &PLACE_PICK,
                        )? {
                            // bottom = §13-check side last
                            Some(target) => Outcome::Sequence(vec![Op::FieldToSecurity {
                                iid: target,
                                top: false,
                                face_up: false,
                            }]),
                            None => Outcome::Nothing,
                        },
                    )
                }
            }),
        }),
    ],
};

pub static CARD: CardDef = CardDef {
    number: "BT14-094",
    name: "ヘブンズナックル",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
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
                "[Main] Activate 1 of the effects below: ・1 of your opponent's Digimon gets -6000 DP for the turn. ・By deleting 1 of your [Angemon], place 1 of your opponent's Digimon at the bottom of their security stack.",
                "【メイン】次の効果から1つを発揮する。・ターン終了まで、相手のデジモン1体をDP-6000。・自分の「エンジェモン」1体を消滅させることで、相手のデジモン1体を相手のセキュリティの下に置く。",
                "【主要】發揮以下其中1種効果。・在回合結束前，對方1隻數碼寶貝的DP值-6000。・消滅我方1隻「天使獸」，將對方1隻數碼寶貝放置在對方安全區下面。",
                "【主要】选择以下的1个效果发动。\n・直到回合结束为止，对方1只数码宝贝的DP-6000。\n・可消灭我方的1只“天使兽”，并将对方1只数码宝贝置于对方的安防区最下方。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_MODES_STAGES,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN_MODES_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEMON: CardDef = CardDef {
        number: "T-ANGE",
        name: "エンジェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] mode 0: -6000 DP. (no [Angemon] → only mode 0 is offered, auto-resolves)
    #[test]
    fn main_mode0_minus6000() {
        let reg = Registry::new(vec![&CARD, &YEL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-YEL")); // yellow §4-22 colour, NOT an [Angemon]
        g.players[0].hand = vec!["BT14-094".into()];
        g.players[1].battle.push(inst(10, "T-FOE")); // 7000 DP → -6000 = 1000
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
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000, "7000 − 6000 = 1000");
    }

    // [Main] mode 1: delete own [Angemon], place opp Digimon at bottom security.
    #[test]
    fn main_mode1_delete_angemon_place_opp_to_security() {
        let reg = Registry::new(vec![&CARD, &ANGEMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-ANGE")); // own [Angemon] (delete cost) + yellow colour
        g.players[0].hand = vec!["BT14-094".into()];
        g.players[1].battle.push(inst(10, "T-FOE"));
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // delete the [Angemon] (cost)
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // place opp
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the [Angemon] was deleted (cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon left the field"
        );
        assert_eq!(
            c.players[1].security.len(),
            sec_before + 1,
            "placed at the bottom of opp security"
        );
    }

    // An ＜Evade＞ [Angemon]: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADE_ANGEMON: CardDef = CardDef {
        number: "T-EANG",
        name: "エンジェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the [Angemon] evades ⇒ the "by deleting 1 of your [Angemon]" cost was not
    // executed ⇒ NO opponent Digimon is placed at the bottom of their security.
    #[test]
    fn evaded_angemon_withholds_the_security_placement() {
        let reg = Registry::new(vec![&CARD, &EVADE_ANGEMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-EANG"));
        g.players[0].hand = vec!["BT14-094".into()];
        g.players[1].battle.push(inst(10, "T-FOE"));
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    panic!("no placement target may be asked when the cost went unpaid")
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the ＜Evade＞ offer
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "the [Angemon] evaded (suspended, still on the field)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: the cost was not executed ⇒ the opponent Digimon stays on the field"
        );
        assert_eq!(
            c.players[1].security.len(),
            sec_before,
            "nothing was placed into security"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK94",
        name: "Attackmon94",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [Security]: activate the [Main] effect — mode 0 (no own [Angemon]) gives -6000 DP for the turn.
    #[test]
    fn security_activates_main_mode0() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-ATK94"));
        g.players[1].battle.push(inst(2, "T-FOE")); // 7000 DP → -6000 = 1000
        g.players[0].security = vec!["BT14-094".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            1000,
            "the [Security] activation gave -6000 DP"
        );
    }

    #[test]
    fn choosing_the_angemon_mode_still_allows_declining_its_cost() {
        let reg = Registry::new(vec![&CARD, &ANGEMON, &FOE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.players[0].battle.push(inst(1, ANGEMON.number));
        g.players[1].battle.push(inst(10, FOE.number));
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Number(1)),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseDigimon { min: 0, max: 1, .. }
        ));
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        assert!(e.game().players[0].battle.iter().any(|i| i.iid == 1));
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(e.game().players[1].security.is_empty());
        assert_eq!(e.game().memory, 6);
    }
}
