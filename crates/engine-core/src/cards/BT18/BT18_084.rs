//! BT18-084 AncientSphinxmon（エンシェントスフィンクモン） — Digimon / Purple·Yellow / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Ancient Mythical Beast][Ten Warriors].
//! Digivolve: Purple·Yellow Lv.5: Cost 4.
//! Effect: [On Play] [When Digivolving] Delete 1 of your opponent's unsuspended Digimon.
//!         [All Turns] When this Digimon would leave the battle area, you may play 1 level 4 or lower
//!           Digimon card with the [Dark Animal], [Mythical Beast] or [Hybrid] trait from this Digimon's
//!           digivolution cards without paying the cost.
//! Special Play Condition: DigiXros -2: [Loweemon]/[Duskmon]×[KaiserLeomon]/[Velgrmon]
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: printed "Purple·Yellow Lv.5: Cost 4" = TWO single-colour OR lines (§4-24 DC OR-split).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_084::DELETE_PICK;
use crate::decision::prompt::catalog::bt18_084::LEAVE_GATE;
use crate::decision::prompt::catalog::bt18_084::LEAVE_PICK;

/// A Lv≤4 Digimon card with the [Dark Animal], [Mythical Beast] or [Hybrid] trait.
fn le4_qualifying_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt18_084::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt18_084::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt18_084::TRAIT_EXACT_3.matches(&d))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[All Turns]` self-leave: optionally play 1 Lv≤4 [Dark Animal]/[Mythical Beast]/[Hybrid] Digimon
/// from THIS Digimon's digivolution cards for free.
fn would_leave_self(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let mut idxs: Vec<usize> = Vec::new();

    for (pos, d) in inst.under_cards(ctx.registry) {
        if le4_qualifying_digimon(d) {
            idxs.push(pos);
        }
    }
    if idxs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LEAVE_GATE, |ctx| {
        let locations: Vec<_> = idxs
            .iter()
            .map(|&position| (me.clone(), position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &LEAVE_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-084",
    name: "エンシェントスフィンクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed Purple·Yellow Lv.5 cost-4 = TWO single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ANCIENT_MYTHICAL_BEAST,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    digixros: &[XrosReq {
        materials: &[
            // 「レーベモン」 OR 「ダスクモン」 — a bare-bracket OR-set.
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["レーベモン", "ダスクモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            // [KaiserLeomon] OR [Velgrmon].
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["カイザーレオモン", "ベルグモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's unsuspended Digimon.",
                "【登場時】【進化時】アクティブ状態の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻活動狀態的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, you may play 1 level 4 or lower Digimon card with the [Dark Animal], [Mythical Beast] or [Hybrid] trait from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、特徴に「魔獣型」/「幻獣型」/「ハイブリッド体」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，1張擁有「魔獸型」/「幻獸型」/「混合體」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝进化源中，不支付费用登场1张拥有“魔兽型”/“幻兽型”/“混合体”特征且等级不高于Lv.4的数码宝贝卡牌。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_UNSUS: CardDef = CardDef {
        number: "T-OU",
        name: "OppUnsusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Hybrid] Digimon (a playable under-card on leave).
    static HYBRID4: CardDef = CardDef {
        number: "T-H4",
        name: "レーベモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(20),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn dual_colour_digivolve_and_digixros() {
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors.len() <= 1)
        );
        let xr = &CARD.digixros[0];
        assert_eq!(xr.cost_reduction, 2);
        assert!(matches!(
            xr.materials[0].name,
            NameRequirement::Exact(["レーベモン", "ダスクモン"])
        ));
        assert!(matches!(
            xr.materials[1].name,
            NameRequirement::Exact(["カイザーレオモン", "ベルグモン"])
        ));
    }

    // [On Play]: delete 1 UNSUSPENDED opponent Digimon (a suspended one is NOT a candidate).
    #[test]
    fn deletes_unsuspended_opponent_only() {
        let reg = Registry::new(vec![&CARD, &OPP_UNSUS, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"], false)); // a Lv.5 source
        g.players[0].hand = vec!["BT18-084".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(inst(10, &["T-OU"], false)); // unsuspended → deletable
        g.players[1].battle.push(inst(11, &["T-OU"], true)); // suspended → NOT a candidate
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
                        !options.contains(&11),
                        "the suspended opponent is NOT offered"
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
            "the unsuspended opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the suspended opponent survived"
        );
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_deletes_unsuspended_opponent_only() {
        let reg = Registry::new(vec![&CARD, &OPP_UNSUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-084".into()];
        g.players[1].battle.push(inst(10, &["T-OU"], false)); // unsuspended → deletable
        g.players[1].battle.push(inst(11, &["T-OU"], true)); // suspended → NOT a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&11),
                        "the suspended opponent is NOT offered"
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
            "the unsuspended opponent was deleted by [On Play]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the suspended opponent survived"
        );
    }

    // [All Turns] self-leave: on losing a battle, play a Lv≤4 [Hybrid] under-card for free.
    #[test]
    fn on_leave_plays_under_card_free() {
        let reg = Registry::new(vec![&CARD, &HYBRID4, &SRC, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        // AncientSphinxmon (12000) over a [Hybrid] under-card; attacks a suspended 20000-DP wall → dies.
        g.players[0]
            .battle
            .push(inst(1, &["T-H4", "BT18-084"], false));
        g.players[1].battle.push(inst(10, &["T-BIG"], true)); // suspended → an attackable target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        let mut offered = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                offered = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(offered, "the on-leave play was offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-H4")),
            "the [Hybrid] under-card was played to the field for free"
        );
    }
}
