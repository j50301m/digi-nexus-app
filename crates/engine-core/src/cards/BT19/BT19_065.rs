//! BT19-065 Machinedramon（ムゲンドラモン） — Digimon / Black·Purple / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Machine].
//! Digivolve: Black Lv.5: Cost 3 / Purple Lv.5: Cost 3 (the two single-colour OR lines of the printed
//!   "Black/Purple" cost-area requirement, §4-24 — NEVER one `&[Black,Purple]` AND line).
//! [Effect]
//!   [On Play] [When Digivolving] Delete 1 level 5 or lower Digimon.
//!   [On Deletion] You may play 1 level 5 or lower Digimon card with the [Cyborg] or [Composite] trait
//!     from your trash without paying the cost.
//!   (Rule) Trait: Has [Composite] Type.
//! [Special Play Condition] DigiXros -1: 5 Lv.5 or lower [Cyborg]/[Composite] trait Digimon cards
//!   w/different card numbers
//! [Inherited] [Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, you may
//!   change the attack target to 1 of your Digimon with the [Composite] or [Wicked God] trait.
//! [Security] (none)
//! Q&A: Q3128 — the [On Play]/[When Digivolving] delete can target YOUR OWN Digimon. Q3129 — the
//!   inherited redirect can switch the target to a Digimon that is unaffected by effects (the new
//!   target is not a "target of the effect" — only the attack is redirected).
//!
//! References: Q2254.

use crate::cards::prelude::*;

// The DigiXros slot as the four faces print it, count and 「カードナンバーの異なる」 included;
// the fields alone cannot state the "Lv.5 or lower" cap.
use crate::decision::prompt::catalog::bt19_065::DELETE_PICK;
use crate::decision::prompt::catalog::bt19_065::REDIRECT_GATE;
use crate::decision::prompt::catalog::bt19_065::REDIRECT_PICK;
use crate::decision::prompt::catalog::bt19_065::TRASH_GATE;
use crate::decision::prompt::catalog::bt19_065::XROS_HEADING;

/// A Lv≤5 Digimon with the [Cyborg] or [Composite] trait — the [On Deletion] play filter.
fn cyborg_or_composite_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && (crate::card_query::catalog::bt19_065::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt19_065::TRAIT_EXACT_2.matches(&d))
}

/// The printed "Lv.5 or lower" cap on the DigiXros material slot.
fn level_le5(d: &LiveCard<'_>) -> bool {
    d.is_level_at_most(5)
}

// [On Play] / [When Digivolving]: delete 1 Lv≤5 Digimon (either player, Q3128).
fn on_play_or_digivolve_delete(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::any_digimon().max_level(5), false, &DELETE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

// [On Deletion]: you may play 1 Lv≤5 [Cyborg]/[Composite] Digimon from your trash free.
fn on_deletion_play_from_trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], cyborg_or_composite_le5, &TRASH_GATE)
}

// Inherited [Opponent's Turn][OPT]: when an opponent's Digimon attacks, you may redirect the attack to
// 1 of your [Composite]/[Wicked God] Digimon (no cost; Q3129 the new target may be effect-immune).
fn inherited_redirect(ctx: &ActivationCtx) -> RunResult {
    // The M4 sweep already scopes this to the defending side; honour `[Opponent's Turn]` explicitly.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "1 of your Digimon with the [Composite] or [Wicked God] trait" — the redirect candidates.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                crate::card_query::catalog::bt19_065::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::bt19_065::TRAIT_EXACT_3.matches(&d)
            })
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&REDIRECT_GATE, |ctx| {
        let Some(new_target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &REDIRECT_PICK)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(new_target),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-065",
    name: "ムゲンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE],
    rule_traits: &["合成型"],
    // DigiXros -1: 5 Lv≤5 [Cyborg]/[Composite] Digimon w/different card numbers — the "Lv.5 or
    // lower" cap is the `is` predicate.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            any_traits: &["サイボーグ型", "合成型"],
            max: 5,
            is: Some(level_le5),
            heading: Some(&XROS_HEADING),
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 1,
        distinct_numbers: true,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 level 5 or lower Digimon.",
                "【登場時】【進化時】Lv.5以下のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅1隻Lv.5以下的數碼寶貝。",
                "【登场时】【进化时】消灭1只等级不高于Lv.5的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 5 or lower Digimon card with the [Cyborg] or [Composite] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「サイボーグ型」/「合成型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「生化型」/「合成型」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“改造型”/“合成型”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, you may change the attack target to 1 of your Digimon with the [Composite] or [Wicked God] trait.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象を特徴に「合成型」/「邪神型」を持つ自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為我方1隻擁有「合成型」/「邪神型」特徵的數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方1只拥有“合成型”/“邪神型”特征的数码宝贝。",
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
                run: |ctx| on_play_or_digivolve_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve_delete(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_redirect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static CYBORG5: CardDef = CardDef {
        number: "T-CYB5",
        name: "Cyborg5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A friendly [Composite] Digimon (the redirect target).
    static COMPOSITE: CardDef = CardDef {
        number: "T-CMP",
        name: "Compositemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::COMPOSITE],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Regression: the printed "Lv.5 or lower" cap on the DigiXros material slot — a Lv.6
    // [Cyborg] is NOT a legal material (revert `is: Some(level_le5)` to `is: None` → it matches →
    // this fails).
    #[test]
    fn digixros_material_cap_rejects_lv6() {
        static CYBORG6: CardDef = CardDef {
            number: "T-CYB6",
            name: "Cyborg6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            traits: &[crate::TypeTrait::CYBORG],
            ..CardDef::EMPTY
        };
        assert!(
            CARD.digixros[0].materials[0].test_matches(&LiveCard::loose(&CYBORG5)),
            "a Lv.5 [Cyborg] fills the slot"
        );
        assert!(
            !CARD.digixros[0].materials[0].test_matches(&LiveCard::loose(&CYBORG6)),
            "a Lv.6 [Cyborg] does NOT fill the Lv.5-or-lower slot"
        );
        // Engine-level: a DigiXros using the Lv.6 as one of the materials is illegal (no-op).
        let reg = Registry::new(vec![&CARD, &CYBORG5, &CYBORG6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-CYB5"]));
        g.players[0].battle.push(inst(2, &["T-CYB6"]));
        g.players[0].hand = vec!["BT19-065".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT19-065".to_string()),
            "the DigiXros with a Lv.6 material was rejected (still in hand, r={r:?})"
        );
    }

    // [On Play]: delete a Lv≤5 Digimon (a Lv.6 is NOT a legal target).
    #[test]
    fn on_play_deletes_le5_only() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-065".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"])); // Lv.5 → deletable
        g.players[1].battle.push(inst(11, &["T-OPP6"])); // Lv.6 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv≤5 are legal targets"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 survived"
        );
    }

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: same delete-Lv≤5 body, driven by a real digivolve action.
    #[test]
    fn when_digivolving_deletes_le5_only() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"])); // Lv.5 black digivolve source
        g.players[0].hand = vec!["BT19-065".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP5"])); // Lv.5 → deletable
        g.players[1].battle.push(inst(11, &["T-OPP6"])); // Lv.6 → not a target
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv≤5 are legal targets"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 was deleted via [When Digivolving]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 survived"
        );
    }

    // [On Deletion]: play a Lv≤5 [Cyborg] Digimon from the trash free.
    #[test]
    fn on_deletion_plays_cyborg_from_trash() {
        let reg = Registry::new(vec![&CARD, &CYBORG5, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-065"])); // deletion target
        g.players[0].trash = vec!["T-CYB5".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CYB5")),
            "[Cyborg] played from the trash for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-CYB5"),
            "left the trash"
        );
    }

    // Inherited [Opponent's Turn][OPT]: redirect an opponent's attack to a friendly [Composite] Digimon.
    #[test]
    fn inherited_redirects_attack_to_composite() {
        let reg = Registry::new(vec![&CARD, &COMPOSITE, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        // p0's Machinedramon buried under a [Composite] carrier (inherited box live); the [Composite]
        // carrier itself (iid 1) is the redirect target.
        g.players[0].battle.push(inst(1, &["BT19-065", "T-CMP"]));
        let mut suspended = inst(2, &["T-CMP"]); // a suspended would-be original target (DP 8000)
        suspended.suspended = true;
        g.players[0].battle.push(suspended);
        g.players[1].battle.push(inst(10, &["T-ATK"])); // p1 attacker (DP 5000)
        let mut e = Engine::new(g, &reg);
        // p1 attacks the suspended iid 2; p0's inherited box may redirect to the [Composite] iid 1.
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the redirect
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // redirect to iid 1
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // iid 1 (top = [Composite] carrier, DP 8000, with Machinedramon's inherited box buried) beats the
        // 5000 attacker → attacker gone.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker lost the redirected battle"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the redirect target (8000 DP) survived"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the original target was spared"
        );
    }
}
