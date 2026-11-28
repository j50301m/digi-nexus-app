//! EX12-044 Angewomon（エンジェウーモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Archangel]/[NSp]/[VB].
//! Digivolve (standard): Yellow Lv.4: Cost 3.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[NSp]/[VB] trait: Cost 3
//!   [DNA Digivolve] Yellow/blue Lv.4 + green/black Lv.4: Cost 0
//! [Effect]
//!   [On Play] [When Digivolving] [When Attacking] 1 of your opponent's Digimon gets -4000 DP
//!     for the turn.
//!   [When Attacking] If this Digimon's stack has 2 or more same-level cards, it may digivolve
//!     into an [Angel], [Holy Dragon], [Three Great Angels], [NSp] or [VB] trait Digimon card in
//!     the hand with the cost reduced by 2.
//! [Inherited]
//!   ＜Decode (Lv.4 or lower w/[Holy Beast]/[NSp]/[VB] trait)＞ (When this Digimon would leave the
//!   battle area other than in battle, you may play 1 specified Digimon card from its
//!   digivolution cards without paying the cost.)
//! [Security] (none)
//!
//! References: Q6808, §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_044::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex12_044::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex12_044::DIGIVOLVE_PICK;

/// box2's digivolve-target traits (exact trait match, any one qualifies).
const TARGET_TRAITS: &[&crate::TraitRef] = &[
    &crate::card_query::catalog::ex12_044::TRAIT_EXACT_1,
    &crate::card_query::catalog::ex12_044::TRAIT_EXACT_2,
    &crate::card_query::catalog::ex12_044::TRAIT_EXACT_3,
    &crate::card_query::catalog::ex12_044::TRAIT_EXACT_4,
    &crate::card_query::catalog::ex12_044::TRAIT_EXACT_5,
];

/// ＜Decode (Lv.4 or lower w/[Holy Beast]/[NSp]/[VB] trait)＞ — inherited only.
static DEC: DecodeSpec = DecodeSpec {
    traits: &["聖獣型", "NSp", "VB"],
    level: Some(4),
    level_or_lower: true,
    ..DecodeSpec::EMPTY
};

/// box1 (all three timings): 1 opponent Digimon gets -4000 DP for the turn (mandatory).
fn debuff_one_opponent(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -4000,
        duration: Duration::ThisTurn,
    }]))
}

/// box2 `[When Attacking]`: with a Q6808 same-level pair in the stack, may digivolve into a
/// five-trait Digimon card in hand at cost −2.
fn attacking_may_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !stack_has_same_level_pair(ctx.game, ctx.registry, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    // Hand candidates: a Digimon card with any of the five traits this Digimon may digivolve
    // into (the op re-validates line + memory).
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::ex12_044::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| {
                d.printed_card_type() == CardType::Digimon
                    && TARGET_TRAITS.iter().any(|query| query.matches(&d))
            },
        )
        .into_iter()
        .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pick) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(hand_index) = cands.get(pick).map(|(i, _)| *i) else {
            return Ok(Outcome::Nothing);
        };
        // §2-3-5-2: the −2 belongs to THIS digivolution's cost; it rides the operation and cannot
        // leak to a later digivolution when this one is barred.
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::ex12_044::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-044",
    name: "エンジェウーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::ARCHANGEL,
        crate::TypeTrait::NSP,
        crate::TypeTrait::VB,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.4 w/[NSp]/[VB] trait" — one trait line per alternative, no colour gate.
        DigivolveReq {
            traits: &["NSp"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["VB"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    // "[DNA] Yellow/blue Lv.4 + green/black Lv.4: Cost 0" — one line per colour combination.
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            cost: 0,
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【登場時】【進化時】【アタック時】ターン終了まで、相手のデジモン1体をDP-4000。",
                "【登場時】【進化時】【攻擊時】在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【登场时】【进化时】【攻击时】直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If this Digimon's stack has 2 or more same-level cards, it may digivolve into an [Angel], [Holy Dragon], [Three Great Angels], [NSp] or [VB] trait Digimon card in the hand with the cost reduced by 2.",
                "【アタック時】このデジモンにLv.の同じカードが2枚以上重ねられているなら、このデジモンを手札の特徴「天使型」/「聖竜型」/「三大天使」/「NSp」/「VB」を持つデジモンカードに支払うコスト-2で進化できる。",
                "【攻擊時】若疊放在此數碼寶貝、相同Lv.的卡片有2張以上，此數碼寶貝可以耗費消耗值-2進化成手牌中擁有「天使型」/「聖龍型」/「三大天使」/「NSp」/「VB」特徵的數碼寶貝卡。",
                "【攻击时】若此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则可以将此数码宝贝以需支付的费用-2进化成手牌中拥有“天使型”/“圣龙型”/“三大天使”/“NSp”/“VB”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_one_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| attacking_may_digivolve(ctx),
            },
        ),
    ],
    inherited_decode: &[&DEC],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    static FOE: CardDef = CardDef {
        number: "T-FOE44",
        name: "T-FOE44",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A Lv.5 under-card — with the Lv.5 top it forms the Q6808 same-level pair.
    static L5U: CardDef = CardDef {
        number: "T-L5U44",
        name: "T-L5U44",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.4 under-card — no pair with the Lv.5 top.
    static L4U: CardDef = CardDef {
        number: "T-L4U44",
        name: "T-L4U44",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The Lv.6 [Angel] hand target with a Yellow Lv.5 printed line (cost 4 → −2 = 2).
    static ANGEL6: CardDef = CardDef {
        number: "T-ANGEL644",
        name: "T-ANGEL644",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::ANGEL],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A weak security Digimon (loses the §13-1-8-3 security battle).
    static SEC: CardDef = CardDef {
        number: "T-SEC44",
        name: "T-SEC44",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL44",
        name: "T-FILL44",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FOE, &L5U, &L4U, &ANGEL6, &SEC, &FILL])
    }

    #[test]
    fn data_lines() {
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "the Yellow standard line + the NSp/VB SDC alternatives"
        );
        assert_eq!(CARD.dna.len(), 4, "2×2 DNA colour combinations");
        assert_eq!(CARD.inherited_decode.len(), 1, "the inherited ＜Decode＞");
        assert_eq!(DEC.traits, &["聖獣型", "NSp", "VB"]);
        assert_eq!(DEC.level, Some(4));
        assert!(DEC.level_or_lower);
    }

    // [On Play]: the mandatory -4000 DP debuff, for the turn.
    #[test]
    fn on_play_debuffs_minus_4000_for_the_turn() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-044".into()];
        g.players[1].battle.push(inst(10, &["T-FOE44"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the debuff pick pauses"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 5000, "9000 - 4000");
        let hit = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            hit.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-4000))
                    && matches!(b.duration, crate::DurationData::ThisTurn)),
            "\"for the turn\" = ThisTurn"
        );
    }

    // [When Attacking]: box1 fires again AND box2's Q6808 pair gate opens the −2 hand digivolve
    // mid-attack.
    #[test]
    fn attack_debuffs_again_and_digivolves_at_minus_two() {
        let reg = registry();
        let mut g = game();
        g.memory = 5;
        // Lv.5 top + Lv.5 under-card = the Q6808 same-level pair.
        g.players[0].battle.push(inst(1, &["T-L5U44", "EX12-044"]));
        g.players[0].hand = vec!["T-ANGEL644".into()];
        g.players[0].deck = vec!["T-FILL44".into(); 2]; // the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FOE44"]));
        g.players[1].security = vec![SecCard::down("T-SEC44".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 8 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // box2 gate
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])), // box1 debuff pick
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000,
            "box1 fired on [When Attacking] too"
        );
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-ANGEL644"),
            "box2 digivolved mid-attack"
        );
        assert_eq!(c.memory, 3, "line cost 4 − 2 = 2 paid");
        assert!(
            c.players[1].security.is_empty(),
            "the attack proceeded (the new 11000-DP top won the security battle)"
        );
    }

    // No same-level pair → box2 never offers (only box1's debuff pick pauses).
    #[test]
    fn no_pair_no_digivolve_offer() {
        let reg = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-L4U44", "EX12-044"]));
        g.players[0].hand = vec!["T-ANGEL644".into()];
        g.players[1].battle.push(inst(10, &["T-FOE44"]));
        g.players[1].security = vec![SecCard::down("T-SEC44".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 4 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("no pair — the digivolve gate must not appear")
                }
                DecisionKind::ChooseCards { .. } => {
                    panic!("no pair — the digivolve pick must not appear")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("EX12-044"),
            "no digivolve happened"
        );
        assert_eq!(c.memory, 5, "nothing was paid");
    }
}
