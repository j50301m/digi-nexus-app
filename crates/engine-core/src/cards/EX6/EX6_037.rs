//! EX6-037 Spadamon（スパーダモン） — digimon / black·red / Lv.3 / DP 1000 / play 3 / Rookie / Free / [Weapon]·[Legend-Arms].
//! Digivolve: colors black·red; cost 1; level 2.
//! Effect: [特殊進化] 〔進化〕「サクットモン」/「カッキンモン」:コスト0
//! ［手札］【メイン】1コスト支払い、このカードを特徴に「Legend-Arms」を持つかLv.3の自分のデジモン1体の進化元の下に置くことで、≪1ドロー≫。【登場時】自分の手札から、特徴に「Legend-Arms」を持つカード1枚を破棄することで、≪2ドロー≫。
//! Inherited: 【アタック時】[ターンに1回]DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

/// Host eligibility for the `{Hand}[Main]` placement: "1 of your [Legend-Arms] trait or 1 of your
/// level 3 Digimon".
fn host_ok(def: &impl CardTraits) -> bool {
    legend_arms(def, &crate::card_query::catalog::ex6_037::TRAIT_EXACT_1) || def.is_level(3)
}

/// Q3760: the whole `{Hand}[Main]` is one activation condition — offer it only with an eligible host
/// in play (no host ⇒ can't pay-only).
fn has_host(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d)))
}

use crate::decision::prompt::catalog::ex6_037::DELETE_TARGET;
use crate::decision::prompt::catalog::ex6_037::DRAW_GATE;
use crate::decision::prompt::catalog::ex6_037::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::ex6_037::PLACE_HOST_PROMPT;
use crate::decision::prompt::catalog::ex6_037::TRASH_LEGEND_ARMS;

/// Your Digimon this card may be placed under.
fn place_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d)))
        .collect()
}

/// `{Hand}[Main]`: pay 1 + place self under an eligible host → draw 1.
static HAND_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&HAND_MAIN_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::pay_memory(1),
        CostStep::place_hand(place_hosts, &PLACE_HOST_PROMPT, false, true),
    )),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
    }),
});

/// `[On Play]`: by trashing 1 [Legend-Arms] card in hand, draw 2 (§15-7-2 — forced when payable).
const ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DRAW_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| legend_arms(&d, &crate::card_query::catalog::ex6_037::TRAIT_EXACT_1),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_LEGEND_ARMS,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

/// Inherited `[When Attacking][OPT]`: delete 1 opponent Digimon with ≤3000 DP.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_TARGET,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX6-037",
    name: "スパーダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Sakuttomon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("サクットモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Kakkinmon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("カッキンモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WEAPON, crate::TypeTrait::LEGEND_ARMS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【アタック時】[ターンに1回]DP3000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻DP值3000以下的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只DP不高于3000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "［手札］【メイン】",
                "［手牌］【主要】",
                "[手牌]【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] By paying 1 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 3 Digimon's bottom digivolution card, ＜Draw 1＞.",
                "［手札］【メイン】1コスト支払い、このカードを特徴に「Legend-Arms」を持つかLv.3の自分のデジモン1体の進化元の下に置くことで、≪1ドロー≫。",
                "［手牌］【主要】耗費1消耗值，將這張卡片放置在我方1隻擁有「Legend-Arms」特徵或Lv.3的數碼寶貝的進化元下面，《1抽》。",
                "[手牌]【主要】可支付1费用，然后将此卡牌置于我方1只拥有“Legend-Arms”特征或Lv.3的数码宝贝的进化源最下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 card with the [Legend-Arms] trait in your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、特徴に「Legend-Arms」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張擁有「Legend-Arms」特徵的卡片，《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张拥有“Legend-Arms”特征的卡牌，并《抽2张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(has_host)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LA_HOST: CardDef = CardDef {
        number: "T-LAHOST",
        name: "LegendHost",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static LV3_HOST: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3host",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4_PLAIN: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4plain",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OTHER_LA: CardDef = CardDef {
        number: "T-OTHER-LA",
        name: "OtherArms",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static FOE_3K: CardDef = CardDef {
        number: "T-F3K",
        name: "Foethreekmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_5K: CardDef = CardDef {
        number: "T-F5K",
        name: "Foefivekmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    #[test]
    fn digivolve_lines_are_single_colour_or() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "§4-24 dual = two OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("サクットモン") && r.cost == 0)
        );
    }

    // Q3760: no eligible [Legend-Arms]/Lv.3 host ⇒ the {Hand}[Main] is not offered.
    #[test]
    fn hand_main_only_legal_with_eligible_host() {
        let reg = Registry::new(vec![&CARD, &LV4_PLAIN, &LA_HOST, &LV3_HOST]);
        let mut g = main_game();
        g.players[0].battle.push(stack_of(1, &["T-LV4"])); // Lv.4 plain — not eligible
        g.players[0].hand = vec!["EX6-037".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                })
        );
        g.players[0].battle.push(stack_of(2, &["T-LAHOST"])); // [Legend-Arms] host
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    #[test]
    fn hand_main_places_self_and_draws_one() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = main_game();
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-037".into()];
        g.players[0].deck = vec!["T-LV3".into()]; // one card for the draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // activation gate
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "both cost ops took effect — no §15-7-2 line"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("EX6-037"),
            "placed at bottom"
        );
        assert_eq!(c.memory, 4, "paid 1 memory");
        assert_eq!(c.players[0].hand.len(), 1, "drew 1 (the deck card)");
    }

    // Q3760 / §15-7-2: the memory and the placement are ONE cost — both ops sit in the `cost`
    // batch, so a placement that does not happen buys nothing. In an `Ops` batch after the memory
    // the reward would land whatever the placement did.
    #[test]
    fn the_memory_and_the_placement_are_one_cost_batch() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = main_game();
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-037".into()];
        g.players[0].deck = vec!["T-LV3".into()]; // one card for the draw
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX6-037".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 0 },
            When::Main,
            None,
            None,
            Some(0),
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            CARD.effects[0].test_run(&ctx).expect("no pause")
        else {
            panic!("the memory and the placement are one cost (Q3760)");
        };
        assert!(
            matches!(
                cost.as_slice(),
                [
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: -1
                    },
                    crate::OpData::PlaceHandCardUnderAsDigivolution {
                        host: 10,
                        hand_index: 0,
                        bottom: true
                    },
                ]
            ),
            "both halves of the by-cost are in the cost batch: {cost:?}"
        );
    }

    // [On Play]: with a [Legend-Arms] card in hand, trash it → draw 2.
    #[test]
    fn on_play_trashes_legend_arms_draws_two() {
        let reg = Registry::new(vec![&CARD, &OTHER_LA, &LV3_HOST]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-037".into(), "T-OTHER-LA".into()];
        g.players[0].deck = vec!["T-LV3".into(), "T-LV3".into(), "T-LV3".into()];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OTHER-LA".to_string()),
            "the [Legend-Arms] was trashed"
        );
        // -1 (Spadamon played) -1 (the trashed cost) +2 (drew 2) = net +0 to before_hand.
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "played Spadamon, trashed 1, drew 2"
        );
    }

    // §15-7-4: the trash-1-to-draw-2 pay is the player's choice — declining the labeled gate keeps
    // the [Legend-Arms] card and draws nothing.
    #[test]
    fn declining_the_draw_gate_keeps_the_legend_arms_card() {
        let reg = Registry::new(vec![&CARD, &OTHER_LA, &LV3_HOST]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-037".into(), "T-OTHER-LA".into()];
        g.players[0].deck = vec!["T-LV3".into(), "T-LV3".into(), "T-LV3".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DRAW_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&DRAW_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the trash-to-draw cost was offered as a gate");
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OTHER-LA".to_string()),
            "declined → the [Legend-Arms] card stays in hand"
        );
        assert_eq!(c.players[0].deck.len(), deck_before, "declined → no draw");
    }

    // [On Play]: no [Legend-Arms] card in hand → no cost payable → no draw.
    #[test]
    fn on_play_no_legend_arms_in_hand_is_noop() {
        let reg = Registry::new(vec![&CARD, &LV3_HOST]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-037".into(), "T-LV3".into()];
        g.players[0].deck = vec!["T-LV3".into(), "T-LV3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // Only the played Spadamon left the hand (T-LV3 remains); no draw happened.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LV3".to_string()),
            "no [Legend-Arms] to trash → no cost"
        );
        assert_eq!(c.players[0].deck.len(), 2, "no draw happened");
    }

    // Inherited [When Attacking][OPT]: a ≤3000 DP opponent Digimon is deleted; a 5000 DP one is not
    // a candidate.
    #[test]
    fn inherited_deletes_le_3000_dp_only() {
        let reg = Registry::new(vec![&CARD, &LV3_HOST, &FOE_3K, &FOE_5K]);
        let mut g = main_game();
        g.players[0].battle.push(stack_of(1, &["EX6-037", "T-LV3"])); // Spadamon buried, host on top
        g.players[1].battle.push(stack_of(9, &["T-F3K"])); // 3000 DP — deletable
        g.players[1].battle.push(stack_of(8, &["T-F5K"])); // 5000 DP — not a candidate
        g.players[1].security = vec![SecCard::down("T-LV3".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&9), "the 3000 DP Digimon is a candidate");
                    assert!(
                        !options.contains(&8),
                        "the 5000 DP Digimon is NOT a candidate"
                    );
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the ≤3000 DP Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 8),
            "the 5000 DP Digimon survives"
        );
    }

    // §15-7-4: declining the gate pays no memory and leaves this card in hand.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = main_game();
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-037".into()];
        g.players[0].deck = vec!["T-LV3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert_eq!(c.memory, 5, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX6-037"),
            "the card stayed in hand"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the host"
        );
    }
}
