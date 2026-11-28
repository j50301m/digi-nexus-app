//! BT7-025 Beowolfmon（ベオウルフモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Hybrid, [Warrior], Variable.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: When one of your Digimon with a Tamer card in its digivolution cards digivolves into this
//!         card in your hand, reduce the memory cost of the digivolution by 2.
//!         [When Attacking] You may return 1 card with [Hybrid] in its traits from this Digimon's
//!         digivolution cards to your hand to return 1 of your opponent's level 4 or lower Digimon to
//!         its owner's hand. Trash all of the digivolution cards of that Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §1-3-9, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_025::RETURN_CARD_PICK;
use crate::decision::prompt::catalog::bt7_025::RETURN_GATE;
use crate::decision::prompt::catalog::bt7_025::TARGET_PICK;

/// Whether instance `iid` has a Tamer card among its digivolution cards (the under-stack). Reads
/// PRINTED card types only (off-field safe).
fn source_has_tamer_under(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| d.printed_card_type() == CardType::Tamer)
    })
}

fn would_digivolve_reduce(ctx: &IncomingDigivolutionCtx) -> RunResult {
    if !ctx
        .digivolving_digimon_sources()
        .iter()
        .any(|source| source_has_tamer_under(ctx, source.clone()))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(2)))
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| crate::card_query::catalog::bt7_025::TRAIT_EXACT_1.matches(&d),
        prompt: &RETURN_CARD_PICK,
        to_deck_bottom: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // "to return 1 of your opponent's level 4 or lower Digimon".
        let targets = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
        if targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &TARGET_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        // §4-7-8: the return ALSO trashes its digivolution + link cards — that IS the printed
        // "Trash all of the digivolution cards of that Digimon".
        Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT7-025",
    name: "ベオウルフモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::WARRIOR],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may return 1 card with [Hybrid] in its traits from this Digimon's digivolution cards to your hand to return 1 of your opponent's level 4 or lower Digimon to its owner's hand. Trash all of the digivolution cards of that Digimon.",
                "【アタック時】このデジモンの進化元から、特徴に「ハイブリッド体」を持つカード1枚を手札に戻すことで、Lv.4以下の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【攻擊時】從此數碼寶貝的進化元中，將1張擁有「混合體」特徵的卡片放回手牌，並將對方1隻Lv.4以下數碼寶貝放回手牌。廢除該數碼寶貝持有的進化元卡。",
                "【攻击时】可从此数码宝贝的进化源中，将1张拥有“混合体”特征的卡牌放回到手牌中，并将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When one of your Digimon with a Tamer card in its digivolution cards digivolves into this card in your hand, reduce the memory cost of the digivolution by 2.",
                "進化元にテイマーカードを持つ自分のデジモンが手札のこのカードに進化するとき、支払う進化コストを-2する。",
                "進化元中持有馴獸師卡的我方數碼寶貝進化成手牌中這張卡片時，耗費進化消耗值-2。",
                "当我方进化源中持有驯兽师卡牌的数码宝贝将要进化成手牌中的此卡牌时，需支付的进化费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_digivolve_reduce(ctx),
        }),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Source4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HYBRID_UNDER: CardDef = CardDef {
        number: "T-HYB",
        name: "ガルムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[],
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-FOE4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-FOE5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    /// Drive a digivolve from hand into Beowolfmon onto source iid 1 and return memory PAID.
    fn digivolve_cost_paid(source_stack: &[&str]) -> i32 {
        let reg = Registry::new(vec![&CARD, &SRC4, &TAMER, &HYBRID_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, source_stack, false));
        g.players[0].hand = vec!["BT7-025".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "digivolve resolved");
        start - crate::memory_from(e.committed(), 0)
    }

    // The source has a Tamer in its digivolution cards ⇒ the printed cost 3 is reduced by 2 = 1.
    #[test]
    fn reduces_cost_when_source_has_tamer_under() {
        assert_eq!(
            digivolve_cost_paid(&["T-TMR", "T-SRC4"]),
            1,
            "3 − 2 (Tamer under the source)"
        );
    }

    // No Tamer under the source ⇒ no reduction (full printed cost 3).
    #[test]
    fn no_reduction_without_tamer_under() {
        assert_eq!(
            digivolve_cost_paid(&["T-SRC4"]),
            3,
            "no Tamer under ⇒ full cost 3"
        );
    }

    // [When Attacking]: opt in, return the [Hybrid] under-card to hand, then return a ≤Lv4 opponent
    // Digimon to its owner's hand (its digivolution cards trashed per §4-7-8). A Lv.5 opponent is not
    // a target.
    #[test]
    fn when_attacking_returns_hybrid_and_le4_foe() {
        let reg = Registry::new(vec![&CARD, &SRC4, &HYBRID_UNDER, &FOE4, &FOE5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        // Beowolfmon (iid 1) over a [Hybrid] under-card. Attack the player to fire [When Attacking].
        g.players[0]
            .battle
            .push(inst(1, &["T-HYB", "BT7-025"], false));
        g.players[0].hand = vec![];
        // Opp Lv.4 (a target) with a digivolution card to verify §4-7-8 trash; opp Lv.5 (no match).
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FOE4"], false)); // Lv.4, 1 digi-card
        g.players[1].battle.push(inst(11, &["T-FOE5"], false)); // Lv.5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the [Hybrid] under-card
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "≤Lv4 targetable, Lv.5 not"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The [Hybrid] under-card returned to hand.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HYB".to_string()),
            "[Hybrid] under-card returned to hand"
        );
        // The Lv.4 opponent returned to hand; its digivolution card was trashed (§4-7-8).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 foe returned to hand"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "its digivolution card trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 foe survives"
        );
    }
}
