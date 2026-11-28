//! BT4-062 Nidhoggmon（ニーズヘッグモン） — Green Digimon, Lv.6, DP 13000, play cost 13, Mega, [Dark Dragon], Virus.
//! Digivolve: cost 5 from a Lv.5 Green.
//! Effect: [When Digivolving] ＜Digi-Burst 4＞ (Trash 4 of this Digimon's digivolution cards to
//!         activate the effect below.)
//!         ・Suspend all of your opponent's Digimon with 5000 DP or less. Then, place all of your
//!           opponent's suspended Digimon at the bottom of their owners' decks in any order. Trash
//!           all of the digivolution cards of those Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

const WHEN_DIGIVOLVING: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 4,
        may_decline: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let ops: Vec<Op> = Simultaneous::Suspend {
            targets: ctx.all_digimons(Filter::opponent_digimon().max_dp(5000)),
        }
        .into_ops();
        if ops.is_empty() {
            return bottom_all_suspended(ctx);
        }
        Ok(Outcome::then_sequence(ops, |ctx, _applied| {
            bottom_all_suspended(ctx)
        }))
    }),
};

/// "Then, place all of your opponent's suspended Digimon at the bottom of their owners' decks in any
/// order. Trash all of the digivolution cards of those Digimon." — the set is READ on the board the
/// suspends left (Q1219 covers the ones already suspended). §15-15-5-3: a Digimon that "isn't
/// affected by your effects" can be chosen by the suspend and never become suspended, so a union of
/// the suspend targets would answer wrongly. `ReturnToDeckBottom` trashes the digivolution cards
/// (§4-7-8).
fn bottom_all_suspended(ctx: &Ctx) -> RunResult {
    let ops: Vec<Op> = Simultaneous::ReturnToDeck {
        targets: ctx.all_digimons(Filter::opponent_digimon().suspended(true)),
        top: false,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT4-062",
    name: "ニーズヘッグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 5,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    // M3: declare the ＜Digi-Burst 4＞ icon (detection only; the burst behaviour is the body above).
    properties: &[Property::DigiBurst(4)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] ＜Digi-Burst 4＞ (Trash 4 of this Digimon's digivolution cards to activate the effect below.)・Suspend all of your opponent's Digimon with 5000 DP or less. Then, place all of your opponent's suspended Digimon at the bottom of their owners' decks in any order. Trash all of the digivolution cards of those Digimon.",
            "【進化時】≪デジバースト4≫（このデジモンの進化元を、選んで4枚破棄することで、以下の効果を発揮する）・DP5000以下の相手のデジモン全てをレストさせる。その後、レスト状態の相手のデジモン全てを好きな順番でデッキの下に戻す。そのデジモンの持つ進化元は破棄する。",
            "【進化時】《數碼爆裂4》（選擇並廢除4張此數碼寶貝的進化元卡，發揮以下的效果）・使對方DP值5000以下的數碼寶貝全體休息。之後，將對方休息狀態的數碼寶貝全體依任意順序放回卡組下面。廢除該數碼寶貝所持有的進化元。",
            "【进化时】≪数码爆裂4≫（可选择并丢弃此数码宝贝的4张进化源，并发动以下效果）\n・将对方所有DP不高于5000的数码宝贝转换为休息状态。此后，对方所有处于休息状态的数码宝贝自选顺序放回到卡组最下方，丢弃该数码宝贝的所有进化源。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid
                    .clone()
                    .clone()
                    .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 4)
            })),
            stages: &EffectStage::By(WHEN_DIGIVOLVING),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FROM: CardDef = CardDef {
        number: "T-FROM",
        name: "Frommon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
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
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // §15-15-5-3: a Digimon may be chosen by "suspend all ≤5000 DP" and still not become suspended.
    // The "Then" reads the resolved board, so it is not among "all of your opponent's suspended
    // Digimon". Reverting the two-step split unions it back in and it is deck-bottomed anyway.
    #[test]
    fn a_digimon_that_never_suspended_is_not_decked() {
        let reg = Registry::new(vec![&CARD, &BASE, &FROM, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(
            1,
            &["T-BASE", "T-BASE", "T-BASE", "T-BASE", "T-FROM"],
            false,
        ));
        g.players[0].hand = vec!["BT4-062".into()];
        let mut small = stack_of(10, &["T-SML"], false); // 5000 DP, but it cannot be suspended
        small.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(small);
        g.players[1].battle.push(stack_of(11, &["T-BIG"], true)); // already suspended → decked
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseCards { .. } => {
                    e.answer_choice(Answer::Indices(vec![1, 2, 3, 4]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Digimon that never suspended stays on the field"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the already-suspended one is decked (Q1219)"
        );
    }

    // Digivolve Nidhoggmon onto a Lv.5 over 4 digivolution cards ⇒ Digi-Burst 4 payable.
    // A ≤5000 opponent gets suspended then sent to deck bottom; an already-suspended big one
    // (Q1219) is also sent to deck bottom; an unsuspended >5000 one survives.
    #[test]
    fn digi_burst_suspends_small_and_decks_all_suspended() {
        let reg = Registry::new(vec![&CARD, &BASE, &FROM, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        // Source = Frommon over 4 base cards (5 in stack incl. top) ⇒ after digivolve, 5 under-cards.
        g.players[0].battle.push(stack_of(
            1,
            &["T-BASE", "T-BASE", "T-BASE", "T-BASE", "T-FROM"],
            false,
        ));
        g.players[0].hand = vec!["BT4-062".into()];
        g.players[1].battle.push(stack_of(10, &["T-SML"], false)); // 5000, unsuspended → suspend + deck
        g.players[1].battle.push(stack_of(11, &["T-BIG"], true)); // 11000, already suspended → deck (Q1219)
        g.players[1].battle.push(stack_of(12, &["T-BIG"], false)); // 11000, unsuspended → survives
        let mut e = Engine::new(g, &reg);
        let r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        // With 5 digivolution cards and a ＜Digi-Burst 4＞ cost the player now chooses
        // WHICH 4 pay — answer the top 4 (indices 1..=4) so the bottom card survives.
        let mut r = r;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseCards { options, min, .. } => {
                    assert_eq!(
                        (options.len(), min),
                        (5, 4),
                        "choose 4 of the 5 under-cards"
                    );
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![1, 2, 3, 4]),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-BASE".to_string(), "BT4-062".to_string()]),
            "the one digivolution card the player did NOT choose is still there"
        );
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // small decked
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 11)); // already-suspended big decked
        assert!(c.players[1].battle.iter().any(|i| i.iid == 12)); // unsuspended big survives
    }
}
