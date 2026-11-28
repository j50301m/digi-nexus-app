//! EX8-060 Myotismon（ヴァンデモン） — Digimon / Purple / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus /
//!   [Undead]/[NSo].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[NSo] trait: Cost 3.
//! [Effect]
//!   [When Attacking] You may play 1 [NSo] trait Digimon card with a play cost of 3 or less from your
//!     trash without paying the cost.
//!   [Your Turn] [Once Per Turn] When your Digimon are played or digivolve, if any of them have the
//!     [NSo] trait, 2 of your Digimon may DNA digivolve into a Digimon card with the [NSo] trait in the
//!     hand. Then, that DNA digivolved Digimon may attack.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] By deleting 1 of your other Digimon, this Digimon unsuspends.
//! [Security] (none)
//! Q&A:
//!   Q3941 — the [Your Turn] effect triggers when this card ITSELF is played.
//!   Q3942 — it triggers when a card digivolves INTO this card itself.
//!   Q3943 — if this card attacks and uses its [When Attacking] to play an [NSo] Digimon, then uses its
//!           [Your Turn] to DNA digivolve, that Digimon CAN'T attack: a new attack can't be declared
//!           during an attack. (The DNA digivolve still resolves; only its follow-up attack is skipped.)
//!   Q3944 — the DNA result's [When Digivolving] and [When Attacking] trigger simultaneously → the
//!           player chooses the order.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_060::SAC_PICK;

use crate::decision::prompt::catalog::ex8_060::SAC_GATE;

use crate::decision::prompt::catalog::ex8_060::TRASH_PLAY_GATE;

use crate::decision::prompt::catalog::ex8_060::DNA_GATE;
use crate::decision::prompt::catalog::ex8_060::DNA_SET_PROMPT;
/// A trash card that is an [NSo] Digimon with printed play cost ≤ 3.
fn low_nso_trash_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_play_cost_at_most(3)
        && crate::card_query::catalog::ex8_060::TRAIT_EXACT_1.matches(&d)
}

/// `[When Attacking]`: you may play 1 [NSo] Digimon (play cost ≤3) from your trash for free. Only when
/// the carrier is the declared attacker.
fn when_attacking_play_from_trash(ctx: &ActivationCtx) -> RunResult {
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid) {
        return Ok(Outcome::Nothing); // the carrier of this box is the attacker
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], low_nso_trash_digimon, &TRASH_PLAY_GATE)
}

/// Whether the just-played/digivolved instance `subject` (this controller's) has the [NSo] trait on its
/// current top — the "if any of them have the [NSo] trait" gate.
fn subject_is_nso(ctx: &Ctx, subject: Iid) -> bool {
    crate::find_instance(ctx.game, &subject).map(|(p, _)| p) == Some(ctx.controller)
        && top_card_def(ctx.game, ctx.registry, subject)
            .is_some_and(|d| crate::card_query::catalog::ex8_060::TRAIT_EXACT_1.matches(&d))
}

/// `[Your Turn][Once Per Turn]` (`When::WhenPlayedOrYouDigivolve`): mirror of EX8-027 but [NSo]-trait —
/// 2 of your Digimon may DNA digivolve into an [NSo] hand card, then that Digimon may attack.
fn played_or_digivolve_dna_then_attack(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !your_played_or_digivolved(ctx)
        .into_iter()
        .any(|iid| subject_is_nso(ctx, iid))
    {
        return Ok(Outcome::Nothing);
    }
    let yours = ctx.all_digimons(Filter::your_digimon());
    if yours.len() < 2 {
        return Ok(Outcome::Nothing);
    }
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && !d.dna().is_empty()
                    && crate::card_query::catalog::ex8_060::TRAIT_EXACT_1.matches(&d)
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
        Ok(Outcome::then_sequence(
            vec![Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            }],
            |ctx, applied| {
                // The fusion result is the instance the DNA digivolution reported; a re-validation
                // that no longer matches reports none, and there is nothing to attack with.
                let Some(result) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing);
                };
                // "Then, that DNA digivolved Digimon may attack." Q3943: a new attack can't be declared
                // DURING an attack, so this half is skipped mid-attack (the DNA digivolve itself still
                // resolves — only the follow-up attack is suppressed).
                if ctx.game.current_attack().is_some() {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                    attacker: result,
                    scope: OptionalAttackScope::Any,
                    end_of_turn: false,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[When Attacking][OPT]`: by deleting 1 of your OTHER Digimon, this Digimon unsuspends.
const INHERITED_DELETE_TO_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SAC_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Event::Attacking { iid, .. } = ctx.event.clone() else {
                return Vec::new();
            };
            if ctx.self_iid.clone() != Some(iid.clone()) {
                return Vec::new(); // the carrier is the attacker
            }
            // "by deleting 1 of your other Digimon" — payable only when there IS another friendly Digimon.
            let others = ctx.all_digimons(Filter::your_digimon().exclude(Some(iid.clone())));
            if others.is_empty() {
                return Vec::new();
            }
            ctx.all_digimons(Filter::your_digimon().exclude(Some(iid)))
        },
        prompt: &SAC_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Event::Attacking { iid, .. } = ctx.event.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX8-060",
    name: "ヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // printed Purple Lv.4: Cost 3 (single colour, one line).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[NSo] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["NSo"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::NSO],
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
                "[When Attacking] [Once Per Turn] By deleting 1 of your other Digimon, this Digimon unsuspends.",
                "【アタック時】[ターンに1回]他の自分のデジモン1体を消滅させることで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］消滅我方1隻其他的數碼寶貝，並將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]可消灭我方的另1只数码宝贝，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 [NSo] trait Digimon card with a play cost of 3 or less from your trash without paying the cost.",
                "【アタック時】自分のトラッシュから、特徴に「NSo」を持つ登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】從我方廢卡區中，1張擁有「NSo」特徵登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】可以从我方的废弃区中，不支付费用登场1张拥有“NSo”特征且登场费用不高于3的数码宝贝卡牌。",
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
                "[Your Turn] [Once Per Turn] When your Digimon are played or digivolve, if any of them have the [NSo] trait, 2 of your Digimon may DNA digivolve into a Digimon card with the [NSo] trait in the hand. Then, that DNA digivolved Digimon may attack.",
                "【自分のターン】[ターンに1回]自分のデジモンが登場/進化したとき、そのデジモンが特徴に「NSo」を持つなら、自分のデジモン2体で手札の特徴に「NSo」を持つデジモンカードにジョグレス進化できる。その後、ジョグレス進化したそのデジモンでアタックできる。",
                "【我方回合】［每回合1次］我方數碼寶貝登場/進化時，若該數碼寶貝擁有「NSo」特徵，可將我方2隻數碼寶貝合體進化成手牌中擁有「NSo」特徵的數碼寶貝卡。之後，可使用合體進化的該數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的数码宝贝登场/进化时，若该数码宝贝拥有“NSo”特征，则可以将我方2只数码宝贝合步进化成手牌中拥有“NSo”特征的数码宝贝卡牌。此后，可以用合步进化成的该数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_play_from_trash(ctx),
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
        // inherited [When Attacking][OPT] delete-1-other → unsuspend self.
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_DELETE_TO_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.4 [NSo] base to digivolve Myotismon from.
    static P4NSO: CardDef = CardDef {
        number: "T-P4NSO",
        name: "Purple4nsomon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // An [NSo] Digimon in the trash, play cost 3 (≤3 → eligible for the [When Attacking] play).
    static NSO3: CardDef = CardDef {
        number: "T-NSO3",
        name: "Nso3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // An [NSo] Digimon in the trash, play cost 4 (>3 → NOT eligible for the [When Attacking] play).
    static NSO4: CardDef = CardDef {
        number: "T-NSO4",
        name: "Nso4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // Two DNA materials (purple Lv.4 [NSo] + yellow Lv.4) and a DNA-capable [NSo] Lv.5 hand card.
    static SRC_PURPLE: CardDef = CardDef {
        number: "T-SRCP",
        name: "Srcpurplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    static SRC_YELLOW: CardDef = CardDef {
        number: "T-SRCY",
        name: "Srcyellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DNA_NSO: CardDef = CardDef {
        number: "T-DNANSO",
        name: "Dnansomon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::NSO],
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // A Lv.6 host so Myotismon's inherited box is live (buried).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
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

    // [When Attacking]: play a play-cost-≤3 [NSo] Digimon from the trash free; the cost-4 [NSo] card is
    // NOT eligible (revert-proof for the play-cost≤3 filter).
    #[test]
    fn when_attacking_plays_le3_nso_from_trash() {
        let reg = Registry::new(vec![&CARD, &P4NSO, &NSO3, &NSO4, &FILL]);
        let mut g = base_game();
        // Myotismon on the field (iid 1) over its [NSo] base — the attacker.
        g.players[0]
            .battle
            .push(inst(1, &["T-P4NSO", "EX8-060"], false));
        g.players[0].trash = vec!["T-NSO4".into(), "T-NSO3".into()]; // cost-4 (index 0), cost-3 (index 1)
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Only T-NSO3 (cost 3) is offered; T-NSO4 (cost 4) is filtered out.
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
                .any(|i| i.stack() == vec!["T-NSO3".to_string()]),
            "the cost-3 [NSo] trash card was played as a new Digimon"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-NSO4"),
            "the cost-4 [NSo] trash card was NOT played (play cost > 3)"
        );
    }

    // [Your Turn]: a played [NSo] Digimon (Myotismon itself, Q3941) offers the DNA-into-hand box.
    #[test]
    fn played_nso_offers_dna_then_attack() {
        let reg = Registry::new(vec![
            &CARD,
            &P4NSO,
            &SRC_PURPLE,
            &SRC_YELLOW,
            &DNA_NSO,
            &FILL,
        ]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-P4NSO", "EX8-060"], false)); // Myotismon present
        g.players[0].battle.push(inst(2, &["T-SRCP"], false)); // purple Lv.4 [NSo]
        g.players[0].battle.push(inst(3, &["T-SRCY"], false)); // yellow Lv.4
        g.players[0].hand = vec!["T-DNANSO".into(), "T-SRCP".into()]; // DNA target + a [NSo] Lv.4 to play
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        // Hard-play the [NSo] Lv.4 (hand_idx 1) → fires the [Your Turn] box on an [NSo] subject.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 1 });
        let mut guard = 0;
        let mut yes_no = 0;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e) {
                yes_no += 1;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yes_no += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The one DNA window: the [NSo] hand target + the two materials (iid 2 purple
                // Lv.4 [NSo] + iid 3 yellow Lv.4) that satisfy T-DNANSO's DnaReq — NOT
                // Myotismon (iid 1, which would leave the DnaReq unmatched → no DNA merge).
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-DNANSO",
                    &["T-SRCP", "T-SRCY"],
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
        let dna_result = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNANSO"));
        assert!(
            dna_result.is_some_and(|i| i.stack().iter().any(|s| s == "T-SRCP")
                && i.stack().iter().any(|s| s == "T-SRCY")),
            "T-DNANSO is on top of a merged 2-source DNA stack"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the accepted DNA-result attack crosses the 3 − 4 memory boundary"
        );
    }

    #[test]
    fn dna_during_an_attack_does_not_offer_another_attack() {
        let reg = Registry::new(vec![
            &CARD,
            &P4NSO,
            &NSO3,
            &SRC_PURPLE,
            &SRC_YELLOW,
            &DNA_NSO,
            &FILL,
        ]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-P4NSO", "EX8-060"], false));
        g.players[0].battle.push(inst(2, &["T-SRCP"], false));
        g.players[0].battle.push(inst(3, &["T-SRCY"], false));
        g.players[0].trash = vec!["T-NSO3".into()];
        g.players[0].hand = vec!["T-DNANSO".into()];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_attack_offer = false;
        for _ in 0..50 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-DNANSO",
                    &["T-SRCP", "T-SRCY"],
                )),
                DecisionKind::ChooseMode { .. } => {
                    saw_attack_offer = true;
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_attack_offer,
            "the DNA result did not begin a nested attack"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| { i.stack_top().map(String::as_str) == Some("T-DNANSO") })
        );
    }

    // Inherited [When Attacking][OPT]: by deleting 1 of your OTHER Digimon, this unsuspends. Revert-proof:
    // declining the sac gate leaves the attacker suspended and deletes nothing.
    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSO],
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting 1 of your other Digimon" cost was
    // not executed ⇒ this Digimon is NOT unsuspended.
    #[test]
    fn an_evaded_sacrifice_withholds_the_unsuspend() {
        let reg = Registry::new(vec![&CARD, &HOST, &EVADER, &FILL]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["EX8-060", "T-HOST"], false));
        g.players[0].battle.push(inst(2, &["T-EVA"], false));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(guard < 40, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "§15-7-2: the cost was not executed ⇒ the attacker stays suspended"
        );
    }

    #[test]
    fn inherited_delete_other_to_unsuspend() {
        let reg = Registry::new(vec![&CARD, &HOST, &P4NSO, &FILL]);
        let mut g = base_game();
        g.next_iid = 30;
        // Myotismon (iid 1) BURIED under a Lv.6 host so its inherited box is live; the carrier attacks.
        g.players[0]
            .battle
            .push(inst(1, &["EX8-060", "T-HOST"], false));
        // A second friendly Digimon (iid 2) — the delete cost's victim.
        g.players[0].battle.push(inst(2, &["T-P4NSO"], false));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the sac gate
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.first().copied().unwrap_or(0)]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        // The other Digimon (iid 2) was deleted (the cost).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other friendly Digimon was deleted as the cost"
        );
        // The attacker (iid 1) ends unsuspended (it re-unsuspended after the attack suspended it).
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the attacker unsuspended via its inherited box"
        );
    }

    // A DNA the breeding lock (BT13-007) refuses reports no instance: "that DNA digivolved Digimon"
    // is nobody, so no attack is offered and the player's security is untouched.
    #[test]
    fn a_dna_that_did_not_happen_offers_no_attack() {
        let reg = Registry::new(vec![
            &CARD,
            &P4NSO,
            &SRC_PURPLE,
            &SRC_YELLOW,
            &DNA_NSO,
            &FILL,
            &crate::cards::card_bt13_007::CARD,
        ]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-P4NSO", "EX8-060"], false));
        g.players[0].battle.push(inst(2, &["T-SRCP"], false));
        g.players[0].battle.push(inst(3, &["T-SRCY"], false));
        g.players[0].breeding.push(inst(20, &["BT13-007"], false)); // "[Your Turn] All of your Digimon can't digivolve."
        g.players[0].hand = vec!["T-DNANSO".into(), "T-SRCP".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 1 });
        let mut yes_no = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                yes_no += 1;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yes_no += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-DNANSO",
                    &["T-SRCP", "T-SRCY"],
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DNANSO")),
            "the lock refused the DNA digivolution"
        );
        assert_eq!(
            yes_no, 0,
            "no DNA or attack offer while digivolution is locked"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "nobody attacked the player's security"
        );
    }
}
