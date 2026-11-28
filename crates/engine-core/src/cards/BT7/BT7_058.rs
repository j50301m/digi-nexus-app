//! BT7-058 SkullKnightmon（スカルナイトモン） — Black Digimon, Lv.4, DP 3000, play cost 4, Champion, [Undead], Virus.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [When Attacking] You may trash all of the digivolution cards of 1 of your [DeadlyAxemon]
//!         and place it at the bottom of this Digimon's digivolution cards to digivolve this Digimon
//!         into a [DarkKnightmon] in your hand without paying its memory cost.
//! Inherited: [Your Turn] While this Digimon has [Knightmon] or [Bagramon] in its name, it gains
//!            ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! Security: (none)
//!
//! Q&A references: Q1605.

use crate::card_query::catalog::bt7_058 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_058::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt7_058::HAND_PICK;
use crate::decision::prompt::catalog::bt7_058::SOURCE_PICK;

/// "[Knightmon] OR [Bagramon] in its name" — the inherited ＜Security Attack +1＞ gate.
fn knightmon_or_bagramon_name(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_KNIGHTMON) || d.matches_name(&query::PRINTED_1)
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DIGIVOLVE_GATE),
    payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
        candidates: |ctx| {
            ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_DEADLYAXEMON))
        },
        prompt: &SOURCE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        digivolve_after_placement(ctx, me)
    }),
});

fn digivolve_after_placement(ctx: &Ctx, me: Iid) -> RunResult {
    let cards: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && query::NAME_EXACT_DARKKNIGHTMON.matches(&d)
            }) && ctx.blast_digivolve_sources(c).contains(&me)
        })
        .map(|(i, _)| i)
        .collect();
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(&picked) = ctx
        .pick_from_cards_prompt(
            cards
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect(),
            1,
            1,
            &HAND_PICK,
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(into) = cards.get(picked).cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target: me,
        hand_index: into,
        payment: Payment::WithoutPaying,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-058",
    name: "スカルナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::UNDEAD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may trash all of the digivolution cards of 1 of your [DeadlyAxemon] and place it at the bottom of this Digimon's digivolution cards to digivolve this Digimon into a [DarkKnightmon] in your hand without paying its memory cost.",
            "【アタック時】自分の「デッドリーアックスモン」1体の進化元を全て破棄し、このデジモンの進化元の下に置くことで、このデジモンは手札の「ダークナイトモン」に進化コストを支払わずに進化できる。",
            "【攻擊時】廢除我方1隻「致命巨斧獸」的所有進化元，並放置在此數碼寶貝的進化元下面，此數碼寶貝不需耗費進化消耗值即可進化成手牌中的「黑暗騎士獸」。",
            "【攻击时】可丢弃我方1只“致命巨斧兽”的所有进化源，将其置于此数码宝贝进化源的最下方，并可以将此数码宝贝不支付费用进化成手牌中的“黑暗骑士兽”。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card()
                    .is_some_and(|d| knightmon_or_bagramon_name(&d))
            },
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DEADLYAXEMON: CardDef = CardDef {
        number: "T-DA",
        name: "デッドリーアックスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DARKKNIGHTMON: CardDef = CardDef {
        number: "T-DKN",
        name: "ダークナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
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
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Attacking]: trash the DeadlyAxemon's digivolution card, place DeadlyAxemon under
    // SkullKnightmon, then digivolve into DarkKnightmon from hand for free.
    #[test]
    fn when_attacking_places_deadlyaxemon_and_digivolves_into_darkknightmon() {
        let reg = Registry::new(vec![&CARD, &DEADLYAXEMON, &DARKKNIGHTMON, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // SkullKnightmon attacks the player.
        let mut atk = stack_of(1, &["BT7-058"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // A DeadlyAxemon WITH a digivolution card (T-UND) — that under-card is trashed by the place.
        g.players[0]
            .battle
            .push(stack_of(2, &["T-UND", "T-DA"], false));
        g.players[0].hand = vec!["T-DKN".into()];
        g.players[0].deck = vec!["T-UND".into()]; // §8-1-3 draw for the digivolve
        g.players[1].security = vec!["T-UND".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // the DeadlyAxemon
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
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        !e.game().players[0].battle.iter().any(|i| i.iid == 2),
                        "placement cost has actually removed DeadlyAxemon"
                    );
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .stack()
                            .contains(&DEADLYAXEMON.number.to_string())
                    );
                    e.answer_choice(Answer::Indices(vec![0])) // the DarkKnightmon
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // yes to the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // SkullKnightmon (iid 1) is now DarkKnightmon, with SkullKnightmon + DeadlyAxemon as
        // digivolution cards.
        let dk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("iid 1");
        assert_eq!(
            dk.stack_top().map(String::as_str),
            Some("T-DKN"),
            "digivolved into DarkKnightmon"
        );
        assert!(
            dk.stack().contains(&"BT7-058".to_string()),
            "SkullKnightmon is a digivolution card"
        );
        assert!(
            dk.stack().contains(&"T-DA".to_string()),
            "DeadlyAxemon placed at the bottom"
        );
        // The DeadlyAxemon's own field instance is gone, and its digivolution card (T-UND) trashed.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "DeadlyAxemon left the field"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-UND".to_string()),
            "DeadlyAxemon's digivolution card trashed"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5,
            "digivolve was free (no memory paid)"
        );
    }

    // No benefit does not prevent paying the independently available placement cost.
    #[test]
    fn when_attacking_can_pay_placement_without_darkknightmon_in_hand() {
        let reg = Registry::new(vec![&CARD, &DEADLYAXEMON, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        let mut atk = stack_of(1, &["BT7-058"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].battle.push(stack_of(2, &["T-DA"], false));
        g.players[0].hand = vec![]; // no DarkKnightmon
        g.players[1].security = vec!["T-UND".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(matches!(
            &e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        r = e.answer_choice(Answer::Iids(vec![2]));
        assert_eq!(r, StepResult::Idle);
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 2));
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some("BT7-058")
        );
        assert!(
            e.committed().players[0].battle[0]
                .stack()
                .contains(&"T-DA".into())
        );
    }

    // Inherited [Your Turn]: SkullKnightmon as a digivolution card grants the HOST ＜Security Attack
    // +1＞ while the host's name contains [Knightmon]/[Bagramon] — and NOT otherwise.
    #[test]
    fn inherited_security_attack_under_knightmon_name() {
        let reg = Registry::new(vec![&CARD, &DARKKNIGHTMON, &UNDER]);
        let mut g = Game::new();
        g.turn = 0; // your turn ([Your Turn])
        // SkullKnightmon (BT7-058) buried under DarkKnightmon (top name contains "Knightmon") → grant.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-058", "T-DKN"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "[Knightmon]-named host with SkullKnightmon under → ＜Security Attack +1＞"
        );
        // Control: SkullKnightmon under a NON-[Knightmon] host → no grant.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.players[0]
            .battle
            .push(stack_of(2, &["BT7-058", "T-UND"], false));
        assert!(
            !crate::has_keyword(&g2, &reg, 2, Property::SecurityAttack(1)),
            "non-[Knightmon] host → no ＜Security Attack +1＞"
        );
    }
}
