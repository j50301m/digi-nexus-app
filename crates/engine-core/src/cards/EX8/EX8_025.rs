//! EX8-025 Whamon（ホエーモン） — Digimon / Blue·Black / Lv.5 / DP 8000 / play cost 8 / Ultimate / Vaccine /
//!   [Sea Animal]/[DS].
//! Digivolve: Blue/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[DS] trait: Cost 3.
//!   [DNA Digivolve] Blue Lv.4 + black/purple Lv.4: Cost 0.
//! [Effect]
//!   [On Play] [When Digivolving] You may place 1 Digimon card with the [DS] trait from your trash as
//!     this Digimon's bottom digivolution card.
//!   [End of Attack] [Once Per Turn] You may play 1 play cost 5 or lower Digimon card with the [DS]
//!     trait from this Digimon's digivolution cards without paying the cost.
//! [Inherited]
//!   [Your Turn] This Digimon's attack target can't change.
//! [Security] (none)
//!
//! Rules: §11-2-7-2/3; Q2280/Q6081 prohibit block, Raid and effect-driven target changes.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_025::PLACE_GATE;
use crate::decision::prompt::catalog::ex8_025::PLACE_PICK;
use crate::decision::prompt::catalog::ex8_025::PLAY_GATE;
use crate::decision::prompt::catalog::ex8_025::PLAY_PICK;

/// A trash card that is a [DS]-trait Digimon card.
fn ds_trash_digimon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex8_025::TRAIT_EXACT_1.matches(&def)
}

/// `[On Play][When Digivolving]`: you may place 1 [DS] Digimon from your trash as this Digimon's
/// bottom digivolution card.
fn place_ds_from_trash(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let trash_ds: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(ds_trash_digimon))
        .map(|(i, _)| i)
        .collect();
    if trash_ds.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = trash_ds
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        if opts.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let picked = ctx.pick_from_cards_prompt(opts, 1, 1, &PLACE_PICK)?;
        let Some(&trash_index) = picked.first().and_then(|&i| trash_ds.get(i)) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
            order: PlacementOrder::Choose,
            player: p,
            host: me,
            indices: vec![trash_index],
            below_top: false, // BOTTOM digivolution card
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// The stack positions (under the top) of `inst` that are play-cost-≤5 [DS] Digimon under-cards.
fn eligible_under_positions(ctx: &Ctx, inst: InstanceRead<'_>) -> Vec<usize> {
    inst.under_cards(ctx.registry)
        .filter(|(_, d)| {
            d.printed_card_type() == CardType::Digimon
                && d.is_play_cost_at_most(5)
                && crate::card_query::catalog::ex8_025::TRAIT_EXACT_1.matches(d)
        })
        .map(|(pos, _)| pos)
        .collect()
}

/// `[End of Attack][OPT]`: you may play 1 play-cost-≤5 [DS] Digimon under-card of THIS Digimon free.
fn end_of_attack_play_from_under(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let cands = eligible_under_positions(ctx, inst);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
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
    number: "EX8-025",
    name: "ホエーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // §4-24: the printed Blue/Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[DS] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Blue Lv.4 + black/purple Lv.4: Cost 0 — the "black/purple" right slot = two
    // separate `DnaReq` entries (a `DnaSourceSpec` carries a single colour). EX6-062 idiom.
    dna: &[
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
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(4),
            },
            cost: 0,
        },
    ],
    traits: &[crate::TypeTrait::SEA_ANIMAL, crate::TypeTrait::DS],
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
                "[On Play] [When Digivolving] You may place 1 Digimon card with the [DS] trait from your trash as this Digimon's bottom digivolution card.",
                "【登場時】【進化時】自分のトラッシュから、特徴に「DS」を持つデジモンカード1枚をこのデジモンの進化元の下に置ける。",
                "【登場時】【進化時】從我方廢卡區中，可將1張擁有「DS」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面。",
                "【登场时】【进化时】可以从我方的废弃区中，将1张拥有“DS”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] You may play 1 play cost 5 or lower Digimon card with the [DS] trait from this Digimon's digivolution cards without paying the cost.",
                "【アタック終了時】[ターンに1回]このデジモンの進化元から、特徴に「DS」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊結束時】［每回合1次］從此數碼寶貝的進化元中，1張擁有「DS」特徵登場消耗值5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击结束时】[每回合1次]可以从此数码宝贝的进化源中，不支付费用登场1张拥有“DS”特征且登场费用不高于5的数码宝贝卡牌。",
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
                run: |ctx| place_ds_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_ds_from_trash(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_attack_play_from_under(ctx),
            },
        ),
    ],
    // The printed `[Inherited] [Your Turn] This Digimon's attack target can't change`
    // box, in the one shared spelling (§11-2-7-2/3, Q6081 — bars EVERY switch, not just a block).
    persistent: &[INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue Lv.4 base to digivolve Whamon from.
    static B4: CardDef = CardDef {
        number: "T-B4",
        name: "Bluefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [DS] Lv.3 Digimon in the trash / as an under-card (play cost 3 ≤ 5).
    static DS3: CardDef = CardDef {
        number: "T-DS3",
        name: "Dsthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A NON-[DS] Digimon (never an eligible under-card / trash source).
    static PLAIN3: CardDef = CardDef {
        number: "T-P3",
        name: "Plainthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A high-cost [DS] Digimon (play cost 6 > 5) — NOT eligible for the End of Attack play.
    static DS6: CardDef = CardDef {
        number: "T-DS6",
        name: "Dssixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A blue Lv.6 host so Whamon's inherited box is live (buried).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [On Play]: place a [DS] Digimon from the trash as the BOTTOM digivolution card (gate yes → pick).
    #[test]
    fn on_play_places_ds_from_trash_as_bottom() {
        let reg = Registry::new(vec![&CARD, &B4, &DS3, &PLAIN3]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-025".into()];
        g.players[0].battle.push(inst(1, &["T-B4"])); // a Lv.4 base to digivolve onto
        g.players[0].trash = vec!["T-P3".into(), "T-DS3".into()]; // one [DS] (index 1), one plain
        // Digivolve Whamon onto the Lv.4 base to fire [When Digivolving].
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-DS3"),
            "the [DS] trash card became the BOTTOM digivolution card"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-DS3"),
            "the [DS] card left the trash"
        );
    }

    // Box coverage: effect[0], the actual `[On Play]` box — the sibling above is named
    // "on_play" but drives `Action::Digivolve`, so only effect[1] ever ran.
    #[test]
    fn on_play_from_hand_places_ds_from_trash_as_bottom() {
        let reg = Registry::new(vec![&CARD, &DS3, &PLAIN3]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-025".into()];
        g.players[0].trash = vec!["T-P3".into(), "T-DS3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the sole [DS] trash candidate
            ],
        );
        let c = e.committed();
        let whamon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX8-025"))
            .expect("Whamon on the field");
        assert_eq!(
            whamon.stack_bottom().map(String::as_str),
            Some("T-DS3"),
            "the [DS] trash card became the BOTTOM digivolution card"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-DS3"),
            "the [DS] card left the trash"
        );
        assert_eq!(c.memory, 10 - 8, "the play cost was paid");
    }

    // Box coverage: the inherited `[Your Turn]` "attack target can't change" — the carrier attacks
    // the player and the opponent's ＜Blocker＞ is refused the switch, so it never suspends
    // (§12-1-1 block IS a target switch; the offer is withheld so no blocker pays the §12-1-7 cost).
    #[test]
    fn inherited_lock_suppresses_blocker() {
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK25",
            name: "Blockmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(4),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &BLOCKER, &FILL]);
        let mut g = base_game();
        // Whamon buried under a Lv.6 top → only the INHERITED box is live.
        g.players[0].battle.push(inst(1, &["EX8-025", "T-HOST"]));
        g.players[1].battle.push(inst(2, &["T-BLK25"]));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the ＜Blocker＞ never suspended (the block was barred by the attack-target lock)"
        );
    }

    // [On Play] gate: with no [DS] Digimon in the trash, the whole effect is skipped (no prompt).
    #[test]
    fn on_play_skips_without_ds_trash() {
        let reg = Registry::new(vec![&CARD, &B4, &PLAIN3]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-025".into()];
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].trash = vec!["T-P3".into()]; // no [DS] Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        // Whamon is on top with only its base under it — nothing placed from the empty [DS] trash.
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-B4", "EX8-025"],
            "no trash placement occurred"
        );
    }

    // [End of Attack][OPT]: play a play-cost-≤5 [DS] under-card of THIS Digimon for free; the cost-6
    // [DS] under-card is NOT eligible. Revert-proof for the play-cost≤5 filter.
    #[test]
    fn end_of_attack_plays_le5_ds_under_card() {
        let reg = Registry::new(vec![&CARD, &DS3, &DS6, &FILL]);
        let mut g = base_game();
        g.next_iid = 20;
        // Whamon (iid 1) is the ON-TOP attacker: its [End of Attack] is a TOP printed effect, so Whamon
        // must be on top. Its under-cards: a cost-3 [DS] (eligible) and a cost-6 [DS] (not eligible).
        g.players[0]
            .battle
            .push(inst(1, &["T-DS6", "T-DS3", "EX8-025"]));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Exactly one eligible under-card (T-DS3, cost 3); T-DS6 (cost 6) is filtered out.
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
                .any(|i| i.stack() == vec!["T-DS3".to_string()]),
            "the cost-3 [DS] under-card was played as a new Digimon"
        );
        // The cost-6 [DS] card stays under Whamon (never eligible).
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            host.stack().contains(&"T-DS6".to_string()),
            "the cost-6 [DS] under-card was NOT played (play cost > 5)"
        );
    }

    // Inherited [Your Turn] "attack target can't change": a CONTINUOUS persistent on
    // the carrier, live only on the controller's turn. `inherited_lock_suppresses_blocker` above
    // covers the battle behaviour; this pins the `[Your Turn]` bracket — the retired
    // `[When Attacking]` wiring emitted the op unconditionally, ignoring whose turn it was.
    #[test]
    fn inherited_lock_is_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-025", "T-HOST"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "[Your Turn] the §11-2-7-2/3 attack-target lock is live"
        );
        g.turn = 1; // opponent's turn → [Your Turn] is inactive
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "inactive on the opponent's turn"
        );
    }
}
