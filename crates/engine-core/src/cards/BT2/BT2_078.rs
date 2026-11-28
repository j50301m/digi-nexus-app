//! BT2-078 WereGarurumon（ワーガルルモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Perfect, [Beastkin], Beastkin.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: [When Attacking] [Once Per Turn] You may delete 1 of your other Digimon to unsuspend
//!            this Digimon.
//! Security: (none)
//!
//! References: §15-7-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_078::SACRIFICE_PICK;
use crate::decision::prompt::catalog::bt2_078::UNSUSPEND_GATE;

const INHERITED_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&UNSUSPEND_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(host) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // §15-7-3: the cost (delete 1 of your OTHER Digimon) must be payable — no other own Digimon
            // ⇒ no gate, the whole clause is skipped.
            if ctx
                .all_digimons(Filter::your_digimon().exclude(Some(host.clone())))
                .is_empty()
            {
                return Vec::new();
            }
            ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
        },
        prompt: &SACRIFICE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(host) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: host }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT2-078",
    name: "ワーガルルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】［每回合1次］",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] You may delete 1 of your other Digimon to unsuspend this Digimon.",
            "【アタック時】［ターンに1回］他の自分のデジモン1体を消滅させることで、このデジモンをアクティブにする。",
            "【攻擊時】［每回合1次］消滅1隻我方其他的數碼寶貝，並將此數碼寶貝置為活動狀態。",
            "【攻击时】［每回合1次］可消灭我方的另1只数码宝贝，并将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &INHERITED_UNSUSPEND_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The Lv.6 top that carries WereGarurumon as an inherited card and attacks.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn inherited_attack_deletes_other_to_unsuspend_self() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // Attacker = Top over WereGarurumon (inherited). A second own Digimon = the sacrifice.
        g.players[0]
            .battle
            .push(inst(1, &["BT2-078", "T-TOP"], false));
        g.players[0].battle.push(inst(2, &["T-OTH"], false));
        g.players[1].security = vec!["T-OTH".into()]; // attack on the player resolves cleanly
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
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
            Some(UNSUSPEND_GATE.text().clone())
        );
        // Sacrifice pick (sole OTHER own Digimon forced; the attacker itself excluded).
        match e.decision().map(|d| d.kind.selection_kind().clone()) {
            Some(DecisionKind::ChooseDigimon { options, .. }) => assert_eq!(options, vec![2]),
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other Digimon was deleted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("atk")
                .suspended,
            "the attacker was unsuspended by the effect"
        );
    }

    #[test]
    fn no_other_digimon_skips_the_clause() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // Only the attacker — no OTHER own Digimon to pay the cost.
        g.players[0]
            .battle
            .push(inst(1, &["BT2-078", "T-TOP"], false));
        g.players[1].security = vec!["T-OTH".into()];
        let mut e = Engine::new(g, &reg);
        // The inherited clause is skipped (unpayable cost) → the attack resolves with no decision.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("atk")
                .suspended,
            "the attacker stayed suspended (no unsuspend)"
        );
    }
}
