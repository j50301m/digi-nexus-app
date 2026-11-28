//! BT19-064 Justimon: Blitz Arm ACE（ジャスティモン：ブリッツアームACE） — Digimon / Black / Lv.6 / DP 11000 / play 6 / Mega / Vaccine /
//!   [Cyborg].
//! Digivolve: Black Lv.5: Cost 3. PLUS [Special Digivolution Condition] [Digivolve]
//!   [Justimon: Accel Arm]/[Justimon: Critical Arm]: Cost 1.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the
//!     cost.)
//!   [On Play] [When Digivolving] Until the end of your opponent's turn, this Digimon gains ＜Blocker＞
//!     and isn't affected by their Digimon's effects.
//!   [When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 Option card in the battle area,
//!     this Digimon unsuspends.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!   than those, lose 4 memory.)
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3126 — the trashed Option is one placed by a "place this card in the battle area" effect.
//!   Q3127 — the [When Digivolving]/[When Attacking] effect can trash EITHER player's battle-area Option.
//!
//! - properties: ＜Blast Digivolve＞ icon + ＜Overflow (-4)＞ (§4-19 ACE).
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (ST20-11 / BT18-083 template): blast-digivolve a
//!   legal source into THIS card for cost 0.
//!
//! References: §15-7, §15-7-5, §2-3-1-2, §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_064::TRASH_GATE;
use crate::decision::prompt::catalog::bt19_064::TRASH_PICK;

// {Hand}[Counter] ＜Blast Digivolve＞: digivolve a legal source into this card for cost 0.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT19-064");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

// [On Play] / [When Digivolving]: this Digimon gains ＜Blocker＞ and is unaffected by opponent's
// Digimon's effects, both until the end of the opponent's turn.
fn grant_blocker_and_immunity(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Blocker,
            duration: dur.clone(),
        },
        Op::GrantImmunity {
            targets: vec![me],
            immunity: Immunity::OpponentDigimonEffects,
            duration: dur,
        },
    ]))
}

// [When Digivolving][When Attacking][OPT] (N3): by trashing 1 Option in the battle area (either player's,
// Q3127), this Digimon unsuspends.
fn battle_options(ctx: &Ctx) -> Vec<Iid> {
    (0..2)
        .flat_map(|p| ctx.game.battle(p))
        .filter_map(|inst| {
            ctx.game
                .is_battle_option(ctx.registry, &inst.iid())
                .then_some(inst.iid())
        })
        .collect()
}

static UNSUSPEND: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    stages: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashBattleOptions {
            count: 1,
            candidates: battle_options,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(
                ctx.self_iid
                    .clone()
                    .clone()
                    .map(|iid| Op::Unsuspend { iid })
                    .into_iter()
                    .collect(),
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-064",
    name: "ジャスティモン：ブリッツアームACE",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    also_named: &["ジャスティモン：ブリッツアーム"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Justimon: Accel Arm]/[Justimon: Critical Arm]: Cost 1.
        DigivolveReq {
            cost: 1,
            name_exact: Some("ジャスティモン：アクセルアーム"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 1,
            name_exact: Some("ジャスティモン：クリティカルアーム"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until the end of your opponent's turn, this Digimon gains ＜Blocker＞ and isn't affected by their Digimon's effects.",
                "【登場時】【進化時】相手のターン終了まで、このデジモンは≪ブロッカー≫を得て、相手のデジモンの効果を受けない。",
                "【登場時】【進化時】在對方回合結束前，此數碼寶貝獲得《格擋》、不受對方數碼寶貝的效果影響。",
                "【登场时】【进化时】直到对方的回合结束为止，此数码宝贝获得《阻挡者》效果，且不受到对方数码宝贝的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 Option card in the battle area, this Digimon unsuspends.",
                "【進化時】【アタック時】[ターンに1回]バトルエリアのオプションカード1枚を破棄することで、このデジモンをアクティブにする。",
                "【進化時】【攻擊時】［每回合1次］廢除1張戰鬥區的行動卡，並將此數碼寶貝置為活動狀態。",
                "【进化时】【攻击时】[每回合1次]可丢弃战斗区中的1张选项卡牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_blocker_and_immunity(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_blocker_and_immunity(ctx),
            },
        ),
        Effect::staged(When::WhenDigivolvingOrAttacking, UNSUSPEND),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn icons_special_lines_and_ace_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT19-064"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(
            crate::test_name_is(&CARD, "ジャスティモン：ブリッツアーム"),
            "ACE name alias (§2-3-1-4)"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ジャスティモン：アクセルアーム") && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ジャスティモン：クリティカルアーム") && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
    }

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: a legal Lv.5 source blast-digivolves into
    // Justimon: Blitz Arm ACE for free, during an opponent's attack.
    #[test]
    fn blast_digivolve_into_self() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window during their attack
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // a Lv.5 black blast source
        g.players[0].hand = vec!["BT19-064".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut blasted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(blasted, "the blast source was offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT19-064"),
            "blast-digivolved into Justimon: Blitz Arm ACE"
        );
    }

    // effect[1] [On Play]: same grant body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_grants_blocker_and_immunity() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-064".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let just = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT19-064"))
            .expect("Justimon on the field");
        assert!(
            crate::has_keyword(c, &reg, just.iid, Property::Blocker),
            "gained ＜Blocker＞ via [On Play]"
        );
        assert!(
            crate::collect_modifiers(c, &reg, just.iid)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "unaffected by opponent's Digimon's effects"
        );
    }

    // [When Digivolving]: grant ＜Blocker＞ + opponent-Digimon-effect immunity until their turn ends.
    #[test]
    fn when_digivolving_grants_blocker_and_immunity() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // Lv.5 black source (digivolve line cost 3)
        g.players[0].hand = vec!["BT19-064".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the OPT unsuspend (self is unsuspended anyway)
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "gained ＜Blocker＞"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "unaffected by opponent's Digimon's effects"
        );
    }

    // §15-7-5: at [When Digivolving] the carrier is unsuspended, so the benefit is empty — the
    // cost's gate is still offered, the Option really is trashed, and no "processing condition
    // unmet" is reported.
    #[test]
    fn the_trash_gate_is_offered_when_the_carrier_is_already_unsuspended() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPTION, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-OPT"]).with_effect_placement()); // the trash cost
        g.players[0].hand = vec!["BT19-064".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&TRASH_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the trash gate was still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost was really paid (the Option was trashed)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [When Attacking][OPT] (N3): a SUSPENDED Justimon (mid-attack) trashes a battle-area Option to
    // unsuspend itself.
    #[test]
    fn when_attacking_trashes_option_to_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPTION, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-064"])); // attacker (suspends on declaration)
        g.players[0]
            .battle
            .push(inst(2, &["T-OPT"]).with_effect_placement()); // own Option in battle (the trash cost)
        g.players[1].security = vec![SecCard::down("T-OPP".into())]; // 4000 < 11000 → attacker survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the cost
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // trash the Option
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Option was trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Justimon unsuspended itself"
        );
    }
}
