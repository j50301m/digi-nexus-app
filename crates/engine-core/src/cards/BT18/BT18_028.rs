//! BT18-028 AncientMegatheriummon（エンシェントメガテリウモン） — Digimon / Blue·Red / Lv.6 / DP 11000 / play 11 /
//!   digivolve Blue·Red Lv.5 cost 3 / Mega / Data / [Ancient Animal]·[Ten Warriors].
//! [Effect] [On Play] [When Digivolving] Trash the bottom 2 digivolution cards of all of your
//!   opponent's Digimon. Until the end of their turn, none of their Digimon with no digivolution cards
//!   can suspend.
//!   [All Turns] When this Digimon would leave the battle area, you may play 1 level 4 or lower Digimon
//!   card with the [Mammal], [Ice-Snow] or [Hybrid] trait from this Digimon's digivolution cards
//!   without paying the cost.
//!   (Rule) Trait: Has [Ice-Snow] Type.
//! [Special Play Condition] DigiXros -2: [Kumamon]×[Korikakumon]
//! [Inherited] (none)
//! [Security] (none)
//! Whole-side period restrictions re-read recipients (§15-11-2-2/3).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_028::PLAY_GATE;
use crate::decision::prompt::catalog::bt18_028::PLAY_PICK;

/// "a level 4 or lower Digimon card with the [Mammal], [Ice-Snow] or [Hybrid] trait" (read on a
/// digivolution-card printed def).
fn le4_mammal_ice_hybrid(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt18_028::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt18_028::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt18_028::TRAIT_EXACT_3.matches(&d))
}

fn play_or_digivolving(ctx: &Ctx) -> RunResult {
    // "Trash the bottom 2 digivolution cards of ALL of your opponent's Digimon." — step 1.
    let ops: Vec<Op> = Simultaneous::TrashDigivolution(DigivolutionTrash::Bottom {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        count: Declared::Fixed(2),
    })
    .into_ops();
    if ops.is_empty() {
        return then_lock_bare(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_lock_bare(ctx)
    }))
}

/// "Until the end of their turn, none of their Digimon with no digivolution cards can suspend." —
fn then_lock_bare(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: 0,
        restriction: Some(Restriction::Suspend),
        max_digivolution_cards: Some(0),
        max_level: None,
        suspended: None,
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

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
        if le4_mammal_ice_hybrid(d) {
            idxs.push(pos);
        }
    }
    if idxs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = idxs
            .iter()
            .map(|&position| (me.clone(), position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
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
    number: "BT18-028",
    name: "エンシェントメガテリウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // Printed Blue·Red Lv.5 cost-3 line = two single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ANCIENT_ANIMAL,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    rule_traits: &["氷雪型"],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["チャックモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ブリザーモン"]),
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
                "[On Play] [When Digivolving] Trash the bottom 2 digivolution cards of all of your opponent's Digimon. Until the end of their turn, none of their Digimon with no digivolution cards can suspend.",
                "【登場時】【進化時】相手のデジモン全ての進化元を下から2枚破棄する。相手のターン終了まで、進化元を持たない相手のデジモン全てはレストできない。",
                "【登場時】【進化時】從下面廢除對方全數數碼寶貝的進化元卡2張。在對方回合結束前，對方未持有進化元的數碼寶貝全數無法休息。",
                "【登场时】【进化时】丢弃对方所有数码宝贝最下方的2张进化源。直到对方的回合结束为止，对方所有没有进化源的数码宝贝无法转换为休息状态。",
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
                "[All Turns] When this Digimon would leave the battle area, you may play 1 level 4 or lower Digimon card with the [Mammal], [Ice-Snow] or [Hybrid] trait from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、特徴に「哺乳類型」/「氷雪型」/「ハイブリッド体」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，1張擁有「哺乳類型」/「冰雪型」/「混合體」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张拥有“哺乳类型”/“冰雪型”/“混合体”特征且等级不高于Lv.4的数码宝贝卡牌。",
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
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_or_digivolving(ctx),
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

    static UNDER1: CardDef = CardDef {
        number: "T-U1",
        name: "Under1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER2: CardDef = CardDef {
        number: "T-U2",
        name: "Under2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A ≤Lv4 [Mammal] under-card to play on leave.
    static MAMMAL4: CardDef = CardDef {
        number: "T-M4",
        name: "Mammal4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MAMMAL],
        ..CardDef::EMPTY
    };
    static OPP_NO_DV: CardDef = CardDef {
        number: "T-OND",
        name: "OppNoDvmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] deletes iid 1 (drives AncientMegatheriummon's WouldLeaveSelf).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // §B-3b: the trash is BLOCKED, so the target still holds its digivolution cards when
    // the restriction is read — it is NOT locked. (The old pre-op prediction locked it.)
    #[test]
    fn blocked_trash_leaves_the_target_unlocked() {
        let reg = Registry::new(vec![&CARD, &UNDER1, &UNDER2, &OPP_NO_DV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT18-028".into()];
        let mut shielded = inst(10, &["T-U1", "T-U2", "T-OND"]);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(3),
            "the trash was blocked"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "it still has digivolution cards, so the suspend lock does NOT apply"
        );
    }

    // [On Play]: trash the bottom 2 dv-cards of an opponent Digimon; an opp left with no dv-cards
    // can't suspend (Q2952) — the recipient condition reads the POST-trash board.
    #[test]
    fn on_play_trashes_bottom2_and_locks_suspend() {
        let reg = Registry::new(vec![&CARD, &UNDER1, &UNDER2, &OPP_NO_DV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        // AncientMegatheriummon entering via hard play.
        g.players[0].hand = vec!["BT18-028".into()];
        // Opponent Digimon with exactly 2 dv-cards + the top → after trashing the bottom 2 it has 0 dv.
        g.players[1]
            .battle
            .push(inst(10, &["T-U1", "T-U2", "T-OND"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack().len(),
            1,
            "the bottom 2 dv-cards were trashed (only the top remains)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the now-no-dv opponent can't suspend (Q2952)"
        );
    }

    // effect[1] [When Digivolving]: same body, driven via digivolve.
    #[test]
    fn when_digivolving_trashes_bottom2_and_locks_suspend() {
        static SRC5: CardDef = CardDef {
            number: "T-S5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &UNDER1, &UNDER2, &OPP_NO_DV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT18-028".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1]
            .battle
            .push(inst(10, &["T-U1", "T-U2", "T-OND"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack().len(),
            1,
            "the bottom 2 dv-cards were trashed (only the top remains)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the now-no-dv opponent can't suspend (Q2952)"
        );
    }

    // [All Turns] WouldLeaveSelf: on deletion, play a ≤Lv4 [Mammal] dv-card free.
    #[test]
    fn would_leave_plays_mammal_under_card() {
        let reg = Registry::new(vec![&CARD, &MAMMAL4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (their deleter acts)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        // AncientMegatheriummon with a [Mammal] ≤Lv4 dv-card under it.
        g.players[0].battle.push(inst(1, &["T-M4", "BT18-028"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "AncientMegatheriummon left (deleted)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-M4")),
            "the [Mammal] dv-card was played as a new Digimon on leave"
        );
    }

    // (Rule) Trait: AncientMegatheriummon is treated as having [Ice-Snow].
    #[test]
    fn rule_trait_ice_snow() {
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "氷雪型"),
            "(Rule) Trait [Ice-Snow] is present"
        );
    }
}
