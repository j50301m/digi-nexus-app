//! BT2-109 Heat Viper（ヒート・バイパー） — Purple Option, play cost 5.
//! Effect: [Main] You may delete 1 of your Digimon to delete up to 2 of your opponent's level 4
//!         or lower Digimon.
//! Inherited: (none)
//! Security: [Security] Add this card to your hand.
//!
//! [Main] (§15-7 "by …" cost): a single optional clause → labeled yes/no gate FIRST; on yes the
//! cost is the MANDATORY delete of 1 of YOUR Digimon, then the "up to 2" opponent Lv≤4 delete is a
//! MASS pick (label only, 0..=2). The gate is offered only when the cost is payable (you have a
//! Digimon) — paying it with no opponent target is allowed (§15-7-2, the player's choice).
//! [Security]: `Op::ReturnThisSecurityCard` (BT1-093 idiom).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_109::COST_GATE;
use crate::decision::prompt::catalog::bt2_109::DELETE_OPP_PICK;
use crate::decision::prompt::catalog::bt2_109::SACRIFICE_PICK;

const MAIN_SACRIFICE_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            // §15-7: the cost (delete 1 of YOUR Digimon) must be payable for the "may" to be offered.
            // Pre-check payability via a snapshot — no own Digimon ⇒ the whole clause is skipped.
            if ctx.all_digimons(Filter::your_digimon()).is_empty() {
                return Vec::new();
            }
            // Gate FIRST (the single optional "you may"), then the mandatory cost pick (replay-ordered:
            // each pick_* raises NeedDecision only when reached, so the yes/no pauses before the pick).
            ctx.all_digimons(Filter::your_digimon())
        },
        prompt: &SACRIFICE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // "up to 2 of your opponent's level 4 or lower Digimon" — a mass pick, no gate.
        let cands = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(ops_or_nothing(
            Simultaneous::Delete {
                targets: ctx.pick_from_iids_prompt(cands, 0, 2, &DELETE_OPP_PICK)?,
            }
            .into_ops(),
        ))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT2-109",
    name: "ヒート・バイパー",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(5),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to your hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] You may delete 1 of your Digimon to delete up to 2 of your opponent's level 4 or lower Digimon.",
                "【メイン】自分のデジモン1体を消滅させることで、Lv.4以下の相手のデジモン2体までを消滅させる。",
                "【主要】消滅我方1隻數碼寶貝，並消滅對方至多2隻Lv.4以下的數碼寶貝。",
                "【主要】可消灭我方的1只数码宝贝，并消灭对方最多2只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_SACRIFICE_DELETE_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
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
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_sacrifices_one_to_delete_two_lv4_or_lower() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT2-109".into()];
        g.players[0].battle.push(inst(1, "T-MINE")); // the sacrifice
        g.players[1].battle.push(inst(10, "T-OPP4")); // Lv.4 — deletable
        g.players[1].battle.push(inst(11, "T-OPP4")); // Lv.4 — deletable
        g.players[1].battle.push(inst(12, "T-OPP5")); // Lv.5 — NOT a candidate
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Gate first.
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                .cloned()),
            Some(COST_GATE.text().clone())
        );
        // Sacrifice pick (sole own Digimon forced).
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        // Mass delete pick — candidates are only the two Lv.4 (not the Lv.5).
        match e.decision().map(|d| d.kind.selection_kind().clone()) {
            Some(DecisionKind::ChooseDigimon { options, .. }) => {
                assert_eq!(options, vec![10, 11])
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "own sacrifice deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.4 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "Lv.5 survives"
        );
    }

    #[test]
    fn declining_the_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT2-109".into()];
        g.players[0].battle.push(inst(1, "T-MINE"));
        g.players[1].battle.push(inst(10, "T-OPP4"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "own Digimon untouched"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent untouched"
        );
    }

    // A purple Tamer — satisfies the §4-22 purple use requirement WITHOUT being a Digimon, so
    // the "no own Digimon" path can still legally use the option.
    static PTAMER: CardDef = CardDef {
        number: "T-PTAM",
        name: "Purpletamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    #[test]
    fn no_own_digimon_skips_the_clause() {
        let reg = Registry::new(vec![&CARD, &OPP4, &PTAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT2-109".into()];
        g.players[0].battle.push(inst(1, "T-PTAM")); // §4-22 purple source, NOT a Digimon
        g.players[1].battle.push(inst(10, "T-OPP4"));
        let mut e = Engine::new(g, &reg);
        // No own Digimon ⇒ the cost is unpayable ⇒ no gate, the Option just resolves.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "opponent untouched"
        );
    }

    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, "T-ATK")); // p0 attacker
        g.players[1].security = vec!["BT2-109".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1].hand.iter().any(|x| x == "BT2-109"),
            "added to hand"
        );
        assert!(c.players[1].security.is_empty());
    }
}
