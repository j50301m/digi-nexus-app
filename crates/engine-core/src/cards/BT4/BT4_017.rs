//! BT4-017 RizeGreymon（ライズグレイモン） — Red Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Cyborg], Vaccine.
//! Digivolve: Red/Yellow Lv.4: Cost 3.
//! Effect: [Your Turn] This Digimon is also treated as yellow.
//!         [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the
//!         effect below.)・You may play a red or yellow Tamer card with a play cost of 4 or less
//!         from your hand without paying its memory cost.
//! Inherited: [When Attacking] If you have a Tamer in play, 1 of your opponent's Digimon gets
//!            -2000 DP for the turn.
//! Security: (none)
//!
//! Q&A references: Q1173, Q1174, Q1175.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_017::BURST_GATE;

use crate::decision::prompt::catalog::bt4_017::DP_PICK;

/// "a red or yellow Tamer card with a play cost of 4 or less" — the [Main] play filter.
fn red_or_yellow_tamer_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && (d.printed_colors().contains(&Color::Red) || d.printed_colors().contains(&Color::Yellow))
        && d.is_play_cost_at_most(4)
}

/// Whether `player` has any battle-area Tamer in play (top card is a Tamer).
fn has_tamer<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    player: Pid,
) -> bool {
    let registry = registry.read_registry();

    game.battle(player)
        .any(|i| top_card_def(game, registry, i.iid()).is_some_and(|d| d.is_tamer()))
}

const MAIN_DIGI_BURST: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Optional(&BURST_GATE),
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 2,
        may_decline: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        play_one_card_from_zones_step(ctx, &[Zone::Hand], red_or_yellow_tamer_le4)
    }),
};

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if !has_tamer(ctx.game, ctx.registry, ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT4-017",
    name: "ライズグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
        },
        DigivolveReq {
            colors: &[Color::Yellow],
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
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::DigiBurst(2)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have a Tamer in play, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】自分のテイマーがいるとき、このターンの間、相手のデジモン1体のDPを-2000する。",
                "【攻擊時】場上存在我方馴獸師時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】当我方的场上存在驯兽师时，本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.)・You may play a red or yellow Tamer card with a play cost of 4 or less from your hand without paying its memory cost.",
                "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・自分の手札から、赤か黄の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。",
                "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・從我方手牌中，使1張登場消耗值4以下的紅色或黃色馴獸師卡不需耗費消耗值即可登場。",
                "【主要】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・可以从我方的手牌中，不支付费用登场1张登场费用不高于4的红色或黄色驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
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
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::AddColor(Color::Yellow)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-YTMR",
        name: "Yellowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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

    // The BT9-109 shape: a buried card whose own inherited box bars effects from trashing it
    // (Q1923 — the controller's own ＜Digi-Burst＞ cost included).
    static XAB: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("X抗体") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn a_short_digi_burst_plays_no_tamer_and_says_so() {
        let reg = Registry::new(vec![&CARD, &BASE, &YELLOW_TAMER, &XAB]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-XAB", "T-BASE", "BT4-017"]));
        g.players[0].hand = vec!["T-YTMR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { options, .. } => {
                    e.answer_choice(Answer::Indices((0..options.len()).collect()))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-YTMR".to_string()],
            "a ＜Digi-Burst 2＞ that only trashed 1 card buys no free Tamer"
        );
        assert!(
            c.players[0].battle[0].stack().iter().any(|x| x == "T-XAB"),
            "the guarded card stayed"
        );
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT4-017")
            )),
            "an unpayable cost was not declared: {:?}",
            e.events()
        );
        assert!(c.players[0].trash.is_empty());
    }

    #[test]
    fn treated_as_yellow_on_your_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-017"]));
        assert!(crate::effective_colors(&g, &reg, 1).contains(&Color::Yellow));
        // On the opponent's turn it is red only.
        g.turn = 1;
        assert!(!crate::effective_colors(&g, &reg, 1).contains(&Color::Yellow));
    }

    #[test]
    fn digi_burst_plays_a_yellow_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BASE, &YELLOW_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0]
            .battle
            .push(inst(1, &["T-BASE", "T-BASE", "BT4-017"]));
        g.players[0].hand = vec!["T-YTMR".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        // The burst gate, then the labeled play gate, then the mandatory pick (sole candidate).
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min.max(1))).collect()))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["BT4-017".to_string()]);
        assert!(
            c.players[0].battle.iter().any(|i| i.stack() == ["T-YTMR"]),
            "the Tamer entered"
        );
        assert_eq!(crate::memory_from(c, 0), mem_before, "played for free");
    }

    #[test]
    fn inherited_attack_debuffs_with_tamer_in_play() {
        let reg = Registry::new(vec![&CARD, &BASE, &YELLOW_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // RizeGreymon as an under-card of a Lv.6 attacker so its INHERITED box is live.
        g.players[0].battle.push(inst(1, &["BT4-017", "T-BASE"]));
        g.players[0].battle.push(inst(2, &["T-YTMR"])); // a Tamer in play
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            3000,
            "5000 - 2000 with a Tamer in play"
        );
    }

    // §15-7-4: declining the burst gate trashes no digivolution card and plays no Tamer.
    #[test]
    fn declining_the_burst_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &YELLOW_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0]
            .battle
            .push(inst(1, &["T-BASE", "T-BASE", "BT4-017"]));
        g.players[0].hand = vec!["T-YTMR".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack().len(),
            3,
            "no digivolution card was trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YTMR"),
            "the Tamer stayed in hand"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Main] is still declarable"
        );
    }
}
