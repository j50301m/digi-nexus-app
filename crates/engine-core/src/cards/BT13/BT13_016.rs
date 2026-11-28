//! BT13-016 SaviorHuckmon（セイバーハックモン） — Digimon / Red / Lv.5 / DP 8000 / play 8 / digivolve Red 3 from Lv.4
//! Traits: Dragonkin · Form Ultimate · Attribute Data
//! [Effect] [Your Turn] When you play a Digimon with [Sistermon] in its name, this Digimon may
//!   digivolve into a Digimon card with [Jesmon] in its name in the hand for the digivolution cost.
//!   When this Digimon would digivolve by this effect, reduce the digivolution cost by 2.
//! [Inherited] [When Attacking][Once Per Turn] If this Digimon has the [Royal Knight] trait, you may
//!   play 1 Digimon card with [Sistermon] in its name from your hand or trash without paying the cost.
//! [Security] (none)
//! Q&A: Q2275 — the [Sistermon]'s [On Play] and this [Your Turn] trigger simultaneously; the player
//!   orders them.

use crate::card_query::catalog::bt13_016 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_016::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt13_016::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_016::PLAY_PICK;
use crate::decision::prompt::catalog::bt13_016::TARGET_PICK;

fn you_played_a_sistermon(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        ctx.game.turn() == ctx.controller
            && player == ctx.controller
            && common::top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| d.is_digimon() && d.matches_name(&query::PRINTED_1))
    })
}

// [Your Turn] when you play a [Sistermon]: this Digimon may digivolve into a [Jesmon]-name card for
// its digivolution cost reduced by 2.
fn on_sistermon_played_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The hand slots this Digimon may reach — the engine's own enumeration, narrowed to the
    // [Jesmon] name this effect prints.
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt13_016::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_JESMON.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        // "for the digivolution cost … reduce the digivolution cost by 2" (§7-1-3: floored at 0).
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::bt13_016::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

// Inherited [When Attacking][OPT]: if the carrier has [Royal Knight], play a [Sistermon]-name
// Digimon from hand or trash free.
fn inherited_when_attacking_play_sistermon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has the [Royal Knight] trait" — read the carrier's effective traits.
    let is_rk = common::top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| crate::card_query::catalog::bt13_016::TRAIT_EXACT_1.matches(&d));
    if !is_rk {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // Candidates: a [Sistermon]-name Digimon in hand or trash. Track its source zone + index.
    let mut srcs: Vec<(Zone, usize)> = Vec::new();
    let mut cards: Vec<CardId> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
        }) {
            srcs.push((Zone::Hand, i));
            cards.push(c.clone());
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
        }) {
            srcs.push((Zone::Trash, i));
            cards.push(c.clone());
        }
    }
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let zones: Vec<CardZone> = srcs
            .iter()
            .map(|(z, _)| match z {
                Zone::Hand => CardZone::Hand,
                _ => CardZone::Trash,
            })
            .collect();
        let Some(&j) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_zoned_prompt(cards, zones, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(zone, index)) = srcs.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-016",
    name: "セイバーハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has the [Royal Knight] trait, you may play 1 Digimon card with [Sistermon] in its name from your hand or trash without paying the cost.",
                "【アタック時】[ターンに1回]このデジモンが特徴に「ロイヤルナイツ」を持つなら、自分の手札かトラッシュから、名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】［每回合1次］若此數碼寶貝擁有「皇家騎士」特徵，從我方的手牌或廢卡區中，1張名稱包含「修女獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】[每回合1次]若此数码宝贝拥有“皇家骑士”特征，则可以从我方的手牌或废弃区中，不支付费用登场1张名称中包含“修女兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play a Digimon with [Sistermon] in its name, this Digimon may digivolve into a Digimon card with [Jesmon] in its name in the hand for the digivolution cost. When this Digimon would digivolve by this effect, reduce the digivolution cost by 2.",
                "【自分のターン】名称に「シスタモン」を含む自分のデジモンが登場したとき、このデジモンを手札の名称に「ジエスモン」を含むデジモンカードに進化コストを支払って進化できる。この効果で進化するとき、支払う進化コスト-2。",
                "【我方回合】我方名稱包含「修女獸」的數碼寶貝登場時，此數碼寶貝可以耗費進化消耗值進化成手牌中名稱包含「傑斯獸」的數碼寶貝卡。以此效果進化時，耗費進化消耗值-2。",
                "【我方的回合】当我方名称中包含“修女兽”的数码宝贝登场时，可以支付进化费用将此数码宝贝进化成手牌中的名称中包含“杰斯兽”的数码宝贝。当通过此效果将要进化时，需支付的进化费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(you_played_a_sistermon)),
                run: |ctx| on_sistermon_played_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking_play_sistermon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SISTERMON: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン シエル",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static JESMON: CardDef = CardDef {
        number: "T-JES",
        name: "ジエスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.6 carrier WITH the [Royal Knight] trait, so the buried inherited box's RK gate is met.
    static RK_CARRIER: CardDef = CardDef {
        number: "T-RKC",
        name: "ガンクゥモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: playing a [Sistermon] digivolves SaviorHuckmon into [Jesmon] for cost 5-2=3.
    #[test]
    fn playing_sistermon_digivolves_into_jesmon_minus_two() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &JESMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-016"])); // SaviorHuckmon (Lv.5 Red)
        g.players[0].hand = vec!["T-SIS".into(), "T-JES".into()];
        g.players[0].deck = vec!["T-JES".into()]; // §8-1-3 draw
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play Sistermon (cost 0)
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let sav = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("SaviorHuckmon instance");
        assert_eq!(
            sav.stack_top().map(String::as_str),
            Some("T-JES"),
            "digivolved into Jesmon"
        );
        assert_eq!(
            mem_before - crate::memory_from(c, 0),
            3,
            "digivolve cost reduced by 2 (5→3)"
        );
    }

    /// A [Jesmon]-name printing whose only line wants a BLUE Lv.5 — this red SaviorHuckmon never
    /// meets it.
    static JESMON_BLUE: CardDef = CardDef {
        number: "T-JESB",
        name: "ジエスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // Q1740: a printed-cost-minus-2 digivolution still needs a line that accepts the source. With
    // only the blue printing in hand there is nothing to ask about — no gate.
    #[test]
    fn no_jesmon_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &JESMON_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-016"]));
        g.players[0].hand = vec!["T-SIS".into(), "T-JESB".into()];
        g.players[0].deck = vec!["T-JESB".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DIGIVOLVE_GATE) {
                saw_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(!saw_gate, "no [Jesmon] it can reach → no gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "the blue line refuses the red SaviorHuckmon"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-JESB"));
        assert_eq!(crate::memory_from(c, 0), 6);
    }

    // With BOTH printings in hand only the one whose line accepts this SaviorHuckmon is offered.
    #[test]
    fn the_target_pick_offers_only_the_jesmon_the_line_accepts() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &JESMON, &JESMON_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-016"]));
        g.players[0].hand = vec!["T-SIS".into(), "T-JESB".into(), "T-JES".into()];
        g.players[0].deck = vec!["T-JES".into()];
        let mut e = Engine::new(g, &reg);
        let mut offered: Option<Vec<CardId>> = None;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered = Some(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            offered,
            Some(vec!["T-JES".to_string()]),
            "the blue printing is not a legal destination"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-JES"),
        );
    }

    // Inherited [When Attacking][OPT]: an RK carrier with SaviorHuckmon buried plays a Sistermon free.
    #[test]
    fn inherited_plays_sistermon_when_attacking_if_rk() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &RK_CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        // RK carrier (top) with SaviorHuckmon buried → its inherited box is live; carrier has RK.
        g.players[0].battle.push(inst(1, &["BT13-016", "T-RKC"]));
        g.players[0].hand = vec!["T-SIS".into()]; // a Sistermon to play free
        g.players[1].battle.push(inst(10, &["T-RKC"])); // opp present so an attack is legal
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIS")),
            "the Sistermon was played for free by the inherited box"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before,
            "played for free (no memory spent)"
        );
    }
}
