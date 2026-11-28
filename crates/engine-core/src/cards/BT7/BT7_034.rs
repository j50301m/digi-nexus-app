//! BT7-034 Filmon（フィルモン） — Yellow Digimon, Lv.4, DP 4000, play cost 5, Champion, [Beastkin], Data.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the
//!         effect below.)
//!         ・1 of your opponent's Digimon gains ＜Security Attack -2＞ until the end of your
//!           opponent's next turn. (This Digimon checks 2 fewer security cards)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_034::MAIN_GATE;

use crate::decision::prompt::catalog::bt7_034::TARGET_PICK;

const MAIN_DIGI_BURST: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 2,
        may_decline: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::SecurityAttack(-2),
            duration: Duration::UntilEndOfOpponentsNextTurn,
        }]))
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT7-034",
    name: "フィルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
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
    properties: &[Property::DigiBurst(2)],
    effect_texts: &[EffectText {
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
            "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.) ・1 of your opponent's Digimon gains ＜Security Attack -2＞ until the end of your opponent's next turn. (This Digimon checks 2 fewer security cards)",
            "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・次の相手のターン終了時まで、相手のデジモン1体に≪セキュリティアタック-2≫（このデジモンがチェックするセキュリティの枚数-2）を与える。",
            "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-2》（此數碼寶貝進行確認安全區的張數-2）。",
            "【主要】《数码爆裂2》（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・直到下个对方的回合结束时为止，给与对方的1只数码宝贝《安防攻击-2》（此数码宝贝判定安防卡牌的张数-2）效果。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid
                    .clone()
                    .clone()
                    .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 2)
            })),
            stages: &EffectStage::By(MAIN_DIGI_BURST),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Security Digimon battler that holds ＜Security Attack +2＞ printed (so we can prove
    // the -2 lands by reducing the §13 security checks to the base value). Simpler: just assert the
    // granted keyword via `has_keyword`.
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Digi-Burst 2＞: trash 2 of Filmon's digivolution cards, then an opponent Digimon gains
    // ＜Security Attack -2＞.
    #[test]
    fn digi_burst_grants_security_attack_minus_two() {
        let reg = Registry::new(vec![&CARD, &FILL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        // Filmon over two digivolution cards (the burst cost).
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "BT7-034"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let filmon = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            filmon.stack().len(),
            1,
            "both digivolution cards trashed (top only left)"
        );
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-2)),
            "the foe holds ＜Security Attack -2＞"
        );
    }

    // With fewer than 2 digivolution cards the ＜Digi-Burst 2＞ activation isn't legal/runs to nothing.
    #[test]
    fn no_activation_below_two_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &FILL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-FILL", "BT7-034"])); // only 1 digivolution card
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let acts = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !acts
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "＜Digi-Burst 2＞ not offered with only 1 digivolution card"
        );
    }

    // §15-7-5: the cost is payable, so the activation stands even with nothing to target.
    #[test]
    fn the_burst_is_paid_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FILL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "BT7-034"]));
        let acts = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            acts.iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "the activation is declarable: {acts:?}"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                _ => e.answer_choice(Answer::Indices(vec![0, 1])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let filmon = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("フィルモン");
        assert_eq!(filmon.stack().len(), 1, "both digivolution cards trashed");
    }

    // §15-7-4: declining the gate trashes nothing and grants nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &FILL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "BT7-034"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(3),
            "no digivolution cards were trashed"
        );
        assert!(
            !crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-2)),
            "nothing was granted"
        );
    }
}
