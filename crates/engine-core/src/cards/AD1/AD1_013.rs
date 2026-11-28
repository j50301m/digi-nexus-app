//! AD1-013 ZeigGreymon（ジークグレイモン） — Digimon / Blue·Black / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Cyborg]/[Blue Flare].
//! Digivolve: Blue·Black Lv.5: Cost 3 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Blue Flare]/[Xros Heart] trait: Cost 3
//! Effect: ＜Reboot＞ ＜Blocker＞
//!         [On Play] [When Digivolving] Delete 1 of your opponent's Digimon with the fewest
//!           digivolution cards.
//!         [All Turns] When this Digimon would leave the battle area other than by DigiXros, you
//!           may play 1 level 5 or lower [Blue Flare] or [Xros Heart] trait Digimon card from its
//!           digivolution cards without paying the cost.
//!         (Rule) Trait: Has [Xros Heart].
//! Inherited: [All Turns] For each color in this [Blue Flare] or [Xros Heart] trait Digimon's
//!           digivolution cards, it gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q6082.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_013::DELETE_PICK;
use crate::decision::prompt::catalog::ad1_013::PLAY_GATE;
use crate::decision::prompt::catalog::ad1_013::PLAY_PICK;

/// "[Blue Flare] or [Xros Heart] trait" — the effective-trait read (rule_traits included).
fn is_bf_or_xh(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ad1_013::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ad1_013::TRAIT_EXACT_2.matches(&d)
}

/// "level 5 or lower [Blue Flare] or [Xros Heart] trait Digimon card" (a digivolution-card
/// printed def; a level-less card does not satisfy a level condition).
fn lv5_bf_or_xh_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && is_bf_or_xh(&d)
}

/// `[On Play]` / `[When Digivolving]` (mandatory): delete 1 opponent Digimon with the FEWEST
/// digivolution cards (§4-3-2 count via the canonical `digivolution_card_count`).
fn delete_fewest(ctx: &Ctx) -> RunResult {
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    let Some(min) = opp
        .iter()
        .map(|iid| digivolution_card_count(ctx.game, iid))
        .min()
    else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<Iid> = opp
        .into_iter()
        .filter(|iid| digivolution_card_count(ctx.game, iid) == min)
        .collect();
    let target = match cands.as_slice() {
        [] => return Ok(Outcome::Nothing),
        [only] => only.clone(), // the single fewest-stack Digimon — a forced pick collapses to it
        _ => match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .into_iter()
            .next()
        {
            Some(t) => t,
            None => return Ok(Outcome::Nothing),
        },
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// `[All Turns]` (`When::WouldLeaveSelf`): optionally play 1 level-5-or-lower [BF]/[XH] trait
/// Digimon card from this Digimon's digivolution cards for free; the leave is not prevented.
fn would_leave_play_one(ctx: &ActivationCtx) -> RunResult {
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
    // Qualifying digivolution cards (strictly below the active top), kept with their stack index.
    // Face-down digivolution cards have no card information (§4-7-9) — they can never qualify.
    let matching: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| lv5_bf_or_xh_digimon(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Single optional "you may play 1" — labeled gate, then a mandatory labeled pick.
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = matching
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK)?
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
    number: "AD1-013",
    name: "ジークグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::BLUE_FLARE],
    // (Rule) Trait: Has [Xros Heart] — §4-23, joins `base_traits`.
    rule_traits: &["クロスハート"],
    digivolve: &[
        // Base: Blue·Black Lv.5 Cost 3 — §4-24 two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // SDC: [Digivolve] Lv.5 w/[Blue Flare]/[Xros Heart] trait: Cost 3 — trait-OR = two lines.
        DigivolveReq {
            traits: &["ブルーフレア"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["クロスハート"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Reboot, Property::Blocker],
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with the fewest digivolution cards.",
                "【登場時】【進化時】最も進化元枚数が少ない相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻進化元卡張數最少的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只进化源张数最少的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area other than by DigiXros, you may play 1 level 5 or lower [Blue Flare] or [Xros Heart] trait Digimon card from its digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンがデジクロス以外でバトルエリアを離れるとき、このデジモンの進化元から、特徴に「ブルーフレア」/「クロスハート」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝因數碼合體以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張擁有「藍 Flare」/「Xros Heart」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝因数码合体以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张拥有“蓝色闪耀”/“Xros Heart”特征且等级不高于Lv.5的数码宝贝卡牌。",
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
                run: |ctx| delete_fewest(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_fewest(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_play_one(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| {
                let iid = pctx.self_iid.as_ref()?;
                let host_is_bf_xh = pctx
                    .this_instance()
                    .and_then(|inst| top_card_def(pctx.game, pctx.registry, inst.iid()))
                    .is_some_and(|d| is_bf_or_xh(&d));
                host_is_bf_xh
                    .then(|| pctx.count_colors(&colors_under(pctx.game, pctx.registry, iid)))
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UN",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP_A: CardDef = CardDef {
        number: "T-OA",
        name: "Oppamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_B: CardDef = CardDef {
        number: "T-OB",
        name: "Oppbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_C: CardDef = CardDef {
        number: "T-OC",
        name: "Oppcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A level-5 [Blue Flare] digivolution card — the would-leave play target.
    static BF5: CardDef = CardDef {
        number: "T-BF5",
        name: "フレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    // A level-6 [Blue Flare] card — over the level cap, must never be offered.
    static BF6: CardDef = CardDef {
        number: "T-BF6",
        name: "Bigflaremon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static BIG13: CardDef = CardDef {
        number: "T-B13",
        name: "Wallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &UNDER, &OPP_A, &OPP_B, &OPP_C, &BF5, &BF6, &BIG13,
        ])
    }

    // [On Play]: the 2-under-card Digimon is safe; the two 0-under-card Digimon tie for fewest →
    // the controller picks which one dies.
    #[test]
    fn on_play_deletes_fewest_digivolution_cards_tie_picked() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].hand = vec!["AD1-013".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-UN", "T-UN", "T-OA"], false)); // 2 digivolution cards
        g.players[1].battle.push(inst(11, &["T-OB"], false)); // 0 — tied fewest
        g.players[1].battle.push(inst(12, &["T-OC"], false)); // 0 — tied fewest
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseDigimon { options, .. }) if options.contains(&12) => {
                    e.answer_choice(Answer::Iids(vec![12]))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "the picked tied-fewest Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10)
                && c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 2-under-card Digimon and the unpicked tied one survive"
        );
        assert_eq!(c.memory, 1, "play cost 11 paid (12 → 1)");
    }

    // [When Digivolving]: digivolving via the base Blue line also fires the shared handler —
    // box #1, not [On Play]'s #0.
    #[test]
    fn when_digivolving_deletes_fewest_digivolution_cards() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "T-SRC5",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &UNDER, &OPP_B, &OPP_C]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["AD1-013".into()];
        g.players[1].battle.push(inst(11, &["T-OB"], false)); // 0 under-cards — tied fewest
        g.players[1].battle.push(inst(12, &["T-OC"], false)); // 0 under-cards — tied fewest
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseDigimon { options, .. }) if options.contains(&12) => {
                    e.answer_choice(Answer::Iids(vec![12]))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "the picked tied-fewest Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the unpicked tied one survives"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("AD1-013"));
    }

    // [All Turns] would-leave BY BATTLE DELETION (the DigiXros carve-out does not apply): play
    // the level-5 [Blue Flare] digivolution card for free; the over-level card is not offered
    // (answering position 0 plays T-BF5, proving T-BF6 was filtered out).
    #[test]
    fn would_leave_by_battle_plays_lv5_blue_flare_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(inst(1, &["T-BF6", "T-BF5", "AD1-013"], false)); // entered_turn 0 → may attack
        g.players[1].battle.push(inst(20, &["T-B13"], true)); // 13000 DP — wins the battle
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(true)),
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid != 20),
            "only the defender remains on the opponent's board"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BF5")),
            "the level-5 [Blue Flare] card was played for free on the battle deletion"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "AD1-013"),
            "ZeigGreymon itself trashed (the leave is not prevented)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BF6"),
            "the over-level under-card was not playable — it trashed with the leave"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-BF5"),
            "the played card is not in the trash"
        );
    }

    // Inherited [All Turns]: +1000 DP per distinct colour among the host's digivolution cards
    // (Red + ZeigGreymon's Blue·Black = 3), only while the host has the [BF]/[XH] trait; active
    // on BOTH turns. Also pins the (Rule) trait joining `base_traits`.
    #[test]
    fn inherited_all_turns_dp_per_distinct_under_colour_gated_on_host_trait() {
        static HOST_XH: CardDef = CardDef {
            number: "T-HX",
            name: "Xroshostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(10),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        static HOST_PLAIN: CardDef = CardDef {
            number: "T-HP",
            name: "Plainhostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(10),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &UNDER, &HOST_XH, &HOST_PLAIN]);
        let mut g = Game::new();
        g.next_iid = 100;
        // Under-cards: T-UN (Red) + AD1-013 (Blue·Black) → 3 distinct colours.
        g.players[0]
            .battle
            .push(inst(1, &["T-UN", "AD1-013", "T-HX"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-UN", "AD1-013", "T-HP"], false));
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "5000 + 3 distinct under-colours × 1000 on the [Xros Heart] host"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "[All Turns] — active on the opponent's turn too"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000,
            "no boost under a host without the [Blue Flare]/[Xros Heart] trait"
        );
        // (Rule) Trait: Has [Xros Heart] — joins the effective traits.
        assert!(CARD.rule_traits.contains(&"クロスハート"));
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "クロスハート"),
            "the (Rule) trait is visible to every trait read"
        );
    }
}
