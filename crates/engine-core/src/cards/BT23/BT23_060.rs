//! BT23-060 Machinedramon（ムゲンドラモン） — Digimon / Black·Red / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Machine]/[Zaxon]/[CS].
//! Digivolve: Black·Red Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS]
//!   trait: Cost 3.
//! [Effect]
//!   ＜Security A. +1＞ ＜Reboot＞
//!   [On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, delete 1
//!     of their Digimon with 8000 DP or less.
//!   [When Attacking] [Once Per Turn] Activate 1 [On Play] effect on a face-up [Zaxon] trait
//!     Digimon card in your security stack as an effect of this Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q5330: activation consumes [Once Per Turn] even without a face-up [Zaxon] security card.
//! Q5331 (2026/09/18): the invoked effect's optional By condition may be declined (§15-15-7-4).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_060::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt23_060::DELETE_PICK;
use crate::decision::prompt::catalog::bt23_060::SEC_PICK;

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 1＞, then delete 1 opponent Digimon ≤8000 DP.
fn dedigivolve_then_delete(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? else {
        return delete_under_cap(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve { iid: t, max: 1 }],
        |ctx, _applied| delete_under_cap(ctx),
    ))
}

/// "Then, delete 1 of their Digimon with 8000 DP or less" — the DP is read AFTER the
/// ＜De-Digivolve 1＞ (§15-8-3-7, §16-12), so a Digimon the peel brought under the cap is a
/// candidate and one whose peel was blocked is judged on the DP it kept.
fn delete_under_cap(ctx: &Ctx) -> RunResult {
    let cap = CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus());
    let Some(t) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

/// `[When Attacking][OPT]` (Q5330 mandatory): activate 1 `[On Play]` box of a face-up [Zaxon]
/// Digimon card in YOUR security stack as this Digimon's effect.
fn attack_activate_security_on_play(ctx: &Ctx) -> RunResult {
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .security_face_up(p)
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::bt23_060::TRAIT_EXACT_1.matches(&d)
                    && crate::cards::card_ex3_005::has_on_play_effect(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        // Q5330: the activation is mandatory and burns the [Once Per Turn] even with no
        // candidate — an EMPTY Ops (≠ Nothing) makes `run_effect` record the use.
        return Ok(Outcome::Sequence(Vec::new()));
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &SEC_PICK)?.first() else {
        return Ok(Outcome::Sequence(Vec::new()));
    };
    let Some(sec_index) = cands.get(pos).map(|(i, _)| *i) else {
        return Ok(Outcome::Sequence(Vec::new()));
    };
    Ok(Outcome::Sequence(vec![Op::ActivateSecurityEffectBox {
        invocation: EffectInvocation {
            as_this_effect: ctx.self_iid.clone(),

            all_boxes: false,
            under_card: None,
            optional: false,
        },
        player: p,
        sec_index,
        when: When::OnPlay,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-060",
    name: "ムゲンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Black],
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
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::ZAXON,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::SecurityAttack(1), Property::Reboot],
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
                "[On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, delete 1 of their Digimon with 8000 DP or less.",
                "【登場時】【進化時】相手のデジモン1体を≪退化1≫。その後、DP8000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化1》。之後，消滅對方1隻DP值8000以下的數碼寶貝。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化1》。此后，消灭对方1只DP不高于8000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Activate 1 [On Play] effect on a face-up [Zaxon] trait Digimon card in your security stack as an effect of this Digimon.",
                "【アタック時】[ターンに1回]自分のセキュリティの特徴に「ザクソン」を持つ表向きのデジモンカード1枚の【登場時】効果1つをこのデジモンの効果として発揮する。",
                "【攻擊時】［每回合1次］我方安全區1張擁有「ZAXON」特徵正面朝上的數碼寶貝卡中1項【登場時】效果將作為此數碼寶貝的效果發揮。",
                "【攻击时】[每回合1次]将我方安防区中1张拥有“Zaxon”特征且正面朝上的数码宝贝卡牌的1个【登场时】效果作为此数码宝贝的效果发动。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "upper-passive",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Security A. +1＞ ＜Reboot＞",
                "≪Sアタック+1≫≪再起動≫",
                "《S攻擊+1》《再起動》",
                "《安防攻击+1》《重启》",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| attack_activate_security_on_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_8K: CardDef = CardDef {
        number: "T-F8K",
        name: "Foeeightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_9K: CardDef = CardDef {
        number: "T-F9K",
        name: "Foeninemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    // A face-up-able [Zaxon] Digimon whose [On Play] draws 1 — the N3 activation canary.
    static ZAXON_SEC: CardDef = CardDef {
        number: "T-ZSEC",
        name: "Zaxonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ZAXON],
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 50;
        g
    }

    // [On Play]: ＜De-Digivolve 1＞ one opponent Digimon, then delete one with ≤8000 DP.
    #[test]
    fn on_play_dedigivolves_then_deletes_8000_or_less() {
        let reg = Registry::new(vec![&CARD, &UNDER, &FOE_8K, &FOE_9K]);
        let mut g = base();
        g.players[0].hand = vec!["BT23-060".into()];
        g.players[1].battle.push(inst(10, &["T-UND", "T-F9K"])); // 9000 DP stacked (De-Digi target)
        g.players[1].battle.push(inst(11, &["T-F8K"])); // 8000 DP (the delete target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut first_pick_done = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if !first_pick_done => {
                    // The ＜De-Digivolve 1＞ pick — both opponents are offered
                    // (solo 11 has nothing to peel, so naming it wastes the effect; the engine
                    // marks that rather than hiding it). Name the sourced iid 10.
                    assert_eq!(options, vec![10, 11]);
                    first_pick_done = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The delete pick runs on the board the peel left: iid 10 showed 9000 DP before
                    // it, and 4000 DP after, so it is a candidate too (§15-8-3-7).
                    assert_eq!(
                        options,
                        vec![10, 11],
                        "the delete sees the DP the ＜De-Digivolve 1＞ really left"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let dediged = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still present");
        assert_eq!(
            dediged.stack().len(),
            1,
            "＜De-Digivolve 1＞ trashed its top card"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-F9K"),
            "the 9000-DP top hit the trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤8000 Digimon deleted"
        );
    }

    // [When Digivolving]: the identical de-digivolve+delete body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_dedigivolves_then_deletes_8000_or_less() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &UNDER, &FOE_8K, &FOE_9K]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT23-060".into()];
        g.players[0].deck = vec!["T-UND".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-UND", "T-F9K"])); // 9000 DP stacked (De-Digi target)
        g.players[1].battle.push(inst(11, &["T-F8K"])); // 8000 DP (the delete target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut first_pick_done = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if !first_pick_done => {
                    first_pick_done = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let dediged = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still present");
        assert_eq!(
            dediged.stack().len(),
            1,
            "＜De-Digivolve 1＞ trashed its top card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤8000 Digimon deleted"
        );
    }

    // [When Attacking][OPT]: a face-up [Zaxon] Digimon security card's [On Play] box resolves as
    // this Digimon's effect (the canary draws 1).
    #[test]
    fn when_attacking_activates_face_up_zaxon_on_play() {
        let reg = Registry::new(vec![&CARD, &ZAXON_SEC, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-060"]));
        g.players[0].security = vec![SecCard::up(("T-ZSEC".to_string()).into())];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec![SecCard::down(("T-FILL".to_string()).into()); 2];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "the [Zaxon] card's [On Play] drew 1 as this Digimon's effect"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the security card stays in the stack (the box is activated, the card doesn't move)"
        );
    }

    // Q5330: with NO face-up [Zaxon] candidate the box still consumes its [Once Per Turn].
    #[test]
    fn when_attacking_burns_opt_with_zero_candidates() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-060"]));
        g.players[0].security = vec![SecCard::down(("T-FILL".to_string()).into())]; // face DOWN — no candidate
        g.players[1].security = vec![SecCard::down(("T-FILL".to_string()).into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.used_counts()
                .iter()
                .any(|((_, source, _), n)| source == "BT23-060" && *n >= 1),
            "the [Once Per Turn] was consumed even with zero candidates (Q5330)"
        );
    }
}
