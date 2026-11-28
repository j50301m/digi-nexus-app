//! BT12-073 Impmon (X Antibody)（インプモンX抗体） — Digimon / Purple / Lv.3 / DP 2000 / play 4
//! digivolve: Purple Lv.2: cost 0 · [Special Digivolution Condition] [Digivolve] 0 from [Impmon]
//! Form: Rookie · Attribute: Virus · Traits: [Evil]/[X-Antibody]
//! [Effect] [On Play][When Digivolving] By trashing 1 Option card in your hand, you may return 1
//!          Digimon card with the [Evil], [Wizard], or [Demon Lord] trait from your trash to your hand.
//! [Inherited] [When Attacking][Once Per Turn] Trash the top 2 cards of your deck.
//! [Security] (none)
//!
//! - special digivolve "[Digivolve] 0 from [Impmon]": `name_exact` line, cost 0.
//! - `[On Play][When Digivolving]` (two `Effect`s, one `run`): the §15-7 cost is "by trashing 1 Option
//!   card in your hand" → labeled yes/no gate (§15-7-5: offered whenever an Option is in hand, whether
//!   or not the trash holds a return target), then trash the chosen Option + return the chosen Digimon
//!   (`Op::TrashFromHand` + `Op::MoveToHand{ Trash }`).
//! - inherited `[When Attacking][OPT]` mill 2 (`Op::TrashTopDeck { n: 2 }`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_073::COST_GATE;
use crate::decision::prompt::catalog::bt12_073::RETURN_PICK;
use crate::decision::prompt::catalog::bt12_073::TRASH_PICK;

/// "a Digimon card with the [Evil], [Wizard], or [Demon Lord] trait".
fn return_target(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt12_073::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt12_073::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt12_073::TRAIT_EXACT_3.matches(&d))
}

/// The return candidates: matching Digimon in the controller's trash, as (index, card).
fn trash_return_cands(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(return_target))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

static ON_PLAY_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| d.is_option_card(),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        {
            // §15-8-3-7: the trash is read after the cost was paid — the Option it just trashed is
            // itself in there now (ruling 95 / Q3663), though only Digimon qualify here.
            let return_cands = trash_return_cands(ctx);
            let return_opts: Vec<CardId> = return_cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&rsel) = ctx
                .pick_from_cards_prompt(return_opts, 0, 1, &RETURN_PICK)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&(trash_idx, _)) = return_cands.get(rsel) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![trash_idx],
            }]))
        }
    }),
});

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-073",
    name: "インプモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Impmon] (bare name, alias-aware).
        DigivolveReq {
            cost: 0,
            name_exact: Some("インプモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EVIL, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Trash the top 2 cards of your deck.",
                "【アタック時】[ターンに1回]自分のデッキの上から2枚破棄する。",
                "【攻擊時】［每回合1次］從我方卡組最上面廢除2張卡片。",
                "【攻击时】[每回合1次]丢弃我方卡组最上方的2张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] By trashing 1 Option card in your hand, you may return 1 Digimon card with the [Evil], [Wizard], or [Demon Lord] trait from your trash to your hand.",
                "【登場時】【進化時】自分の手札から、オプションカード1枚を破棄することで、自分のトラッシュから、特徴に「小悪魔型」か「魔人型」か「魔王型」を持つデジモンカード1枚を手札に戻せる。",
                "【登場時】【進化時】從我方手牌中，廢除1張行動卡，從我方廢卡區中，將1張擁有「小惡魔型」或「魔人型」或「魔王型」特徵的數碼寶貝卡放回手牌。",
                "【登场时】【进化时】可从我方的手牌中，丢弃1张选项卡牌，并可以从我方的废弃区中，将1张拥有“小恶魔型”或“魔人型”或“魔王型”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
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

    static OPTION: CardDef = CardDef {
        number: "T-OPT",
        name: "Optionmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static EVIL_DIGI: CardDef = CardDef {
        number: "T-EVIL",
        name: "Evilmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DEMON_LORD],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_digivolve_and_xantibody_trait() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("インプモン") && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "trait is X-Antibody (hyphen)"
        );
    }

    // [On Play]: trash an Option from hand → return the [Demon Lord] Digimon from trash to hand.
    #[test]
    fn on_play_trashes_option_returns_demon_lord() {
        let reg = Registry::new(vec![&CARD, &OPTION, &EVIL_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-073".into(), "T-OPT".into()];
        g.players[0].trash = vec!["T-EVIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-EVIL"),
            "Demon Lord returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT"),
            "the Option was trashed as the cost"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-EVIL"),
            "the returned card left the trash"
        );
    }

    // effect[1] [When Digivolving]: same body, driven via digivolve.
    #[test]
    fn when_digivolving_trashes_option_returns_demon_lord() {
        static SRC2: CardDef = CardDef {
            number: "T-S2",
            name: "Src2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPTION, &EVIL_DIGI, &SRC2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S2"]));
        g.players[0].hand = vec!["BT12-073".into(), "T-OPT".into()];
        g.players[0].trash = vec!["T-EVIL".into()];
        g.players[0].deck = vec!["T-S2".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-EVIL"),
            "Demon Lord returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT"),
            "the Option was trashed as the cost"
        );
    }

    // §15-7-5 (ruling 99): the Option trash is offered with an empty trash — the return half then
    // finds nothing. The Option really goes to the trash, nothing comes back, and no §15-7-2 line.
    #[test]
    fn the_option_trash_gate_is_offered_with_nothing_to_return() {
        let reg = Registry::new(vec![&CARD, &OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-073".into(), "T-OPT".into()];
        // Empty trash: nothing to return.
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the trash cost is payable, so the gate is asked"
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-OPT".to_string()],
            "the Option really was trashed as the cost, and nothing came back"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-OPT"),
            "it left the hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // Inherited [When Attacking][OPT] mills 2.
    #[test]
    fn inherited_when_attacking_mills_2() {
        let reg = Registry::new(vec![&CARD, &FOE, &EVIL_DIGI, &OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // BT12-073 is a digivolution card under a top so its inherited box fires for the carrier.
        g.players[0].battle.push(inst(1, &["BT12-073", "T-FOE"]));
        g.players[0].deck = vec![
            FOE.number.into(),
            OPTION.number.into(),
            EVIL_DIGI.number.into(),
        ];
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().players[0]
                .trash
                .iter()
                .filter(|x| x.as_str() == OPTION.number || x.as_str() == EVIL_DIGI.number)
                .count(),
            2,
            "milled 2"
        );
    }
    #[test]
    fn paid_option_can_be_followed_by_no_return() {
        let reg = Registry::new(vec![&CARD, &OPTION, &EVIL_DIGI]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec![CARD.number.into(), OPTION.number.into()];
        g.players[0].trash = vec![EVIL_DIGI.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );

        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseCards { min: 0, .. }
        ));
        assert_eq!(e.game().players[0].trash, [EVIL_DIGI.number, OPTION.number]);
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        assert!(e.committed().players[0].hand.is_empty());
        assert_eq!(
            e.committed().players[0].trash,
            [EVIL_DIGI.number, OPTION.number]
        );
    }
}
