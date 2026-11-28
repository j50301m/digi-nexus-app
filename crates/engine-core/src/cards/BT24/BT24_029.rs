//! BT24-029 Whamon（ホエーモン） — Digimon / Blue / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Sea Animal]/[Iliad]/[TS].
//! Digivolve: Blue Lv.4: Cost 3.
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] By placing 1 play cost 5 or lower card with the [Sea Beast] or
//!     [TS] trait or [Aqua] or [Sea Animal] in any of its traits from your hand as this Digimon's
//!     bottom digivolution card, 1 of your opponent's Digimon or Tamers can't suspend until their
//!     turn ends.
//!   [End of Attack] [Once Per Turn] You may play 1 play cost 5 or lower [TS] trait card from
//!     this Digimon's digivolution cards without paying the cost.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] You may play 1 level 4 or lower blue Digimon card with the
//!     [TS] trait from this Digimon's digivolution cards without paying the cost.
//! Security: (none)
//! Q&A: Q5609 — the placeable cards are "1 play cost 5 or lower card with the [Sea Beast] or
//!   [TS] trait, or 1 play cost 5 or lower card with [Aqua] or [Sea Animal] in any of its traits"
//!   (the trait halves are exact, the [Aqua]/[Sea Animal] halves are trait SUBSTRINGS).
//!
//! - inherited `[When Attacking][OPT]` (BT22-024/BT24-028 idiom): play 1 ≤Lv.4 blue [TS] Digimon
//!   card from this Digimon's digivolution cards free.
//!
//! References: §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_029::NO_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt24_029::PLACE_GATE;
use crate::decision::prompt::catalog::bt24_029::PLACE_PICK;
use crate::decision::prompt::catalog::bt24_029::PLAY_GATE;
use crate::decision::prompt::catalog::bt24_029::PLAY_PICK;
use crate::decision::prompt::catalog::bt24_029::PLAY_UNDER_GATE;
use crate::decision::prompt::catalog::bt24_029::PLAY_UNDER_PICK;

/// Q5609: 「登場コスト5以下の、特徴に「水棲」を含むか特徴に「海獣型」/「TS」を持つカード」.
fn le_cost5_sea_family(d: LiveCard<'_>) -> bool {
    d.is_play_cost_at_most(5)
        && (crate::card_query::catalog::bt24_029::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt24_029::TRAIT_EXACT_1.matches(&d)
            || has_aqua_trait(&d, &crate::card_query::catalog::bt24_029::TRAIT_CONTAINS_1))
}

/// A ≤Lv.4 blue [TS] Digimon card (the inherited play-from-under candidate).
fn le4_blue_ts_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|lv| lv <= 4)
        && d.printed_colors().contains(&Color::Blue)
        && crate::card_query::catalog::bt24_029::TRAIT_EXACT_1.matches(&d)
}

/// The opponent's battle-area Digimon + Tamers (the card-type OR the AND-only `Filter` can't
/// express).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[On Play]`/`[When Digivolving]`: by placing a ≤cost-5 sea-family card from hand under this
/// Digimon (bottom), 1 opponent Digimon or Tamer can't suspend until their turn ends.
static PLACE_THEN_LOCK_SUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: le_cost5_sea_family,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let targets = opponent_digimon_or_tamers(ctx);
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(lock) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &NO_SUSPEND_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::Restrict {
                iid: lock,
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

/// `[End of Attack][OPT]`: play 1 play-cost ≤5 [TS] card from this Digimon's digivolution cards
/// free (a Digimon plays as a Digimon, a Tamer as a Tamer; an Option can't be played).
fn end_of_attack_play_under(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::AttackEnded { attacker } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if attacker != me {
        return Ok(Outcome::Nothing);
    }
    let accept = |d: LiveCard<'_>| {
        matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
            && d.is_play_cost_at_most(5)
            && crate::card_query::catalog::bt24_029::TRAIT_EXACT_1.matches(&d)
    };
    if !any_under_card(ctx, me.clone(), accept) {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_UNDER_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_cards_where_prompt(&me, accept, 1, 1, &PLAY_UNDER_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let stack_index = card.position();
        let is_tamer = ctx
            .game
            .instance(&card.host())
            .and_then(|inst| inst.under(ctx.registry, stack_index))
            .is_some_and(|d| d.printed_card_type() == CardType::Tamer);
        Ok(Outcome::Sequence(vec![if is_tamer {
            Op::PlayUnderCardAsTamer {
                card,
                payment: Payment::WithoutPaying,
            }
        } else {
            Op::PlayUnderCardAsDigimon {
                card,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            }
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[When Attacking][OPT]`: play a ≤Lv.4 blue [TS] Digimon under-card free.
fn inherited_attack_play_under(ctx: &ActivationCtx) -> RunResult {
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&iid) else {
        return Ok(Outcome::Nothing);
    };
    let eligible: Vec<usize> = inst
        .under_cards(ctx.registry)
        .filter(|(_, d)| le4_blue_ts_digimon(*d))
        .map(|(i, _)| i)
        .collect();
    if eligible.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = eligible
            .iter()
            .map(|&position| (iid.clone(), position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-029",
    name: "ホエーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            traits: &["TS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SEA_ANIMAL,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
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
                "[On Play] [When Digivolving] By placing 1 play cost 5 or lower card with the [Sea Beast] or [TS] trait or [Aqua] or [Sea Animal] in any of its traits from your hand as this Digimon's bottom digivolution card, 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【登場時】【進化時】自分の手札から、登場コスト5以下の、特徴に「水棲」を含むか特徴に「海獣型」/「TS」を持つカード1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【登場時】【進化時】從我方手牌中，將1張登場消耗值5以下、含有「水棲」特徵或擁有「海獸型」/「TS」特徵的卡片放置在此數碼寶貝的進化元下面，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【登场时】【进化时】可从我方的手牌中，将1张登场费用不高于5，且特征中包含“水栖”或拥有“海兽型”/“TS”特征的卡牌置于此数码宝贝的进化源最下方，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] You may play 1 play cost 5 or lower [TS] trait card from this Digimon's digivolution cards without paying the cost.",
                "【アタック終了時】[ターンに1回]このデジモンの進化元から、特徴に「TS」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場できる。",
                "【攻擊結束時】［每回合1次］從此數碼寶貝的進化元中，1張擁有「TS」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
                "【攻击结束时】[每回合1次]可以从此数码宝贝的进化源中，不支付费用登场1张拥有“TS”特征且登场费用不高于5的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may play 1 level 4 or lower blue Digimon card with the [TS] trait from this Digimon's digivolution cards without paying the cost.",
                "【アタック時】[ターンに1回]このデジモンの進化元から、特徴に「TS」を持つ青のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】［每回合1次］從此數碼寶貝的進化元中，1張擁有「TS」特徵藍色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】[每回合1次]可以从此数码宝贝的进化源中，不支付费用登场1张拥有“TS”特征且等级不高于Lv.4的蓝色数码宝贝卡牌。",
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
                stages: &PLACE_THEN_LOCK_SUSPEND_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_LOCK_SUSPEND_STAGES,
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_attack_play_under(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_play_under(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A cost-3 [TS] Tamer — a place-under candidate AND the end-of-attack play target.
    static TSTAM: CardDef = CardDef {
        number: "T-TST",
        name: "Tstamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static OPPTAM: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Blue Lv.4 digivolve target for the printed line (cost 3).
    static HOST4: CardDef = CardDef {
        number: "T-HOST4",
        name: "Host4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A ≤Lv.4 blue [TS] Digimon (the inherited play-from-under candidate).
    static BLUETS: CardDef = CardDef {
        number: "T-BTS",
        name: "Bluetsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place the [TS] Tamer from hand at the stack bottom; the opponent's TAMER (a
    // legal Digimon-or-Tamer target) can't suspend until their turn ends.
    #[test]
    fn on_play_places_under_and_locks_opponent_tamer() {
        let reg = Registry::new(vec![&CARD, &TSTAM, &OPPTAM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT24-029".into(), "T-TST".into()];
        g.players[1].battle.push(inst(1, &["T-OTAM"])); // the opponent's Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let whamon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT24-029"))
            .expect("Whamon in play");
        assert_eq!(
            whamon.stack_bottom().map(String::as_str),
            Some("T-TST"),
            "the hand card became the BOTTOM digivolution card"
        );
        assert!(
            crate::state::restriction_active(c, &reg, 1, Restriction::Suspend),
            "the opponent's Tamer can't suspend"
        );
    }

    // [End of Attack][OPT]: after Whamon's attack, the buried cost-3 [TS] TAMER is played out
    // free as a Tamer instance.
    #[test]
    fn end_of_attack_plays_ts_tamer_from_under() {
        let reg = Registry::new(vec![&CARD, &TSTAM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TST", "BT24-029"])); // Tamer buried under Whamon
        g.players[1].security = vec!["T-FILL".into()]; // DP 1000 < 7000: Whamon survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-TST")),
            "the buried [TS] Tamer entered the field as a Tamer"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "the under-card left Whamon's stack"
        );
        assert_eq!(c.memory, 5, "the play was free");
    }

    // §15-7-4/-5: with no opponent Digimon/Tamer the gate is still offered; answering yes really
    // places the hand card under this Digimon and the suspend lock is simply skipped.
    #[test]
    fn the_place_gate_is_offered_without_targets() {
        let reg = Registry::new(vec![&CARD, &TSTAM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT24-029".into(), "T-TST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PLACE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLACE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to lock");
        let c = e.committed();
        let wham = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT24-029"))
            .expect("Whamon in play");
        assert_eq!(
            wham.stack_bottom().map(String::as_str),
            Some("T-TST"),
            "the cost was really paid — the hand card became the bottom digivolution card"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-TST"),
            "…and left the hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Whamon places the hand [TS] Tamer at the stack bottom and locks the opponent's Tamer.
    #[test]
    fn when_digivolving_places_under_and_locks_opponent_tamer() {
        let reg = Registry::new(vec![&CARD, &HOST4, &TSTAM, &OPPTAM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST4"]));
        g.players[0].hand = vec!["BT24-029".into(), "T-TST".into()];
        g.players[1].battle.push(inst(2, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let whamon = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Whamon in play");
        assert_eq!(
            whamon.stack_bottom().map(String::as_str),
            Some("T-TST"),
            "the hand card became the BOTTOM digivolution card"
        );
        assert!(
            crate::state::restriction_active(c, &reg, 2, Restriction::Suspend),
            "the opponent's Tamer can't suspend"
        );
    }

    // Box coverage: inherited [When Attacking][OPT] (effect[3]) — attacking plays the
    // buried ≤Lv.4 blue [TS] Digimon out for free.
    #[test]
    fn inherited_plays_under_ts_digimon_when_attacking() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUETS, &TOP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Stack bottom→top: the blue [TS] card, Whamon (the inherited carrier), the top.
        g.players[0]
            .battle
            .push(inst(1, &["T-BTS", "BT24-029", "T-TOP"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-BTS")),
            "the buried blue [TS] Digimon was played out for free"
        );
        assert_eq!(c.memory, 5, "the play was free");
    }
}
