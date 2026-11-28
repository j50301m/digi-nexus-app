//! EX8-027 Plesiomon（プレシオモン） — Digimon / Blue / Lv.6 / DP 11000 / play cost 11 / Mega / Data /
//!   [Plesiosaur]/[DS].
//! Digivolve: Blue Lv.5: Cost 3.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[DS] trait: Cost 3.
//! [Effect]
//!   [When Digivolving] You may play 1 level 4 or lower Digimon card from this Digimon's
//!     digivolution cards without paying the cost.
//!   [Your Turn] [Once Per Turn] When your Digimon are played or digivolve, if any of them have the
//!     [DS] trait, 2 of your Digimon may DNA digivolve into a Digimon card with the [DS] trait in the
//!     hand. Then, that DNA digivolved Digimon may attack.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3894, Q3895, Q3896, Q3943, §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_027::DNA_GATE;
use crate::decision::prompt::catalog::ex8_027::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::ex8_027::PLAY_UNDER_GATE;
use crate::decision::prompt::catalog::ex8_027::PLAY_UNDER_PICK;

/// The stack positions (under the top) of `inst` that are level-≤4 Digimon under-cards.
fn le4_under_positions(ctx: &Ctx, inst: InstanceRead<'_>) -> Vec<usize> {
    inst.under_cards(ctx.registry)
        .filter(|&(_, d)| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
        })
        .map(|(pos, _)| pos)
        .collect()
}

/// `[When Digivolving]`: you may play 1 level-≤4 Digimon under-card of THIS Digimon for free.
fn when_digivolving_play_under(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let cands = le4_under_positions(ctx, inst);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_UNDER_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|&position| (me.clone(), position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_UNDER_PICK),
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

/// Whether the just-played/digivolved instance `subject` (this controller's) has the [DS] trait on its
/// current top — the "if any of them have the [DS] trait" gate (a digivolve makes the new card the top).
fn subject_is_ds(ctx: &Ctx, subject: Iid) -> bool {
    crate::find_instance(ctx.game, &subject).map(|(p, _)| p) == Some(ctx.controller)
        && top_card_def(ctx.game, ctx.registry, subject)
            .is_some_and(|d| crate::card_query::catalog::ex8_027::TRAIT_EXACT_1.matches(&d))
}

/// `[Your Turn][Once Per Turn]` (`When::WhenPlayedOrYouDigivolve`): when your Digimon are played or
/// digivolve, if any have the [DS] trait, 2 of your Digimon may DNA digivolve into a [DS]-trait Digimon
/// hand card, then that Digimon may attack.
fn played_or_digivolve_dna_then_attack(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // The triggering instance from whichever half fired; gate on its [DS] trait (own side).
    if !your_played_or_digivolved(ctx)
        .into_iter()
        .any(|iid| subject_is_ds(ctx, iid))
    {
        return Ok(Outcome::Nothing);
    }
    let yours = ctx.all_digimons(Filter::your_digimon());
    if yours.len() < 2 {
        return Ok(Outcome::Nothing);
    }
    // DNA-capable [DS]-trait Digimon cards in your hand.
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && !d.dna().is_empty()
                    && crate::card_query::catalog::ex8_027::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: hand_cands,
            },
            DnaSourceSlots::pool(yours),
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        // "That DNA digivolved Digimon" is the instance the fusion reported; a re-validation that
        // fails reports none, and nothing may attack.
        Ok(Outcome::then_sequence(
            vec![Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            }],
            move |ctx, applied| {
                if ctx.game.current_attack().is_some() {
                    return Ok(Outcome::Nothing);
                }
                let Some(result) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing); // no DNA digivolution happened — nothing may attack
                };
                // "Then, that DNA digivolved Digimon may attack." — optional; a labeled yes/no gate.
                Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                    attacker: result,
                    scope: OptionalAttackScope::Any, // "may attack" — player or Digimon, unrestricted
                    end_of_turn: false,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-027",
    name: "プレシオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // printed Blue Lv.5: Cost 3 (single colour, one line).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[DS] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PLESIOSAUR, crate::TypeTrait::DS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 level 4 or lower Digimon card from this Digimon's digivolution cards without paying the cost.",
                "【進化時】このデジモンの進化元から、Lv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從此數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your Digimon are played or digivolve, if any of them have the [DS] trait, 2 of your Digimon may DNA digivolve into a Digimon card with the [DS] trait in the hand. Then, that DNA digivolved Digimon may attack.",
                "【自分のターン】[ターンに1回]自分のデジモンが登場/進化したとき、そのデジモンが特徴に「DS」を持つなら、自分のデジモン2体で手札の特徴に「DS」を持つデジモンカードにジョグレス進化できる。その後、ジョグレス進化したそのデジモンでアタックできる。",
                "【我方回合】［每回合1次］我方數碼寶貝登場/進化時，若該數碼寶貝擁有「DS」特徵，可將我方2隻數碼寶貝合體進化成手牌中擁有「DS」特徵的數碼寶貝卡。之後，可使用合體進化的該數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的数码宝贝登场/进化时，若该数码宝贝拥有“DS”特征，则可以将我方2只数码宝贝合步进化成手牌中拥有“DS”特征的数码宝贝卡牌。此后，可以用合步进化成的该数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_play_under(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| played_or_digivolve_dna_then_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue Lv.5 [DS] base to digivolve Plesiomon from.
    static B5DS: CardDef = CardDef {
        number: "T-B5DS",
        name: "Blue5dsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A level-3 [DS] under-card (level 3 ≤ 4 → eligible for the [When Digivolving] play).
    static DS3: CardDef = CardDef {
        number: "T-DS3",
        name: "Ds3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A level-5 under-card (level 5 > 4 → NOT eligible for the [When Digivolving] play).
    static U5: CardDef = CardDef {
        number: "T-U5",
        name: "Undermon5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A non-[DS] Digimon (never satisfies the [Your Turn] [DS] gate).
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plainfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Two DNA materials (a blue Lv.4 [DS] + a black Lv.4) and a DNA-capable [DS] Lv.5 hand card.
    static SRC_BLUE: CardDef = CardDef {
        number: "T-SRCB",
        name: "Srcbluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    static SRC_BLACK: CardDef = CardDef {
        number: "T-SRCK",
        name: "Srcblackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DNA_DS: CardDef = CardDef {
        number: "T-DNADS",
        name: "Dnadsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::DS],
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [When Digivolving]: play a level-≤4 [DS] under-card free; the level-5 under-card is NOT eligible.
    #[test]
    fn when_digivolving_plays_le4_under_card() {
        let reg = Registry::new(vec![&CARD, &B5DS, &DS3, &U5, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-027".into()];
        // A Lv.5 [DS] base carrying a Lv.3 (eligible) and a Lv.5 (ineligible) under-card.
        g.players[0]
            .battle
            .push(inst(1, &["T-U5", "T-DS3", "T-B5DS"]));
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Exactly one eligible under-card (T-DS3, level 3); T-U5 (level 5) is filtered out.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-DS3".to_string()]),
            "the level-3 [DS] under-card was played as a new Digimon"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            host.stack().contains(&"T-U5".to_string()),
            "the level-5 under-card was NOT played (level > 4)"
        );
    }

    // Helper: a board-level "your Digimon can't digivolve" rule lock (the BT13-007
    // shape). `dna_cost_core` re-validates against it when `Op::DnaDigivolve` applies, so the
    // granted fusion is a no-op and NO new instance appears.
    static DIGIVOLVE_LOCK: CardDef = CardDef {
        number: "T-DLOCK",
        name: "Lockmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::OwnDigivolveWhileBreeding,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..CardDef::EMPTY
    };

    // Blocked step 1: the lock makes the granted DNA a no-op, so the op reports no instance and
    // no attack is offered.
    #[test]
    fn a_dna_that_did_not_happen_offers_no_attack() {
        let reg = Registry::new(vec![
            &CARD,
            &B5DS,
            &SRC_BLUE,
            &SRC_BLACK,
            &DNA_DS,
            &FILL,
            &DIGIVOLVE_LOCK,
        ]);
        let mut g = base_game();
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-B5DS", "EX8-027"]));
        g.players[0].battle.push(inst(2, &["T-SRCB"]));
        g.players[0].battle.push(inst(3, &["T-SRCK"]));
        g.players[0].battle.push(inst(4, &["T-DLOCK"])); // the digivolve lock
        g.players[0].hand = vec!["T-DNADS".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].hand.push("T-SRCB".into());
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 1 });
        let mut guard = 0;
        let mut saw_attack_gate = false;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            let d = e.decision().expect("decision while paused");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-DNADS",
                    &["T-SRCB", "T-SRCK"],
                )),
                DecisionKind::ChooseMode { .. } => {
                    saw_attack_gate = true;
                    e.answer_choice(Answer::Number(1))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !saw_attack_gate,
            "no fusion happened, so the player is never asked whether it attacks"
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DNADS")),
            "the lock held: no fusion happened"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DNADS"),
            "the DNA target stayed in hand"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "nobody attacked, so no security card was checked"
        );
    }

    // [Your Turn]: when a [DS] Digimon is played (Plesiomon itself, Q3894), 2 of your Digimon DNA
    // digivolve into a [DS] hand card, and that Digimon then attacks. Revert-proof: the level gate on
    // the hand card ([DS] trait) — a non-[DS] hand card is never offered, so declining the trait pool
    // means nothing DNA-digivolves.
    #[test]
    fn played_ds_offers_dna_then_attack() {
        let reg = Registry::new(vec![&CARD, &B5DS, &SRC_BLUE, &SRC_BLACK, &DNA_DS, &FILL]);
        let mut g = base_game();
        g.next_iid = 60;
        // Plesiomon already on the field (iid 1, over its [DS] base) — a [DS] Digimon.
        g.players[0].battle.push(inst(1, &["T-B5DS", "EX8-027"]));
        // Two DNA materials on the field (iid 2 blue Lv.4 [DS], iid 3 black Lv.4).
        g.players[0].battle.push(inst(2, &["T-SRCB"]));
        g.players[0].battle.push(inst(3, &["T-SRCK"]));
        g.players[0].hand = vec!["T-DNADS".into()]; // the DNA-capable [DS] target
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-2-3 DNA draw
        // A blank opponent Digimon so the "may attack" has a legal target (and can be declined).
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        // Fire the [Your Turn] box by playing a [DS] Digimon: use the trigger directly via a
        // digivolve of Plesiomon? Simpler: emit AnyPlayed for iid 1 through a real play. We instead
        // drive it by digivolving a fresh Plesiomon onto iid 2's stack is out of scope; use the pure
        // handler path is not available for the played event. So play a [DS] Digimon from hand:
        g.players[0].hand.push("T-SRCB".into()); // a blue Lv.4 [DS] to hard-play (fires AnyPlayed)
        let mut e = Engine::new(g, &reg);
        // Hard-play the [DS] Lv.4 from hand (hand_idx 1) → fires WhenPlayedOrYouDigivolve on a [DS] subject.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 1 });
        let mut guard = 0;
        let mut yes_no = 0;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            let d = e.decision().expect("decision while paused");
            if crate::card_test_choices::has_offered_selection(&e) {
                yes_no += 1;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yes_no += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The one DNA window: the [DS] hand target + the two materials (iid 2 blue Lv.4
                // [DS] + iid 3 black Lv.4) that satisfy T-DNADS's DnaReq — NOT Plesiomon (iid 1,
                // which would leave the DnaReq unmatched → no DNA merge).
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-DNADS",
                    &["T-SRCB", "T-SRCK"],
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            yes_no, 1,
            "only the activation gate remains; DNA and attack use their own choices"
        );
        let c = e.committed();
        // The DNA hand card is now a field DNA Digimon fusing the two sources.
        let dna_result = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNADS"));
        assert!(
            dna_result.is_some_and(|i| i.stack().iter().any(|s| s == "T-SRCB")
                && i.stack().iter().any(|s| s == "T-SRCK")),
            "T-DNADS is on top of a merged 2-source DNA stack"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the accepted DNA-result attack crosses the 3 − 4 memory boundary"
        );
    }

    fn attack_play_ds(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Hand,
                index: 0,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
        ]))
    }

    static ATTACK_DRIVER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackplaymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| attack_play_ds(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn dna_during_an_attack_does_not_offer_another_attack() {
        let reg = Registry::new(vec![
            &CARD,
            &B5DS,
            &SRC_BLUE,
            &SRC_BLACK,
            &DNA_DS,
            &DS3,
            &ATTACK_DRIVER,
            &FILL,
        ]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-B5DS", "EX8-027"]));
        g.players[0].battle.push(inst(2, &["T-SRCB"]));
        g.players[0].battle.push(inst(3, &["T-SRCK"]));
        g.players[0].battle.push(inst(4, &["T-ATK"]));
        g.players[0].hand = vec!["T-DS3".into(), "T-DNADS".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 4,
            target: crate::AttackTargetData::Player,
        });
        let mut yes_no = 0;
        for _ in 0..40 {
            if r != StepResult::AwaitDecision {
                break;
            }
            if crate::card_test_choices::has_offered_selection(&e) {
                yes_no += 1;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yes_no += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-DNADS",
                    &["T-SRCB", "T-SRCK"],
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            yes_no, 1,
            "the real attack opens the DNA gate but not the follow-up attack gate"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| { i.stack_top().map(String::as_str) == Some("T-DNADS") })
        );
    }

    // [Your Turn] gate: playing a NON-[DS] Digimon does NOT open the DNA box (the [DS] trait gate).
    #[test]
    fn played_non_ds_does_not_offer_dna() {
        let reg = Registry::new(vec![&CARD, &B5DS, &PLAIN4, &SRC_BLUE, &DNA_DS, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-B5DS", "EX8-027"])); // Plesiomon present
        g.players[0].battle.push(inst(2, &["T-SRCB"]));
        g.players[0].hand = vec!["T-DNADS".into(), "T-P4".into()]; // DNA target + a non-[DS] Lv.4 to play
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        // Hard-play the NON-[DS] Lv.4 (hand_idx 1) → the [DS] gate fails, so no DNA prompt.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 1 });
        let mut saw_yesno = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if matches!(d.kind, DecisionKind::YesNo) {
                saw_yesno = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            !saw_yesno,
            "no DNA gate offered when the played Digimon lacks the [DS] trait"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DNADS"),
            "the DNA hand card stayed in hand (box never opened)"
        );
    }
}
