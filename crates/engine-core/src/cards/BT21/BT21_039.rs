//! BT21-039 Gryphonmon（グリフォモン） — Digimon / Blue·Green / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Mythical Beast]·[WG].
//! Digivolve: Blue·Green Lv.5: Cost 3 (the printed "Lv.5 w/[WG] trait" special line — see below) +
//!   the printed Blue·Green Lv.5 cost-4 colour line. [DNA Digivolve] Blue/yellow Lv.5 + green/red Lv.5:
//!   Cost 0.
//! [Effect]
//!   ＜Alliance＞
//!   [When Digivolving] You may play 1 level 4 or lower Digimon card with the [WG] trait from your hand
//!     without paying the cost.
//!   [When Attacking] [Once Per Turn] 1 of your other Digimon may digivolve into a Digimon card with
//!     the [WG] trait in the hand without paying the cost.
//!   (Rule) Trait: Has [Avian] Type.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_039::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt21_039::DIGIVOLVE_SOURCE;
use crate::decision::prompt::catalog::bt21_039::DIGIVOLVE_TARGET;
use crate::decision::prompt::catalog::bt21_039::PLAY_GATE;

/// "a level 4 or lower Digimon card with the [WG] trait".
fn wg_digimon_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt21_039::TRAIT_EXACT_1.matches(&d)
}

/// "a Digimon card with the [WG] trait".
fn wg_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt21_039::TRAIT_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: optionally play 1 [WG] Digimon ≤Lv.4 from hand for free.
fn when_digivolving_play_wg(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], wg_digimon_le4, &PLAY_GATE)
}

/// The hand slots `source` may digivolve into — the engine's own enumeration, restricted to
/// "a Digimon card with the [WG] trait" (Q1740: free is not a waiver of the requirements).
fn eligible_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt21_039::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &wg_digimon,
    )
}

/// `[When Attacking][OPT]`: 1 of your OTHER Digimon may digivolve into a hand [WG] Digimon for free.
fn when_attacking_digivolve_wg(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The OTHER friendly Digimon usable as a digivolve source, kept to the ones with somewhere to
    // go. The complete choice keeps each source paired with its compatible hand cards.
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me)))
        .into_iter()
        .filter(|src| !eligible_slots(ctx, src.clone()).is_empty())
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                eligible_slots(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &DIGIVOLVE_TARGET,
            &DIGIVOLVE_SOURCE,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: source,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt21_039::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// One DNA combo: a `(left, right)` colour pair, both Lv.5, cost 0.
const fn dna(left: Color, right: Color) -> DnaReq {
    DnaReq {
        left: DnaSourceSpec {
            color: Some(left),
            level: Some(5),
        },
        right: DnaSourceSpec {
            color: Some(right),
            level: Some(5),
        },
        cost: 0,
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT21-039",
    name: "グリフォモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed Blue/Green Lv.5 cost 4 = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[WG] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["WG"],
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Blue/yellow Lv.5 + green/red Lv.5: Cost 0 — the four colour combos.
    dna: &[
        dna(Color::Blue, Color::Green),
        dna(Color::Blue, Color::Red),
        dna(Color::Yellow, Color::Green),
        dna(Color::Yellow, Color::Red),
    ],
    traits: &[crate::TypeTrait::MYTHICAL_BEAST, crate::TypeTrait::WG],
    rule_traits: &["鳥型"],
    properties: &[Property::Alliance],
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
                "[When Digivolving] You may play 1 level 4 or lower Digimon card with the [WG] trait from your hand without paying the cost.",
                "【進化時】自分の手札から、特徴に「WG」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張擁有「WG」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张拥有“WG”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your other Digimon may digivolve into a Digimon card with the [WG] trait in the hand without paying the cost.",
                "【アタック時】[ターンに1回]他の自分のデジモン1体を手札の特徴に「WG」を持つデジモンカードにコストを支払わずに進化できる。",
                "【攻擊時】［每回合1次］我方1隻其他的數碼寶貝不需耗費消耗值即可進化成手牌中擁有「WG」特徵的數碼寶貝卡。",
                "【攻击时】[每回合1次]可以不支付费用将我方另1只数码宝贝进化成手牌中拥有“WG”特征的数码宝贝卡牌。",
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
                run: |ctx| when_digivolving_play_wg(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_digivolve_wg(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WG3: CardDef = CardDef {
        number: "T-WG3",
        name: "Wgmon3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    // A Lv.5 [WG] source for the special digivolve line. RED (not blue/green) so it matches ONLY the
    // colourless `Lv.5 w/[WG] trait: Cost 3` line (a blue/green source would also hit a colour Lv.5
    // cost-4 line → two distinct costs → a ChooseMode prompt this test doesn't drive).
    static WG5: CardDef = CardDef {
        number: "T-WG5",
        name: "Wgmon5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    // DNA sources: a yellow Lv.5 + a red Lv.5 (the Yellow+Red combo).
    static YEL5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yel5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // DNA digivolve: a yellow Lv.5 + a red Lv.5 fuse into Gryphonmon for cost 0 (the Yellow+Red combo).
    #[test]
    fn dna_yellow_red_lv5_cost0() {
        let reg = Registry::new(vec![&CARD, &YEL5, &RED5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y5"], false));
        g.players[0].battle.push(inst(2, &["T-R5"], false));
        g.players[0].hand = vec!["BT21-039".into()];
        g.players[0].deck = vec!["T-Y5".into(); 3];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the [When Digivolving] play
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-039")),
            "DNA digivolved into Gryphonmon"
        );
        assert_eq!(before - c.memory, 0, "DNA cost 0");
    }

    // [When Attacking][OPT]: 1 of your OTHER Digimon may digivolve into a hand [WG] Digimon for free.
    #[test]
    fn when_attacking_digivolves_other_into_wg_free() {
        static OTHER: CardDef = CardDef {
            number: "T-OTH39",
            name: "Othermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static WG_HAND_TARGET: CardDef = CardDef {
            number: "T-WGH",
            name: "Wghandmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::WG],
            digivolve: &[DigivolveReq {
                colors: &[Color::Blue],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OTHER, &WG_HAND_TARGET]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-039"], false)); // the attacker
        g.players[0].battle.push(inst(2, &["T-OTH39"], false)); // the "other" digivolve source
        g.players[0].hand = vec!["T-WGH".into()]; // the [WG] digivolve target
        g.players[1].battle.push(inst(10, &["T-OTH39"], true)); // suspended attack target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the other Digimon");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-WGH"),
            "the other Digimon digivolved into the hand [WG] for free"
        );
        assert!(c.players[0].hand.is_empty(), "the [WG] card left the hand");
    }

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements". The only
    // hand [WG] wants a GREEN Lv.3, so the blue Lv.3 source stays put.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        static OTHER: CardDef = CardDef {
            number: "T-OTH39",
            name: "Othermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static WG_GREEN_LINE: CardDef = CardDef {
            number: "T-WGG",
            name: "Wggreenmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::WG],
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static GREEN3: CardDef = CardDef {
            number: "T-GRN39",
            name: "Green3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OTHER, &GREEN3, &WG_GREEN_LINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-039"], false));
        // iid 2 is BLUE — [T-WGG]'s only line wants a GREEN Lv.3; iid 3 is that green Lv.3.
        g.players[0].battle.push(inst(2, &["T-OTH39"], false));
        g.players[0].battle.push(inst(3, &["T-GRN39"], false));
        g.players[0].hand = vec!["T-WGG".into()];
        g.players[0].deck = vec!["T-GRN39".into(); 2];
        g.players[1].battle.push(inst(10, &["T-OTH39"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            // ＜Alliance＞ also asks a ChooseDigimon over "your other Digimon", so the assertion is
            // scoped to the jump's own labelled source pick.
            let is_jump_source = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == DIGIVOLVE_SOURCE.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        {
                            {
                                assert_eq!(
                                    options,
                                    vec![3],
                                    "only the green Lv.3 the printed line accepts is offered"
                                );
                            }
                            let pick = if options.contains(&3) {
                                3
                            } else {
                                options.first().copied().expect("a source")
                            };
                            vec![pick]
                        }
                    };
                    let host = locations
                        .iter()
                        .position(|location| {
                            location
                                .as_ref()
                                .is_some_and(|location| Some(&location.iid) == wanted.first())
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if is_jump_source {
                        assert_eq!(
                            options,
                            vec![3],
                            "only the green Lv.3 the printed line accepts is offered"
                        );
                    }
                    let pick = if options.contains(&3) {
                        3
                    } else {
                        options.first().copied().expect("a source")
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let refused = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the other Digimon");
        assert_eq!(
            refused.stack(),
            ["T-OTH39"],
            "the rejected source never moved"
        );
        let usable = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("the green Lv.3");
        assert_eq!(usable.stack(), ["T-GRN39", "T-WGG"]);
    }

    // [When Digivolving]: play a [WG] Lv.3 from hand for free.
    #[test]
    fn when_digivolving_plays_wg_le4_free() {
        let reg = Registry::new(vec![&CARD, &WG3, &WG5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-WG5"], false)); // Lv.5 [WG] source
        g.players[0].hand = vec!["BT21-039".into(), "T-WG3".into()];
        g.players[0].deck = vec!["T-WG3".into(); 3];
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WG3")),
            "a [WG] Lv.3 was played for free"
        );
        // 6 − 3 (the Lv.5-[WG] special digivolve line) = 3, and the [WG] Lv.3 play was FREE (a
        // paid play would have dropped memory to 0).
        assert_eq!(c.memory, 3, "the [WG] play was free");
    }
}
