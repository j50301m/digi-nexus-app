//! BT15-036 Wizardmon（ウィザーモン） — Digimon / Yellow·Purple / Lv.4 / DP 5000 / play 5 / Champion / Data
//! Traits: Wizard
//! Digivolve: Yellow/Purple Lv.3: Cost 3 (a two-colour OR — two single-colour lines).
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [On Deletion] By trashing the top or bottom card of your security stack, 1 of your
//!     opponent's Digimon gets -6000 DP until the end of their turn.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - ＜Blocker＞ via `Property::Blocker` (§16-5).
//! - `[On Play]/[On Deletion]` (same run, §15-7-2): the optional cost "trash the top OR bottom card
//!   of your security stack" → 1 opponent Digimon -6000 DP until the end of their turn. Labeled
//!   yes/no gate (offered whenever there is a security card to trash — §15-7-5: an opponent with no
//!   Digimon does not withhold it), a top-vs-bottom
//!   end pick (skipped when only 1 security card — both ends coincide), the cost trash, then the
//!   target pick. Top = `Op::TrashSecurityTop{n:1}` (`Vec` tail); bottom =
//!   `Op::TrashThisSecurityCardAt{index:0}`. Cost unpaid ⇒ no debuff.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_036::COST_GATE;
use crate::decision::prompt::catalog::bt15_036::END_PICK;
use crate::decision::prompt::catalog::bt15_036::MODE_BOTTOM;
use crate::decision::prompt::catalog::bt15_036::MODE_TOP;
use crate::decision::prompt::catalog::bt15_036::TARGET_PICK;

static ON_PLAY_OR_DELETION_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashOwnSecurityEnd {
        may_decline: false,
        prompt: &END_PICK,
        top_label: &MODE_TOP,
        bottom_label: &MODE_BOTTOM,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-7-2: the target is chosen only once the cost was actually paid.
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -6000,
            duration: common::until_their_turn_end(ctx),
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT15-036",
    name: "ウィザーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [On Deletion]",
            "【登場時】【消滅時】",
            "【登場時】【消滅時】",
            "【登场时】【消灭时】",
        )),
        text: PromptText::new(
            "[On Play] [On Deletion] By trashing the top or bottom card of your security stack, 1 of your opponent's Digimon gets -6000 DP until the end of their turn.",
            "【登場時】【消滅時】自分のセキュリティを上か下から1枚破棄することで、相手のターン終了まで、相手のデジモン1体をDP-6000。",
            "【登場時】【消滅時】從我方安全區上面或下面廢除1張卡片，並在對方回合結束前，對方1隻數碼寶貝的DP值-6000。",
            "【登场时】【消灭时】可丢弃我方安防区最上方或最下方的1张卡牌，直到对方的回合结束为止，对方1只数码宝贝的DP-6000。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DELETION_STAGES,
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DELETION_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT15-036"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [On Play]: trash the top security → an opponent Digimon -6000 DP.
    #[test]
    fn on_play_trashes_top_security_debuffs_6000() {
        let reg = Registry::new(vec![&CARD, &Y3, &OPP_D, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-036".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TOP".into()),
        ];
        g.players[1].battle.push(inst(9, &["T-OPPD"])); // 11000
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        // [On Play] fires on a hard play (NOT on digivolve, which fires [When Digivolving]).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // TOP
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "top of security trashed (cost)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TOP"),
            "the top went to trash"
        );
        assert_eq!(crate::effective_dp(c, &reg, 9), 5000, "11000 - 6000");
    }

    static KILLER: CardDef = CardDef {
        number: "T-KILL36",
        name: "Killmon36",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    // [On Deletion]: trash the top security → an opponent Digimon -6000 DP.
    #[test]
    fn on_deletion_trashes_top_security_debuffs_6000() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &FILLER, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — they attack and delete Wizardmon
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-036"]));
        g.players[0].battle[0].suspended = true;
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TOP".into()),
        ];
        g.players[1].battle.push(inst(20, &["T-KILL36"]));
        g.players[1].battle.push(inst(9, &["T-OPPD"])); // 11000
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // TOP
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "top of security trashed (cost)"
        );
        assert_eq!(crate::effective_dp(c, &reg, 9), 5000, "11000 - 6000");
    }

    // §15-7-5: the security-trash cost is payable, so the gate is offered with no opponent Digimon
    // to debuff — the security card is really trashed and the debuff half finds nothing.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &Y3, &OPP_D, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-036".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TOP".into()),
        ];
        // the opponent controls no Digimon
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "a security card exists, so the cost is payable and the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        ));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // TOP
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "the security card really was trashed"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // No security → cost unpayable: no debuff.
    #[test]
    fn no_security_no_debuff() {
        let reg = Registry::new(vec![&CARD, &Y3, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y3"]));
        g.players[0].hand = vec!["BT15-036".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            11000,
            "no debuff (cost unpayable)"
        );
    }
}
