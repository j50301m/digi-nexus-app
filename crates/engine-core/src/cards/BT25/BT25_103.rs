//! BT25-103 GraceNovamon（グレイスノヴァモン） — Digimon / Red·Blue / Lv.7 / DP 15000 / play cost 15 / Mega / Vaccine /
//!   [Galaxy]·[Iliad]·[TS] / SEC.
//! Digivolve: Red Lv.6: Cost 5 / Blue Lv.6: Cost 5 (§4-24 dual colour = TWO single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.6 w/[TS] trait: Cost 5
//!   [DNA Digivolve] Red Lv.6 + Blue Lv.6: Cost 0
//! [Effect]
//!   ＜Security A. +1＞ ＜Iceclad＞ ＜Partition ([Apollomon] & [Dianamon])＞
//!   [When Digivolving] [When Attacking] Return 1 of your opponent's Digimon with as many or
//!     fewer digivolution cards as this Digimon to the bottom of the deck.
//!   [When Attacking] [Counter] [Once Per Turn] For each of this Digimon's digivolution cards,
//!     you may trash any 1 digivolution card from your opponent's Digimon. Then, you may end
//!     this attack.
//!   (Rule) Trait: Has [Olympos XII].
//! (ja) ≪Sアタック+1≫≪氷装≫≪パーティション《「アポロモン」＆「ディアナモン」》≫【進化時】
//!   【アタック時】このデジモンの進化元枚数以下の相手のデジモン1体をデッキの下に戻す。【アタック時】
//!   【カウンター】[ターン1回]このデジモンの進化元1枚ごとに、相手のデジモンの進化元を選んで1枚
//!   破棄できる。その後、このアタックを終了できる。〈ルール〉特徴:「オリンポス十二神」を持つ。
//!
//! References: Q6488, Q6489, Q6490, Q6491–Q6493, Q6717, §11-3-2, §15-4, §16-35, §4-3-2, §4-7-9.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_103::END_GATE;
use crate::decision::prompt::catalog::bt25_103::RETURN_PICK;
use crate::decision::prompt::catalog::bt25_103::STRIP_PICK;

/// box 1: return 1 opponent Digimon with as many or fewer digivolution cards to the deck bottom.
fn return_smaller_stack_to_bottom(ctx: &Ctx) -> RunResult {
    // The [When Attacking] arm is subject-keyed; gate defensively on the attacker being self.
    if let Event::Attacking { iid, .. } = ctx.event.clone()
        && ctx.self_iid.clone() != Some(iid)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mine = digivolution_card_count(ctx.game, me);
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| digivolution_card_count(ctx.game, iid) <= mine)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Mandatory ("Return 1 …").
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

/// box 2: for each of this Digimon's digivolution cards, optionally trash 1 chosen digivolution
/// card from an opponent Digimon; then optionally end this attack.
fn strip_then_may_end_attack(ctx: &Ctx) -> RunResult {
    // At [When Attacking] the subject must be self; the board [Counter] activation carries a
    // placeholder event (no gate needed — the engine already keyed it to this instance).
    if let Event::Attacking { iid, .. } = ctx.event.clone()
        && ctx.self_iid.clone() != Some(iid)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let rounds = digivolution_card_count(ctx.game, me);
    let opp = 1 - ctx.controller;
    let mut picked: Vec<SelectedUnderCard> = Vec::new();
    for _ in 0..rounds {
        // Remaining candidates: every FACE-UP digivolution card (stack below the top) of the
        // opponent's field Digimon, minus the already-picked positions this run.
        let mut pairs: Vec<(Iid, usize)> = Vec::new();
        for i in ctx.game.battle(opp) {
            let is_digimon =
                top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon());
            if !is_digimon {
                continue;
            }
            for (ix, _) in i.under_cards(ctx.registry) {
                if picked
                    .iter()
                    .any(|card| card.host() == i.iid() && card.position() == ix)
                {
                    continue;
                }
                pairs.push((i.iid(), ix));
            }
        }
        if pairs.is_empty() {
            break;
        }
        // "you may trash any 1" — an empty pick declines (and stops the remaining rounds; the
        // candidate set would be identical, so stopping loses no reachable outcome).
        let Some(card) = ctx
            .choose_under_locations_prompt(&pairs, (0, 1), &STRIP_PICK)?
            .first()
            .cloned()
        else {
            break;
        };
        picked.push(card);
    }
    let mut ops: Vec<Op> = Vec::new();
    ops.extend(
        Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
            cards: picked,
            count: None,
        })
        .into_ops(),
    );
    // "Then, you may end this attack." — asked once the trashes have really happened
    // (§15-8-3-7), and even when nothing was trashed (§4 do-what-you-can); both timings of this
    // box sit inside an attack, and the op no-ops without one.
    if ops.is_empty() {
        return Ok(if ctx.pick_yesno_prompt(&END_GATE)? {
            Outcome::Sequence(vec![Op::EndTheAttack])
        } else {
            Outcome::Nothing
        });
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        Ok(Outcome::Sequence(if ctx.pick_yesno_prompt(&END_GATE)? {
            vec![Op::EndTheAttack]
        } else {
            Vec::new()
        }))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-103",
    name: "グレイスノヴァモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[],
            level: Some(6),
            cost: 5,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(6),
        },
        cost: 0,
    }],
    traits: &[
        crate::TypeTrait::GALAXY,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    // (Rule) Trait: Has [Olympos XII] (§A7).
    rule_traits: &["オリンポス十二神"],
    properties: &[
        Property::SecurityAttack(1),
        Property::Iceclad,
        // N4 <Partition ([Apollomon] & [Dianamon])> — name-only slots (any colour/level).
        Property::Partition {
            specs: &[
                PartitionSpec {
                    colors: &[],
                    level: None,
                    name: Some("アポロモン"),
                },
                PartitionSpec {
                    colors: &[],
                    level: None,
                    name: Some("ディアナモン"),
                },
            ],
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] Return 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to the bottom of the deck.",
                "【進化時】【アタック時】このデジモンの進化元枚数以下の相手のデジモン1体をデッキの下に戻す。",
                "【進化時】【攻擊時】將對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝放回卡組下面。",
                "【进化时】【攻击时】将对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Counter] [Once Per Turn]",
                "【アタック時】【カウンター】[ターン1回]",
                "【攻擊時】【反擊】［每回合1次］",
                "【攻击时】【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Counter] [Once Per Turn] For each of this Digimon's digivolution cards, you may trash any 1 digivolution card from your opponent's Digimon. Then, you may end this attack.",
                "【アタック時】【カウンター】[ターン1回]このデジモンの進化元1枚ごとに、相手のデジモンの進化元を選んで1枚破棄できる。その後、このアタックを終了できる。",
                "【攻擊時】【反擊】［每回合1次］此數碼寶貝每有1張進化元卡，選擇並廢除1張對方數碼寶貝的進化元卡。之後，可以結束這次攻擊。",
                "【攻击时】【反击】[每回合1次]此数码宝贝每持有1张进化源，可以选择对方数码宝贝的1张进化源丢弃。此后，可以结束此次攻击。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| strip_then_may_end_attack(ctx),
        };
        &[
            Effect::new(
                When::WhenDigivolvingOrAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| return_smaller_stack_to_bottom(ctx),
                },
            ),
            // [When Attacking][Counter][OPT] — the ST17-08 per-timing OPT split (recorded
            // approximation: one OPT key per box instead of one across both timings).
            BOX_0.at(When::WhenAttacking),
            BOX_0.at(When::Counter),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED6: CardDef = CardDef {
        number: "T-R6",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static BLUE6: CardDef = CardDef {
        number: "T-B6",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static TS6: CardDef = CardDef {
        number: "T-TS6",
        name: "Tsmegamon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL2: CardDef = CardDef {
        number: "T-FILL2",
        name: "Fill2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &RED6, &BLUE6, &TS6, &FILL, &FILL2])
    }

    // DNA digivolve (Red Lv.6 + Blue Lv.6: cost 0) → [When Digivolving]: only the opponent
    // Digimon with ≤ this Digimon's digivolution-card count is offered; it returns to the
    // deck bottom.
    #[test]
    fn dna_digivolve_free_then_returns_smaller_stack_to_bottom() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-R6"]));
        g.players[0].battle.push(inst(2, &["T-B6"]));
        g.players[0].hand = vec!["BT25-103".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // the digivolve draw
        // After DNA the stack is [T-R6, T-B6, BT25-103] → 2 digivolution cards.
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL2", "T-B6"])); // 2 dv cards → eligible
        g.players[1]
            .battle
            .push(inst(11, &["T-FILL", "T-FILL2", "T-FILL", "T-B6"])); // 3 → not
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "only the ≤-count opponent Digimon is eligible"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10, "the DNA line costs 0");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the eligible Digimon left the battle area"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the bigger stack stayed"
        );
        // §4-7-8: only the TOP card returns to the deck bottom; the digivolution cards are trashed.
        assert_eq!(
            c.players[1].deck.len(),
            1 + 1,
            "the top card went to the deck bottom"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-B6")
        );
        assert_eq!(
            c.players[1].trash.len(),
            2,
            "its digivolution cards were trashed"
        );
        // §8-2-2: DNA merges the two sources into a NEW instance (fresh iid).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT25-103")
                    && i.stack().len() == 3),
            "DNA digivolved into GraceNovamon over both sources"
        );
    }

    // Board [Counter] (Q6489/Q6717 engine-native): during the opponent's attack, the counter
    // strips 1 digivolution card from the attacker (1 of GraceNovamon's 2 rounds — only one
    // candidate exists), then ends the attack — the security stack is never checked (Q6491).
    #[test]
    fn counter_strips_attacker_and_ends_the_attack() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0; // p0 attacks
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-FILL", "T-FILL2"])); // attacker: 1 dv card
        g.players[1]
            .battle
            .push(inst(5, &["T-R6", "T-B6", "BT25-103"])); // 2 dv cards
        g.players[1].security = vec![
            SecCard::down(("T-FILL".to_string()).into()),
            SecCard::down(("T-FILL".to_string()).into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    // First offer: the counter window itself (pick BT25-103's [Counter] to
                    // activate); then the strip pick over the attacker's digivolution cards.
                    if options != vec!["BT25-103".to_string()] {
                        assert_eq!(
                            options,
                            vec!["T-FILL".to_string()],
                            "the attacker's sole dv card"
                        );
                    }
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // end the attack
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert_eq!(
            attacker.stack(),
            vec!["T-FILL2".to_string()],
            "the counter trashed the attacker's digivolution card"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the attack was ended before any security check (Q6491)"
        );
    }

    // [When Attacking] (effect index 1 — the attack registration of the strip box, as opposed to
    // the [Counter] one at index 2): GraceNovamon's own 2 digivolution cards buy 2 strip rounds
    // off the opponent's stack, then the attack is ended. Box 0 is simultaneously pending but has
    // no eligible target here (every opponent stack is bigger), so only this box asks anything.
    #[test]
    fn when_attacking_strips_two_then_ends_the_attack() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 60;
        g.players[0]
            .battle
            .push(inst(5, &["T-R6", "T-B6", "BT25-103"])); // 2 dv cards → 2 rounds
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL2", "T-FILL", "T-B6"])); // 3 dv cards → box 0 inert
        g.players[1].security = vec![
            SecCard::down(("T-FILL".to_string()).into()),
            SecCard::down(("T-FILL".to_string()).into()),
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 5,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Number(2),        // pending picker: default order (Q6488)
                Answer::Indices(vec![0]), // round 1: the bottom dv card
                Answer::Indices(vec![0]), // round 2: the next remaining one
                Answer::Bool(true),       // "you may end this attack"
            ],
        );
        let c = e.committed();
        let stripped = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the opponent stack survived");
        assert_eq!(
            stripped.stack(),
            vec!["T-FILL".to_string(), "T-B6".to_string()],
            "2 of its 3 digivolution cards were trashed"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-FILL2".to_string(), "T-FILL".to_string()],
            "…into their owner's trash (the single op removes highest-index-first)"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the attack ended before any security check"
        );
    }

    // The [TS]-trait special digivolution line costs 5; with no opponent Digimon both boxes are
    // silent (box 1 has no candidate, box 2 fires only at attack/counter timings).
    #[test]
    fn ts_trait_line_digivolves_for_five_and_is_silent_without_targets() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-TS6"])); // green [TS] Lv.6 — only the trait line fits
        g.players[0].hand = vec!["BT25-103".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle,
            "no opponent Digimon → no decision pauses"
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 5, "the [TS] trait line costs 5");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT25-103")),
            "digivolved via the trait line"
        );
    }

    // "Then, you may end this attack." is asked once the digivolution cards are really trashed.
    #[test]
    fn end_attack_question_arrives_after_the_trashes() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 60;
        g.players[0]
            .battle
            .push(inst(5, &["T-R6", "T-B6", "BT25-103"]));
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL2", "T-FILL", "T-B6"]));
        g.players[1].security = vec![
            SecCard::down(("T-FILL".to_string()).into()),
            SecCard::down(("T-FILL".to_string()).into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Player,
        });
        let mut checked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            if crate::card_test_choices::has_offered_selection(&e)
                && (label.as_ref() == Some(&END_GATE))
            {
                assert_eq!(
                    e.game().players[1].trash.len(),
                    2,
                    "both digivolution cards are in the trash when the question is asked"
                );
                checked = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo if label.as_ref() == Some(&END_GATE) => {
                    assert_eq!(
                        e.game().players[1].trash.len(),
                        2,
                        "both digivolution cards are in the trash when the question is asked"
                    );
                    checked = true;
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(checked);
        assert_eq!(
            e.committed().players[1].security.len(),
            2,
            "the attack ended"
        );
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PBT25103A1",
            name: "アポロモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PBT25103A2",
            name: "アポロモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PBT25103B",
            name: "ディアナモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PBT25103F",
            name: "Partmon3F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PBT25103BNC",
            name: "Partbouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PART_A1,
            &PART_A2,
            &PART_B,
            &PART_FILL,
            &PART_BOUNCER,
        ]);
        let mk = |iid: crate::Iid, cards: &[&str]| {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        };
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their effect makes the host leave
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(mk(
            1,
            &[
                "PBT25103F",
                "PBT25103A1",
                "PBT25103A2",
                "PBT25103B",
                "BT25-103",
            ],
        ));
        g.players[1].battle.push(mk(20, &["PBT25103BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options,
                    constraints,
                    min,
                    ..
                } if options.contains(&"PBT25103A1".to_string())
                    && options.contains(&"PBT25103A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| {
                            card.as_str() == "PBT25103A1" || card.as_str() == "PBT25103A2"
                        })
                        .cloned()
                        .collect();
                    let chosen = options
                        .iter()
                        .position(|card| card == "PBT25103A2")
                        .unwrap();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["PBT25103A1".to_string(), "PBT25103A2".to_string()],
            "both cards the slot admits were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT25103A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT25103A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT25103B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }
}
