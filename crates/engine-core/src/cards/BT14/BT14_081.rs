//! BT14-081 Fenriloogamon（フェンリルガモン） — Digimon / Purple / Lv.6 / DP 12000 / play 12 / Mega / Virus.
//!   digivolve Purple 4 from Lv.5 · Traits: Dark Animal / X Antibody / SoC.
//! [Effect] [When Digivolving] You may play 1 level 4 or lower card with the [Dark Animal] or [SoC]
//!   trait from your trash without paying the cost. If [Eiji Nagasumi] is in this Digimon's
//!   digivolution cards, add 2 to the number of cards this effect may play.
//!   [When Attacking][Once Per Turn] By deleting 1 of your opponent's level 3 or lower Digimon,
//!   unsuspend this Digimon. For each of your Digimon, add 1 to the level this effect may choose.
//!   [Your Turn] The turn end condition is the opponent having 3 or more memory.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2449-54 — the [Your Turn] turn-end override raises the §6-1-4 handover threshold to "opp ≥3
//!   memory" (Q2449) on YOUR turn only (Q2450); an [End of Your Turn] effect that pulls memory back to
//!   opp-side 1-2 continues your turn (Q2451); it does NOT relax the §16-16 ≥1 attack window (Q2452);
//!   Q2453 the [When Digivolving] play is "you may play" WITHOUT "up to" → play 0 OR as many as
//!   possible (up to the count); Q2454 declaring "pass" still moves memory to opp-side 3.
//!
//! - effect[0] `[When Digivolving]`: play `n` Lv ≤ 4 [Dark Animal]/[SoC] cards from trash free, where
//!   `n = 1` (+2 → 3 if [Eiji Nagasumi] is among this Digimon's digivolution cards). Q2453: not "up to"
//!   — a gated yes/no, then play exactly `min(n, eligible)` (as many as possible).
//!
//! - effect[1] `[When Attacking][Once Per Turn]`: §15-7 "by deleting 1 opponent Lv ≤ cap Digimon" →
//!   unsuspend this Digimon, where `cap = 3 + (number of your Digimon)`.

use crate::card_query::catalog::bt14_081 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_081::ATK_GATE;
use crate::decision::prompt::catalog::bt14_081::ATK_PICK;
use crate::decision::prompt::catalog::bt14_081::PLAY_GATE;
use crate::decision::prompt::catalog::bt14_081::PLAY_PICK;

/// "a card with the [Dark Animal] or [SoC] trait".
fn dark_animal_or_soc(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt14_081::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt14_081::TRAIT_EXACT_2.matches(&d)
}

/// Whether [Eiji Nagasumi] is among `self_iid`'s digivolution cards (whole stack below the top).
fn eiji_in_digivolution_cards<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    self_iid: Iid,
) -> bool {
    let registry = registry.read_registry();

    let Some(inst) = game.instance(&self_iid) else {
        return false;
    };
    inst.under_cards(registry)
        .map(|(_, d)| d)
        .any(|d| query::NAME_EXACT_1.matches(&d))
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // n = 1, +2 if [Eiji Nagasumi] is among this Digimon's digivolution cards.
    let n = if eiji_in_digivolution_cards(ctx.game, ctx.registry, me) {
        3
    } else {
        1
    };
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| dark_animal_or_soc(d) && d.printed_level().matches(|lv| lv <= 4))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        // Q2453: NOT "up to" → play AS MANY AS POSSIBLE: min(n, eligible). Force exactly `k` (min==max).
        let k = (n as usize).min(cands.len()) as u8;
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let chosen = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, k, k, &PLAY_PICK),
        )?;
        // Map chosen pool positions back to trash indices. Play them by DESCENDING index so each
        // `PlayCardFromZone` removal doesn't shift the indices of the not-yet-played picks.
        let mut indices: Vec<usize> = chosen
            .into_iter()
            .filter_map(|j| cands.get(j).map(|(i, _)| *i))
            .collect();
        indices.sort_unstable();
        indices.dedup();
        indices.reverse();
        let ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
            sources: indices
                .into_iter()
                .map(|index| PlaySource::Zone {
                    player: p,
                    zone: Zone::Trash,
                    index,
                })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops();
        Ok(Outcome::Sequence(ops))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.self_iid.clone().is_none() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATK_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let own = ctx.all_digimons(Filter::your_digimon()).len();
                let cap = 3u8.saturating_add(own as u8);
                ctx.all_digimons(Filter::opponent_digimon().max_level(cap))
            },
            prompt: &ATK_PICK,
            read: None,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT14-081",
    name: "フェンリルガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] You may play 1 level 4 or lower card with the [Dark Animal] or [SoC] trait from your trash without paying the cost. If [Eiji Nagasumi] is in this Digimon's digivolution cards, add 2 to the number of cards this effect may play.",
                "【進化時】自分のトラッシュから、特徴に「魔獣型」/「SoC」を持つLv.4以下のカード1枚をコストを支払わずに登場できる。このデジモンの進化元に「永住瑛士」があるなら、この効果で登場できる枚数+2。",
                "【進化時】從我方廢卡區中，1張擁有「魔獸型」/「SoC」特徵Lv.4以下的卡片不需耗費消耗值即可登場。若此數碼寶貝的進化元中有「永住瑛士」，使用此效果可以登場的張數+2。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张拥有“魔兽型”/“SoC”特征且等级不高于Lv.4的卡牌。若此数码宝贝的进化源中存在“永住瑛士”，则通过此效果可以登场的张数+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] By deleting 1 of your opponent's level 3 or lower Digimon, unsuspend this Digimon. For each of your Digimon, add 1 to the level this effect may choose.",
                "【アタック時】［ターンに1回］Lv.3以下の相手のデジモン1体を消滅させることで、このデジモンをアクティブにする。自分のデジモン1体ごとに、この効果で選べるLv.+1。",
                "【攻擊時】［每回合1次］消滅對方1隻Lv.3以下的數碼寶貝並將此數碼寶貝置為活動狀態。我方每有1隻數碼寶貝，使用此效果可以選擇的Lv.+1。",
                "【攻击时】[每回合1次]可消灭对方1只等级不高于Lv.3的数码宝贝，并将此数码宝贝转换为活跃状态。我方的场上每存在1只数码宝贝，通过此效果可以选择的Lv.+1。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        lock: RuleLock::TurnEndConditionOppMemory3,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "ソルガルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static EIJI: CardDef = CardDef {
        number: "BT14-087",
        name: "永住瑛士",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DA3: CardDef = CardDef {
        number: "T-DA3",
        name: "ルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_suspended(suspended)
            .with_entered_turn(1)
    }

    // [When Digivolving] with Eiji in dvc: play UP TO 3 Lv≤4 [Dark Animal] cards from trash (Q2453).
    #[test]
    fn digivolving_eiji_plays_three() {
        let reg = Registry::new(vec![&CARD, &SRC5, &EIJI, &DA3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT14-087", "T-SRC5"], false)); // Eiji under the source
        g.players[0].hand = vec!["BT14-081".into()];
        g.players[0].deck = vec!["T-SRC5".into(); 3];
        g.players[0].trash = vec!["T-DA3".into(), "T-DA3".into(), "T-DA3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    // forced exactly `min` (== max): pick the first `min` candidates.
                    let pick: Vec<usize> = (0..(min as usize)).collect();
                    e.answer_choice(Answer::Indices(pick))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("T-DA3"))
            .count();
        assert_eq!(
            played, 3,
            "Q2453: played as many as possible = 3 (1 + 2 for Eiji)"
        );
        assert!(
            c.players[0].trash.iter().all(|x| x != "T-DA3"),
            "all 3 left the trash"
        );
    }

    // [When Attacking]: by deleting an opp Lv≤cap Digimon, unsuspend self (cap = 3 + your Digimon).
    #[test]
    fn attacking_delete_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        // Fenriloogamon is the attacker; mark it suspended so the unsuspend is observable.
        g.players[0].battle.push(inst(1, &["BT14-081"], false));
        g.players[1].battle.push(inst(2, &["T-OPP3"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "opp Lv.3 Digimon deleted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Fenriloogamon unsuspended (it suspends on attack, then this unsuspends it)"
        );
    }

    // A3c `[Your Turn]`: the turn-end condition becomes "opponent has 3+ memory" (Q2449). Driven to
    // the point it CHANGES something — memory lands on the opponent's side at 1, which normally
    // hands the turn over (§6-1-4), and here does not.
    #[test]
    fn turn_survives_memory_crossing_to_the_opponent() {
        let reg = Registry::new(vec![&CARD, &DA3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 2; // playing the cost-3 Loogamon leaves −1 = opponent's side, 1
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT14-081"], false));
        g.players[0].hand = vec!["T-DA3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.memory, -1,
            "opponent's side, 1 — past the default threshold"
        );
        assert_eq!(
            c.turn, 0,
            "the raised threshold holds the turn open at opp-memory 1; without it §6-1-4 hands over"
        );
    }
}
