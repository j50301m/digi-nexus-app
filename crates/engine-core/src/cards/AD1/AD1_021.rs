//! AD1-021 Marcus Damon & Agumon（大門大＆アグモン） — Tamer / Yellow·Red / play 5 / [DATA SQUAD] / SR.
//! [Effect]
//!   [Your Turn] When this Tamer suspends, ＜Draw 1＞. Then, 1 of your Digimon may digivolve into
//!     a yellow Digimon card with [Greymon] in its name in the hand with the digivolution cost
//!     reduced by 3.
//!   [End of Your Turn] [Once Per Turn] If you have a yellow Digimon with [Agumon] or [Greymon]
//!     in its name, for the turn, 1 of your [Marcus Damon]s is also treated as a 6000 DP Digimon,
//!     gains ＜Rush＞ and can't digivolve. Then, 1 of your Digimon may attack.
//!   (Rule) Name: Also treated as [Marcus Damon].
//! [Security Effect]
//!   [Security] Play this card without paying the cost.
//! Q&A:
//!   Q6101 — [Agumon] in the print name does NOT make this card a Digimon (it stays a Tamer
//!           unless an effect treats it as one).
//!   Q6102 — a treated Tamer attacks like a Digimon, BUT one played the same turn can't attack
//!           (§7-1-2-1). THIS card also grants ＜Rush＞, which waives the sickness — so its
//!           treated Marcus CAN attack the turn it was played.
//!   Q6103/Q6104 — the treated card is BOTH a Digimon and a Tamer; its activated effects count
//!           as both.
//!   Q6105 — DP reduced to 0 → deleted at the rule check.
//!   Q6106 — a newer treat-as effect overwrites play cost / level / DP.
//!   Q6107/Q6108 — dual Digimon+Tamer attribution of activated effects.
//!   Q6109 — (the official page publishes no answer text).
//!   Q6110 — "a new attack declaration can't be made during an attack": the 2nd simultaneous
//!           [End of Your Turn] copy can activate but its attack is a no-op mid-attack.
//!   Q6111 — the box activates MANDATORILY while the gate (a yellow [Agumon]/[Greymon]-named
//!           Digimon) holds: you MUST choose 1 [Marcus Damon] for the treat-as, and the
//!           [Once Per Turn] is used even when the post-"Then" attack is declined.
//!
//! - The self-suspension box applies Draw before reading yellow Greymon hand candidates.
//!
//! - The end-of-turn box applies treatment/Rush before the independent attack offer. Its
//!   initial yellow Agumon/Greymon condition gates only treatment; the attack uses the current
//!   board's shared effect-attack legality. Q6111 keeps treatment mandatory when its condition holds.
//!
//! - Security plays this Tamer without paying its cost.

use crate::card_query::catalog::ad1_021 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_021::HOST_PICK;
use crate::decision::prompt::catalog::ad1_021::INTO_PICK;
use crate::decision::prompt::catalog::ad1_021::MARCUS_PICK;

use crate::decision::prompt::catalog::ad1_021::ATTACKER_PICK;

/// "a yellow Digimon card with [Greymon] in its name" — printed reads (a hand card has no
/// instance); `name_contains` is §A7 alias-aware.
fn yellow_greymon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Yellow)
        && query::PRINTED_1.matches(&d)
}

/// Hand targets accepted by the same evolution query as the effect executor.
fn hand_cands_for(ctx: &Ctx, host: Iid) -> Vec<usize> {
    ctx.blast_digivolve_candidates(&host, CardZone::Hand, &yellow_greymon)
}

/// `[Your Turn]` when THIS Tamer suspends (any cause): mandatory ＜Draw 1＞; then 1 of your
/// Digimon may digivolve into a yellow [Greymon]-named hand card at −3 digivolution cost.
fn on_self_suspended(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Tamer suspends" — self-scoped
    }
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| digivolve_after_draw(ctx),
    ))
}

fn digivolve_after_draw(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, 1 of your Digimon MAY digivolve …" — a single optional: labeled gate, then the
    // mandatory host + hand picks (offered only with at least one line-compatible pair).
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|h| !hand_cands_for(ctx, h.clone()).is_empty())
        .collect();
    if !hosts.is_empty()
        && let Some(host) = ctx
            .pick_from_iids_prompt(hosts, 0, 1, &HOST_PICK)?
            .first()
            .cloned()
    {
        let cands = hand_cands_for(ctx, host.clone());
        if let Some(into) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                1,
                1,
                &INTO_PICK,
            )?
            .first()
            .and_then(|&j| cands.get(j).cloned())
        {
            ops.push(Op::BlastDigivolve {
                target: host,
                hand_index: into,
                payment: Payment::PrintedCost { discount: 3 },
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

/// Your face-up battle instances whose EFFECTIVE name is [Marcus Damon] (§A7 alias-aware —
/// this card itself qualifies through its (Rule) name).
fn your_marcus_damons(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .map(|i| i.iid())
        .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_1))
        .collect()
}

/// `[End of Your Turn][Once Per Turn]` (Q6111): while you have a yellow [Agumon]/[Greymon]-named
/// Digimon the activation is MANDATORY — 1 of your [Marcus Damon]s is treated as a 6000 DP
/// Digimon with ＜Rush＞ that can't digivolve; THEN 1 of your Digimon may attack. The OPT key
/// burns even when the attack half is declined (the run returns `Outcome::Sequence` past the gate).
fn end_of_your_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    // "If you have a yellow Digimon with [Agumon] or [Greymon] in its name" — effective colour
    // AND effective name on the SAME Digimon.
    let gate = ctx
        .all_digimons(Filter::your_digimon().color(Color::Yellow))
        .into_iter()
        .any(|iid| {
            ctx.matches_name(&iid, &query::NAME_CONTAINS_AGUMON)
                || ctx.matches_name(&iid, &query::PRINTED_1)
        });
    if !gate {
        return independent_attack(ctx);
    }
    // Q6111: treatment is mandatory; the independent attack may still be declined.
    let mut ops: Vec<Op> = Vec::new();
    let marcuses = your_marcus_damons(ctx);
    if !marcuses.is_empty() {
        // "you must choose 1 of your [Marcus Damon]s" (Q6111) — a mandatory labeled pick.
        if let Some(m) = ctx
            .pick_from_iids_prompt(marcuses, 1, 1, &MARCUS_PICK)?
            .first()
            .cloned()
        {
            ops.push(Op::TreatTamerAsDigimon {
                iid: m.clone(),
                dp: 6000,
                duration: Duration::ThisTurn,
            });
            ops.push(Op::GrantKeyword {
                targets: vec![m],
                keyword: Kw::Rush,
                duration: Duration::ThisTurn,
            });
        }
    }
    if ops.is_empty() {
        independent_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            independent_attack(ctx)
        }))
    }
}

fn independent_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let pool: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Any))
        .collect();
    if !pool.is_empty()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(pool, 0, 1, &ATTACKER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::OptionalDigimonAttack {
            attacker,
            scope: OptionalAttackScope::Any,
            end_of_turn: true,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-021",
    name: "大門大＆アグモン",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow, Color::Red],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::DATA_SQUAD],
    // (Rule) Name: Also treated as [Marcus Damon].
    also_named: &["大門大"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] If you have a yellow Digimon with [Agumon] or [Greymon] in its name, for the turn, 1 of your [Marcus Damon]s is also treated as a 6000 DP Digimon, gains ＜Rush＞ and can't digivolve. Then, 1 of your Digimon may attack.",
                "【自分のターン終了時】[ターンに1回]名称に「アグモン」/「グレイモン」を含む黄の自分のデジモンがいるなら、ターン終了まで、自分の「大門大」1体はデジモン・DP6000としても扱い、≪速攻≫を得て、進化できない。その後、自分のデジモン1体でアタックできる。",
                "【我方回合結束時】［每回合1次］若場上存在我方名稱包含「亞古獸」/「暴龍獸」黃色的數碼寶貝，在回合結束前，我方1隻「大門大」也視為數碼寶貝・DP6000、獲得《速攻》、無法進化。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合结束时】[每回合1次]若我方场上存在名称中包含“亚古兽”/“暴龙兽”的黄色数码宝贝，则直到回合结束为止，我方场上的1张“大门大”也视为数码宝贝·DP6000，并获得《速攻》效果，且无法进化。此后，可以用我方的1只数码宝贝进行攻击。",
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
                "[Your Turn] When this Tamer suspends, ＜Draw 1＞. Then, 1 of your Digimon may digivolve into a yellow Digimon card with [Greymon] in its name in the hand with the digivolution cost reduced by 3.",
                "【自分のターン】このテイマーがレストしたとき、≪1ドロー≫。その後、自分のデジモン1体を手札の名称に「グレイモン」を含む黄のデジモンカードに支払う進化コスト-3で進化できる。",
                "【我方回合】此馴獸師休息時，《1抽》。之後，我方1隻數碼寶貝可以耗費進化消耗值-3進化成手牌中名稱包含「暴龍獸」黃色的數碼寶貝卡。",
                "【我方的回合】当此驯兽师转换为休息状态时，《抽1张卡》。此后，可以将我方1只数码宝贝以需支付的进化费用-3进化成手牌中的名称中包含“暴龙兽”的黄色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_self_suspended(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_your_turn(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow [Agumon]-named Digimon — the box2 gate AND the box1 digivolve host.
    static AGU: CardDef = CardDef {
        number: "T-AGU",
        name: "Testアグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The yellow [Greymon] hand card (line: yellow Lv.3, cost 5 → pays 2 at −3).
    static YGREY: CardDef = CardDef {
        number: "T-YGREY",
        name: "Testグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A BLUE [Greymon] — the colour filter must exclude it from the box1 offer.
    static BGREY: CardDef = CardDef {
        number: "T-BGREY",
        name: "TestBlueグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // [Main]: suspend the Tamer at iid 1 (the BT12-092 driver — an Op::Suspend fires
    // WhenSuspended). RED so it is never a box1 digivolve host for the yellow-source line.
    static SUS: CardDef = CardDef {
        number: "T-SUSA",
        name: "Testsusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A RED [Agumon] name (colour fails) and a yellow non-[Agumon]/[Greymon] name (name fails):
    // colour and name must hold on the SAME Digimon for the box2 gate.
    static REDAGU: CardDef = CardDef {
        number: "T-RAGU",
        name: "TestRedアグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YPLAIN: CardDef = CardDef {
        number: "T-YPLN",
        name: "TestPlainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A second, plainly-named [Marcus Damon] — makes the Q6111 mandatory pick a real prompt.
    static MARC2: CardDef = CardDef {
        number: "T-MRC2",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILB",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // The security-test attacker.
    static ATK: CardDef = CardDef {
        number: "T-ATKR",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &AGU, &YGREY, &BGREY, &SUS, &REDAGU, &YPLAIN, &MARC2, &FILL, &ATK,
        ])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g
    }

    // box1: suspending this Tamer draws 1 (mandatory), then the gated digivolve puts the yellow
    // [Greymon] on the Agumon host paying 5 − 3 = 2. The blue [Greymon] is never offered.
    #[test]
    fn suspend_draws_then_digivolves_yellow_greymon_discounted() {
        let reg = registry();
        let mut g = base();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["AD1-021"]));
        g.players[0].battle.push(inst(2, &["T-AGU"]));
        g.players[0].battle.push(inst(3, &["T-SUSA"]));
        g.players[0].hand = vec!["T-FILB".into(), "T-BGREY".into()];
        g.players[0].deck = vec!["T-FILB".into(); 3];
        g.players[0].deck.push("T-YGREY".into());
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut seen: Vec<&str> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon {
                    options, min: 0, ..
                } => {
                    assert_eq!(label.as_ref(), Some(HOST_PICK.text()));
                    seen.push("host");
                    assert_eq!(
                        options,
                        vec![2],
                        "only the yellow Lv.3 is a line-legal host"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(label.as_ref(), Some(INTO_PICK.text()));
                    seen.push("into");
                    assert_eq!(
                        options,
                        vec!["T-YGREY".to_string()],
                        "the blue [Greymon] fails the yellow filter"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(
            seen,
            vec!["host", "into"],
            "one optional host selection, then target"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-YGREY"),
            "the host digivolved into the yellow [Greymon]"
        );
        assert_eq!(c.memory, 8, "digivolution cost 5 paid at −3 (10 − 2 = 8)");
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "＜Draw 1＞ + the §8-1-3 digivolve draw"
        );
        assert_eq!(c.players[0].hand.len(), 3);
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BGREY".to_string()),
            "the blue one stayed"
        );
    }

    // box2 (Q6102): with a yellow [Agumon] in play the end of turn treats this PLAYED-THIS-TURN
    // Tamer as a 6000 DP Digimon with ＜Rush＞ — and Rush is exactly what lets it attack (the
    // security check lands). Its declaration suspend also fires box1's mandatory ＜Draw 1＞.
    #[test]
    fn end_of_turn_treats_marcus_and_rush_attacks_security() {
        let reg = registry();
        let mut g = base();
        g.memory = 0; // Pass ends the turn → the [End of Your Turn] window
        let mut marcus = inst(1, &["AD1-021"]);
        marcus.played_this_turn = true; // the Q6102 sickness case — only ＜Rush＞ waives it
        marcus.entered_turn = 3;
        g.players[0].battle.push(marcus);
        g.players[0].battle.push(inst(2, &["T-AGU"]));
        g.players[0].deck = vec!["T-FILB".into(); 3]; // box1's ＜Draw 1＞ on the declare suspend
        g.players[1].security = vec!["T-FILB".into()];
        g.players[1].deck = vec!["T-FILB".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label == Some(MARCUS_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(label.as_ref(), Some(ATTACKER_PICK.text()));
                    assert!(options.contains(&1), "the treated Marcus is in the pool");
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // The Any-scope target offer: mode 0 = decline, mode 1 = the player.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the treated 6000 DP Marcus attacked with ＜Rush＞ despite being played this turn"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the attack suspended it on declare"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "6000 DP beat the 2000 DP security Digimon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the Agumon did not attack"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "box1's mandatory ＜Draw 1＞ fired on the declaration suspend"
        );
        assert_eq!(c.turn, 1, "the turn then handed over");
    }

    // The box2 gate needs colour AND name on the SAME Digimon: a red [Agumon] plus a yellow
    // non-[Agumon]/[Greymon] do not cause treatment; the independent attack remains optional.
    #[test]
    fn end_of_turn_without_yellow_agumon_still_offers_independent_attack() {
        let reg = registry();
        let mut g = base();
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["AD1-021"]));
        g.players[0].battle.push(inst(2, &["T-RAGU"]));
        g.players[0].battle.push(inst(3, &["T-YPLN"]));
        g.players[1].security = vec!["T-FILB".into()];
        g.players[1].deck = vec!["T-FILB".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Pass),
            StepResult::AwaitDecision,
            "the failed treatment condition does not gate the independent attack"
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(ATTACKER_PICK.text())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 1, "no attack happened");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the Tamer never attacked"
        );
        assert_eq!(c.turn, 1);
    }

    // Q6111: the activation is mandatory — declining the post-"Then" attack still forces the
    // [Marcus Damon] pick (both copies offered, SELF included via the (Rule) alias), and the
    // [Once Per Turn] is spent: the box never re-offers within the same turn end.
    #[test]
    fn q6111_attack_declined_still_forces_the_marcus_treat() {
        let reg = registry();
        let mut g = base();
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["AD1-021"]));
        g.players[0].battle.push(inst(2, &["T-AGU"]));
        g.players[0].battle.push(inst(3, &["T-MRC2"]));
        g.players[1].security = vec!["T-FILB".into()];
        g.players[1].deck = vec!["T-FILB".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut marcus_picks = 0;
        let mut gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&MARCUS_PICK) =>
                {
                    assert_eq!(label.as_ref(), Some(MARCUS_PICK.text()));
                    marcus_picks += 1;
                    assert_eq!(
                        options,
                        vec![1, 3],
                        "both [Marcus Damon]s — SELF via the alias"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    assert_eq!(label.as_ref(), Some(ATTACKER_PICK.text()));
                    gates += 1;
                    e.answer_choice(Answer::Iids(vec![])) // decline the attack half
                }
                other => panic!("attack declined — nothing else may prompt, got {other:?}"),
            };
        }
        assert_eq!(
            marcus_picks, 1,
            "the treat pick is MANDATORY once the gate holds (Q6111)"
        );
        assert_eq!(
            gates, 1,
            "the OPT key burnt — no re-offer within the turn end"
        );
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 1, "no attack happened");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "no declaration — the Tamer stayed unsuspended"
        );
        assert_eq!(c.turn, 1, "the turn ended normally");
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-ATKR"]));
        g.players[1].security = vec!["AD1-021".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["AD1-021".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
        assert!(!c.players[1].trash.iter().any(|x| x == "AD1-021"));
    }

    #[test]
    fn static_shape() {
        assert_eq!(CARD.card_type, CardType::Tamer);
        assert_eq!(CARD.colors, &[Color::Yellow, Color::Red]);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["セイバーズ"]
        );
        assert_eq!(CARD.also_named, &["大門大"]);
        assert!(
            test_name_is(&CARD, "大門大"),
            "the (Rule) alias resolves via §A7 name_is"
        );
        assert_eq!(CARD.effects.len(), 3);
        assert!(matches!(CARD.effects[0].when, When::WhenSuspended));
        assert!(!(CARD.effects[0].uses_per_turn == 1));
        assert!(matches!(CARD.effects[1].when, When::EndOfTurn));
        assert!(
            (CARD.effects[1].uses_per_turn == 1),
            "[End of Your Turn] is [Once Per Turn]"
        );
    }
}
