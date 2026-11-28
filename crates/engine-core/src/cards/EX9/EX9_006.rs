//! EX9-006 Pagumon（パグモン） — Purple Digi-Egg, In-Training, Lesser/DM/Ver.5.
//! Effect: (none printed)
//! Inherited: [When Attacking] [Once Per Turn] By trashing this Digimon's bottom face-down
//!            digivolution card, this Digimon may digivolve into a [Ver.5] trait Digimon card in the
//!            trash with the digivolution cost reduced by 1.
//! Security: (none)
//!
//! References: Q4748, §15-7-2, §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_006::GATE;
use crate::decision::prompt::catalog::ex9_006::PICK;

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::TrashBottomFacedown {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(host) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        then_digivolve_into_ver5(ctx, host)
    }),
});

/// Step 2: digivolve `host` into a [Ver.5]-trait Digimon card in the trash at cost −1, over the
/// trash as it stands after the cost.
fn then_digivolve_into_ver5(ctx: &Ctx, host: Iid) -> RunResult {
    if crate::find_field_instance(ctx.game, &host).is_none() {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &host,
        CardZone::Trash,
        &crate::effect_evolution::catalog::ex9_006::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| crate::card_query::catalog::ex9_006::TRAIT_EXACT_1.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // the cost stands, the digivolve whiffs (§1-3-2)
    }
    let opts: Vec<CardId> = cands
        .iter()
        .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
        .collect();
    let Some(&trash_index) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &PICK)?
        .first()
        .and_then(|&pick| cands.get(pick))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
        controller: ctx.controller,
        target: host,
        trash_index,
        payment: Payment::PrintedCost { discount: 1 },
        requirements: crate::effect_evolution::catalog::ex9_006::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-006",
    name: "パグモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_5,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] By trashing this Digimon's bottom face-down digivolution card, this Digimon may digivolve into a [Ver.5] trait Digimon card in the trash with the digivolution cost reduced by 1.",
            "【アタック時】[ターンに1回]このデジモンの裏向きの進化元を下から1枚破棄することで、このデジモンをトラッシュの特徴に「Ver.5」を持つデジモンカードに支払う進化コスト-1で進化できる。",
            "【攻擊時】［每回合1次］從下面廢除此數碼寶貝背面朝上的進化元卡1張，此數碼寶貝可以耗費進化消耗值-1進化成廢卡區中擁有「Ver.5」特徵的數碼寶貝卡。",
            "【攻击时】[每回合1次]可丢弃此数码宝贝最下方的1张正面朝下的进化源，并可以将此数码宝贝以需支付的进化费用-1进化成废弃区中拥有“Ver.5”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static VER5_TARGET: CardDef = CardDef {
        number: "T-VER5",
        name: "Ver5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DM, crate::TypeTrait::VER_5],
        ..CardDef::EMPTY
    };

    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle,
    // so the attacker's survival is not accidental.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], facedown: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_facedown_digivolution(facedown.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 60;
        g
    }

    // Inherited [When Attacking]: trash the host's bottom face-down digivolution card as the cost,
    // then digivolve the host into a [Ver.5] card ALREADY in the trash, at cost −1.
    #[test]
    fn trash_facedown_then_digivolve_from_trash() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER5_TARGET, &SEC_TAMER]);
        let mut g = base_game();
        // Pagumon buried under a purple Lv.3 host, with one face-down digivolution card to pay with.
        g.players[0]
            .battle
            .push(inst(1, &["EX9-006", "T-HOST"], &["T-HOST"]));
        g.players[0].trash = vec!["T-VER5".into()];
        let mut foe = inst(20, &["T-HOST"], &[]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-VER5"),
            "digivolved into the [Ver.5] card out of the trash"
        );
        assert!(
            me.facedown_digivolution().is_empty(),
            "the bottom face-down card paid the cost"
        );
        assert_eq!(c.memory, 8 - 1, "printed cost 2 reduced by 1");
    }

    // §15-7-2: the digivolution follows only a cost that went through. The two-step outcome the
    // box returns withholds step 2 when the trash op reports `Failed` — a BT10-084 redirect that
    // took the card onto its own stack, or a pile emptied before the op ran — and issues the
    // digivolve when it reports `Took`.
    #[test]
    fn no_digivolution_when_the_cost_did_not_go_through() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER5_TARGET, &SEC_TAMER]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["EX9-006", "T-HOST"], &["T-HOST"]));
        g.players[0].trash = vec!["T-VER5".into()];
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0]),
        ];
        // The answer cursor advances as the run consumes the gate and the pick, so each run of
        // the box gets a fresh context.
        let ctx = || {
            Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("EX9-006".into()),
                0,
                crate::LiveEvent::Attacking {
                    iid: 1,
                    target: crate::AttackTargetData::Player,

                    facts: None,
                },
                When::WhenAttacking,
                None,
                None,
                None,
                &answers,
                0,
            )
        };
        let unpaid = (ctx()).test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost: ops, .. }) =
            CARD.effects[0].test_run(&unpaid).expect("no pause")
        else {
            panic!("expected the paid cost-then-digivolve shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::TrashBottomFacedownDigivolution { iid: 1 }]
        ));
        // A blocked trash reports `Failed`; the engine ends a `Paid` effect before its
        // continuation — no digivolution (§15-7-2).
        assert!(
            !crate::Applied::test_from_reports(vec![crate::OpReportData::Failed]).cost_paid(),
            "an unpaid cost yields no digivolution (§15-7-2)"
        );
        let paid = (ctx()).test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { then, .. }) =
            CARD.effects[0].test_run(&paid).expect("no pause")
        else {
            panic!("expected the paid cost-then-digivolve shape");
        };
        assert!(
            matches!(
                then(&paid, &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])).expect("no pause"),
                crate::OutcomeData::Sequence(ops) if matches!(
                    ops.as_slice(),
                    [crate::OpData::EffectDigivolveFromTrash {
                        target: 1,
                        payment: Payment::PrintedCost { discount: 1 },
                        ..
                    }]
                )
            ),
            "a paid cost issues the discounted digivolution"
        );
    }

    // No face-down digivolution card → the §15-7-2 cost can't be paid, so nothing is even asked.
    #[test]
    fn no_facedown_no_effect() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER5_TARGET, &SEC_TAMER]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["EX9-006", "T-HOST"], &[]));
        g.players[0].trash = vec!["T-VER5".into()];
        // Attack the player: a 3000-vs-3000 Digimon battle would delete the host too, hiding
        // whether the digivolution happened.
        g.players[1].security = vec!["T-STM".into(), "T-STM".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-HOST"),
            "no digivolution without the cost"
        );
        assert_eq!(c.memory, 8);
    }

    #[test]
    fn declining_the_fresh_trash_target_keeps_the_paid_cost() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER5_TARGET, &SEC_TAMER]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["EX9-006", "T-HOST"], &["T-HOST"]));
        g.players[0].trash = vec!["T-VER5".into()];
        g.players[1].security = vec!["T-STM".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true), Answer::Indices(vec![])],
        );
        let me = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(me.facedown_digivolution().is_empty());
        assert_eq!(me.stack_top().map(String::as_str), Some("T-HOST"));
    }
}
