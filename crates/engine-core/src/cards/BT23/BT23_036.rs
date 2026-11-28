//! BT23-036 BanchoLeomon（バンチョーレオモン） — Digimon / Yellow·Red / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Beastkin]/[Boss]/[CS].
//! Digivolve: Yellow·Red Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.5 w/[Leomon]
//!   in name or w/[CS] trait: Cost 3.
//! [Effect]
//!   When this card would be played, if your opponent has a Digimon with 10000 DP or more, reduce
//!     the play cost by 5.
//!   [On Play] [When Digivolving] 1 of your other Digimon may digivolve into a level 6 or lower
//!     Digimon card with [Leomon] in its name or the [CS] trait in the hand without paying the cost.
//!   [End of Your Turn] [Once Per Turn] 1 of your Digimon gains ＜Raid＞ for the turn. Then, that
//!     Digimon may attack.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5297 — the free digivolve target is 1 level ≤6 [Leomon]-named OR [CS]-trait Digimon card.
//!   Q5298 — you may give ＜Raid＞ and then choose NOT to attack.

use crate::card_query::catalog::bt23_036 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_036::BLAST_GATE;
use crate::decision::prompt::catalog::bt23_036::BLAST_INTO_PICK;
use crate::decision::prompt::catalog::bt23_036::BLAST_TARGET_PICK;
use crate::decision::prompt::catalog::bt23_036::RAID_PICK;

/// Q5297: "a level 6 or lower Digimon card with [Leomon] in its name or the [CS] trait".
fn leomon_or_cs_le6(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 6)
        && (query::NAME_CONTAINS_LEOMON.matches(&d)
            || crate::card_query::catalog::bt23_036::TRAIT_EXACT_1.matches(&d))
}

/// `When::WouldBePlayed`: −5 while the opponent has a ≥10000-DP Digimon (effective DP).
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != CARD.number {
        return Ok(Outcome::Nothing);
    }
    if ctx
        .all_digimons(Filter::opponent_digimon().min_dp(10000))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// `[On Play]`/`[When Digivolving]`: 1 of your OTHER Digimon may digivolve into a qualifying hand
/// card for free (requirements enforced — `Op::BlastDigivolve` re-validates the printed line).
fn free_digivolve_other(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "1 of your OTHER Digimon" with at least one qualifying hand card to digivolve into.
    let eligible: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me)))
        .into_iter()
        .filter(|d| {
            !ctx.blast_digivolve_candidates(d, CardZone::Hand, &leomon_or_cs_le6)
                .is_empty()
        })
        .collect();
    if eligible.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&BLAST_GATE, |ctx| {
        let pairs: Vec<_> = eligible
            .iter()
            .flat_map(|source| {
                ctx.blast_digivolve_candidates(source, CardZone::Hand, &leomon_or_cs_le6)
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((into, target)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &BLAST_INTO_PICK,
            &BLAST_TARGET_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target,
            hand_index: into,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[End of Your Turn][OPT]`: 1 of your Digimon gains ＜Raid＞ for the turn, then it may attack.
fn end_of_turn_raid_then_attack(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &RAID_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Raid,
            duration: Duration::ThisTurn,
        }],
        move |_, _| {
            Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                attacker: target,
                scope: OptionalAttackScope::Any,
                end_of_turn: true,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-036",
    name: "バンチョーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Leomon] in name OR w/[CS] trait: Cost 3 — two OR lines.
        DigivolveReq {
            level: Some(5),
            name: Some("レオモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["CS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::BOSS,
        crate::TypeTrait::CS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your other Digimon may digivolve into a level 6 or lower Digimon card with [Leomon] in its name or the [CS] trait in the hand without paying the cost.",
                "【登場時】【進化時】他の自分のデジモン1体を手札のLv.6以下の、名称に「レオモン」を含むか特徴に「CS」を持つデジモンカードにコストを支払わずに進化できる。",
                "【登場時】【進化時】我方1隻其他的數碼寶貝不需耗費消耗值即可進化成手牌中Lv.6以下、名稱包含「獅子獸」或擁有「CS」特徵的數碼寶貝卡。",
                "【登场时】【进化时】可以不支付费用将我方另1只数码宝贝进化成手牌中的等级不高于Lv.6，且名称中包含“狮子兽”或拥有“CS”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your Digimon gains ＜Raid＞ for the turn. Then, that Digimon may attack.",
                "【自分のターン終了時】[ターンに1回]ターン終了まで、自分のデジモン1体は≪突進≫を得る。その後、そのデジモンでアタックできる。",
                "【我方回合結束時】［每回合1次］在回合結束前，我方1隻數碼寶貝獲得《突進》。之後，可以使用該數碼寶貝進行攻擊。",
                "【我方的回合结束时】[每回合1次]直到回合结束为止，我方的1只数码宝贝获得《突进》效果。此后，可以用该数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if your opponent has a Digimon with 10000 DP or more, reduce the play cost by 5.",
                "このカードが登場するとき、DP10000以上の相手のデジモンがいるなら、支払う登場コスト-5。",
                "這張卡片登場時，若場上存在對方DP值10000以上的數碼寶貝，耗費登場消耗值-5。",
                "当此卡牌将要登场时，若对方场上存在DP为10000或更高的数码宝贝，则需支付的登场费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_digivolve_other(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_digivolve_other(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_raid_then_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ≥10000-DP opponent Digimon (arms the play-cost cut).
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A yellow Lv.3 [CS] base for the free digivolve target.
    static CS3: CardDef = CardDef {
        number: "T-CS3",
        name: "Cs3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    // A Lv.6 [Leomon]-named hand card whose line accepts a yellow Lv.3.
    static LEO6: CardDef = CardDef {
        number: "T-LEO6",
        name: "サーベルレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_are_single_colour_or_split() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "OR lines only"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("レオモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.cost == 3)
        );
    }

    // WouldBePlayed: opponent has a 10000-DP Digimon → play cost 12 − 5 = 7. The [On Play] free
    // digivolve then lands on the other [CS] Digimon (Q5297) without paying its digivolve cost.
    #[test]
    fn discounted_play_then_free_digivolve_other() {
        let reg = Registry::new(vec![&CARD, &BIG, &CS3, &LEO6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-CS3"]));
        g.players[0].hand = vec!["BT23-036".into(), "T-LEO6".into()];
        g.players[0].deck = vec!["T-CS3".into(); 3];
        g.players[1].battle.push(inst(10, &["T-BIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory, 3,
            "12 − 5 = 7 paid (10 → 3); the digivolve itself was free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("T-LEO6")),
            "the other Digimon digivolved into the [Leomon] hand card for free"
        );
    }

    // [When Digivolving]: the identical free-digivolve-other body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_free_digivolves_other() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &CS3, &LEO6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].battle.push(inst(2, &["T-CS3"])); // the OTHER Digimon to blast-digivolve
        g.players[0].hand = vec!["BT23-036".into(), "T-LEO6".into()];
        g.players[0].deck = vec!["T-CS3".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.stack_top().map(String::as_str) == Some("T-LEO6")),
            "the other Digimon digivolved into the [Leomon] hand card for free"
        );
    }

    // No ≥10000-DP opponent → the WouldBePlayed window contributes nothing (structural gate check:
    // the run returns Nothing without an armed condition).
    #[test]
    fn no_big_opponent_no_discount_offer() {
        let reg = Registry::new(vec![&CARD, &CS3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-036".into()];
        g.players[0].deck = vec!["T-CS3".into(); 3];
        g.players[1].deck = vec!["T-CS3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            // The overshoot ends the turn → the [End of Your Turn] box fires (a mandatory
            // ChooseDigimon + a declinable attack mode) — answer each with its proper type.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.first().copied().unwrap_or(0)]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Full cost 12 paid from 10 memory → the memory crossed to the opponent, turn handed over.
        assert_eq!(c.turn, 1, "full cost paid (no −5 cut) — the turn ended");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-036")),
            "BanchoLeomon entered play"
        );
    }

    // [End of Your Turn][OPT]: grant ＜Raid＞ to 1 of your Digimon, then decline the attack (Q5298).
    #[test]
    fn end_of_turn_grants_raid_and_attack_is_declinable() {
        let reg = Registry::new(vec![&CARD, &CS3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-036"]));
        g.players[0].deck = vec!["T-CS3".into(); 3];
        g.players[1].deck = vec!["T-CS3".into(); 3];
        g.players[1].security = vec![SecCard::down(("T-CS3".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut picked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    picked = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseMode { .. } => {
                    assert!(crate::has_keyword(e.game(), &reg, 1, Property::Raid));
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(picked, "the [End of Your Turn] Raid pick was offered");
        assert_eq!(c.turn, 1, "the turn ended (no forced attack)");
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the attack was declined — no security check"
        );
    }

    #[test]
    fn first_end_of_turn_attack_is_declared_before_the_next_raid_pick() {
        let reg = Registry::new(vec![&CARD, &CS3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle = vec![inst(1, &["BT23-036"]), inst(2, &["BT23-036"])];
        g.players[0].deck = vec!["T-CS3".into(); 3];
        g.players[1].deck = vec!["T-CS3".into(); 3];
        g.players[1].security = vec![SecCard::down("T-CS3".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::Pass);
        let mut picks = 0;
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            result = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&RAID_PICK) =>
                {
                    picks += 1;
                    if picks == 2 {
                        assert_eq!(e.game().players[1].security.len(), 2);
                        assert!(e.game().current_attack.is_some());
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .find(|i| i.iid == 1)
                                .unwrap()
                                .suspended
                        );
                    }
                    e.answer_choice(Answer::Iids(vec![picks]))
                }
                DecisionKind::ChooseMode { .. } => {
                    assert!(crate::has_keyword(e.game(), &reg, picks, Property::Raid));
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Number(if picks == 1 { 1 } else { 0 }))
                }
                _ => panic!("unexpected decision: {d:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(picks, 2);
        assert_eq!(e.committed().players[1].security.len(), 1);
    }
}
