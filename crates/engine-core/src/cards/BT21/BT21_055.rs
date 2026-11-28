//! BT21-055 Sunarizamon（スナリザモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Reptile]·
//!   [LIBERATOR]. (Rule) Trait: Has [Mineral] Type.
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a card with the [Mineral] or [Rock] trait,
//!     reduce the digivolution cost by 1.
//!   (Rule) Trait: Has [Mineral] Type.
//! [Inherited]
//!   When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, delete
//!     1 of your opponent's Digimon with a play cost of 4 or less.
//! [Security] (none)
//! Q&A: Q4559 — the [Your Turn] effect does NOT trigger from the breeding area (battle-area only).
//!
//! - The inherited trigger checks the original host traits captured before trashing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_055::DELETE_PICK;

/// "a card with the [Mineral] or [Rock] trait" — the digivolve-INTO target predicate.
fn into_mineral_or_rock(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_055::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_055::TRAIT_EXACT_2.matches(&d))
}

/// inherited M1 reactor: when an effect trashes this card from a digivolution stack, delete 1 opponent
/// Digimon with play cost ≤ 4.
fn inherited_trashed_delete(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(4));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
        {
            Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT21-055",
    name: "スナリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
    rule_traits: &["鉱物型"],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-registration-0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: None,
        text: PromptText::new(
            "When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, delete 1 of your opponent's Digimon with a play cost of 4 or less.",
            "このカードが特徴に「鉱物型」/「鉱石型」を持つデジモンの進化元から効果で破棄されたとき、登場コスト4以下の相手のデジモン1体を消滅させる。",
            "這張卡片因效果而從擁有「礦物型」/「礦石型」特徵的數碼寶貝進化元中被廢除時，消滅對方1隻登場消耗值4以下的數碼寶貝。",
            "当此卡牌因效果从拥有“矿物型”/“矿石型”特征的数码宝贝进化源中被丢弃时，消灭对方1只登场费用不高于4的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::ThisDigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(|ctx| {
                trashed_from_host_with_traits(
                    ctx,
                    &[
                        &crate::card_query::catalog::bt21_055::TRAIT_EXACT_1,
                        &crate::card_query::catalog::bt21_055::TRAIT_EXACT_2,
                    ],
                )
            })),
            run: |ctx| inherited_trashed_delete(ctx),
        },
    )],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_mineral_or_rock,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINERAL4: CardDef = CardDef {
        number: "T-MIN4",
        name: "Mineralmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-PLN4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_and_rule_trait() {
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "鉱物型"),
            "(Rule) [Mineral]"
        );
    }

    // [Your Turn]: digivolving Sunarizamon INTO a [Mineral] card reduces the cost by 1 (3 − 1 = 2).
    #[test]
    fn window_reduces_mineral_digivolve_by_one() {
        let reg = Registry::new(vec![&CARD, &MINERAL4, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-055"]));
        g.players[0].hand = vec!["T-MIN4".into()];
        g.players[0].deck = vec!["T-CAR".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 10 - 2, "cost 3 reduced by 1 = 2");
    }

    #[test]
    fn window_does_not_fire_for_plain_target() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-055"]));
        g.players[0].hand = vec!["T-PLN4".into()];
        g.players[0].deck = vec!["T-CAR".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 10 - 3, "plain target → full cost 3");
    }

    // inherited: an effect trashing Sunarizamon from a stack deletes a play-cost-≤4 opponent Digimon.
    #[test]
    fn inherited_trash_deletes_le4_playcost() {
        static TRASHER: CardDef = CardDef {
            number: "T-TRSH",
            name: "Trashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashBottomDigivolution {
                                iid: ctx.game.test_reference(1),
                                count: Declared::Fixed(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &MINERAL4, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // p0 stack: Sunarizamon (bottom dv card) under a Mineral top — the inherited box is live.
        g.players[0].battle.push(inst(1, &["BT21-055", "T-MIN4"]));
        g.players[0].battle.push(inst(2, &["T-TRSH"])); // its [Main] trashes p0's bottom dv card
        g.players[1].battle.push(inst(10, &["T-CAR"])); // play cost 4 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "play-cost-≤4 opponent deleted"
        );
    }
    // "When THIS Digimon would digivolve": a bystander BT21-055 must NOT hand its −1 to a
    // DIFFERENT Digimon digivolving into a [Mineral] card (cross-instance responder pool;
    // the self-iid gate rejects it — pass-2 sweep, revert-proven).
    #[test]
    fn bystander_gives_no_discount_to_another_digimon() {
        static K3: CardDef = CardDef {
            number: "T-K3",
            name: "Black3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MINERAL4, &K3, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-K3"])); // the digivolving Digimon
        g.players[0].battle.push(inst(2, &["BT21-055"])); // bystander BT21-055
        g.players[0].hand = vec!["T-MIN4".into()];
        g.players[0].deck = vec!["T-MIN4".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            10 - 3,
            "full cost 3 paid — no bystander discount"
        );
    }
}
