//! BT21-014 BurningGreymon（ヴリトラモン） — Digimon / Red / Lv.4 / DP 6000 / play 6 / Hybrid / Variable / [Dark Dragon].
//! Digivolve: Red Lv.3: Cost 3. / from a red Tamer: Cost 3 (the spirit line).
//! Effect: [Special Digivolution Condition] [Digivolve] [Agunimon]: Cost 1
//!         [On Play] [When Digivolving] This Digimon gains ＜Piercing＞ and +3000 DP for the turn.
//!         [Your Turn] When your opponent's security stack is removed from, this Digimon may digivolve
//!           into a level 5 Digimon card with the [Hybrid] trait in the hand with the digivolution cost
//!           reduced by 1.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! Q&A: Q4523 — on a security check a [Security] effect resolves before a "removed from security"
//!      trigger. Q4524 — digivolving into BT21-020 Aldamon via this box stacks BOTH the −1 here and
//!      Aldamon's own digisorption (the normal-cost path applies §15-8-5 reductions, so they sum).
//!      Q4525 — using this box mid-attack to digivolve into a ＜Security A.+1＞ card performs another
//!      security check. Q6677-Q6682 — spirit-from-Tamer semantics (as BT21-013).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_014::DV_GATE;
use crate::decision::prompt::catalog::bt21_014::DV_PICK;

fn lv5_hybrid(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(5)
        && crate::card_query::catalog::bt21_014::TRAIT_EXACT_1.matches(&d)
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        },
        Op::ModifyDp {
            iid: me,
            delta: 3000,
            duration: Duration::ThisTurn,
        },
    ]))
}

fn on_opp_security_removed_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let hand_cands: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 1 },
        lv5_hybrid,
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &DV_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt21_014::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-014",
    name: "ヴリトラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Agunimon]: Cost 1 (exact name).
        DigivolveReq {
            cost: 1,
            name_exact: Some("アグニモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Red),

        cost: SpiritCost::PrintedLine,
        names: &[],
        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] This Digimon gains ＜Piercing＞ and +3000 DP for the turn.",
                "【登場時】【進化時】ターン終了まで、このデジモンは≪貫通≫を得て、DP+3000。",
                "【登場時】【進化時】在回合結束前，此數碼寶貝獲得《貫通》，DP值+3000。",
                "【登场时】【进化时】直到回合结束为止，此数码宝贝获得《贯通》效果，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your opponent's security stack is removed from, this Digimon may digivolve into a level 5 Digimon card with the [Hybrid] trait in the hand with the digivolution cost reduced by 1.",
                "【自分のターン】相手のセキュリティが減ったとき、このデジモンを手札の特徴に「ハイブリッド体」を持つLv.5のデジモンカードに支払う進化コスト-1で進化できる。",
                "【我方回合】對方安全區卡片減少時，此數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「混合體」特徵Lv.5的數碼寶貝卡。",
                "【我方的回合】当对方的安防卡牌减少时，可以将此数码宝贝以需支付的进化费用-1进化成手牌中拥有“混合体”特征的Lv.5数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_opp_security_removed_digivolve(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // a Lv.5 [Hybrid] hand card whose printed line accepts a Lv.4 red source for cost 4.
    static HYBRID5: CardDef = CardDef {
        number: "T-HY5",
        name: "Hybrid5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: 1 - c.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]/[When Digivolving]: self gains ＜Piercing＞ + +3000 DP for the turn.
    #[test]
    fn on_play_grants_piercing_and_3000() {
        let reg = Registry::new(vec![&CARD, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-014".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT21-014"))
            .expect("on field");
        assert!(
            crate::has_keyword(c, &reg, me.iid, Property::Piercing),
            "gained ＜Piercing＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, me.iid),
            6000 + 3000,
            "+3000 DP for the turn"
        );
    }

    // [Your Turn] on opponent security removed: self-digivolve into a Lv.5 [Hybrid] for cost 4 − 1 = 3.
    #[test]
    fn opp_security_removed_digivolves_minus_1() {
        let reg = Registry::new(vec![&CARD, &RED3, &HYBRID5, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 8;
        g.next_iid = 30;
        // BurningGreymon (Lv.4) on top of a Lv.3.
        g.players[0].battle.push(inst(1, &["T-R3", "BT21-014"]));
        g.players[0].battle.push(inst(2, &["T-TRSH"]));
        g.players[0].hand = vec!["T-HY5".into()];
        g.players[0].deck = vec!["T-R3".into(); 3];
        g.players[1].security = vec!["T-R3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().unwrap().prompt.processing_label.as_ref().or(e
                .decision()
                .unwrap()
                .prompt
                .label
                .as_ref()),
            Some(DV_GATE.text())
        );
        assert_eq!(e.decision().unwrap().prompt.unavailable_bool_answer, None);
        let mut declined = Engine::restore(e.snapshot(), &reg);
        assert_eq!(
            declined.answer_choice(Answer::Bool(false)),
            StepResult::Idle
        );
        assert!(declined.committed().players[1].security.is_empty());
        assert_eq!(declined.committed().players[0].hand, [HYBRID5.number]);
        assert_eq!(
            declined.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some(CARD.number)
        );
        assert_eq!(declined.committed().memory, 8);
        assert_eq!(declined.committed().next_digivolve_discount, 0);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.next_digivolve_discount, 0);
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            inst.stack_top().map(String::as_str),
            Some("T-HY5"),
            "digivolved into the Lv.5 [Hybrid]"
        );
        assert_eq!(c.memory, 5, "cost 4 − 1 = 3 paid (8 → 5)");
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT21-014".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 3, "the spirit line cost 3");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT21-014"),
            "the Hybrid stacked onto the Tamer"
        );
    }
}
