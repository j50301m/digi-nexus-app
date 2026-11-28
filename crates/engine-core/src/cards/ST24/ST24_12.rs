//! ST24-12 Falcomon（ファルコモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Avian]
//! [DATA SQUAD], Vaccine.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[DATA SQUAD] trait: Cost 0
//!         [On Play] By trashing the bottom face-down card from under any of your Tamers,
//!         you may return 1 Digimon card with the [DATA SQUAD] trait from your trash to
//!         the hand.
//! Inherited: [When Attacking] [Once Per Turn] Delete 1 of your opponent's level 3 Digimon.
//! Security: (none)
//! JA effect: [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.2:コスト0
//!            【登場時】自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、
//!            自分のトラッシュから、特徴「セイバーズ」を持つデジモンカード1枚を手札に戻せる。
//! JA inherited: 【アタック時】[ターン1回]Lv.3の相手のデジモン1体を消滅させる。
//!

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_12::COST_GATE;
use crate::decision::prompt::catalog::st24_12::DELETE_LV3;
use crate::decision::prompt::catalog::st24_12::RETURN_PICK;

/// "a Digimon card with the [DATA SQUAD] trait" — the return-candidate predicate.
fn ds_digimon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::st24_12::TRAIT_EXACT_1.matches(&d)
}

// [On Play] By trashing the bottom face-down card from under any of your Tamers, you may
// return 1 [DATA SQUAD] trait Digimon card from your trash to the hand.
static ON_PLAY_RETURN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| return_ds_digimon_from_trash(ctx)),
});

/// Step 2: "return 1 [DATA SQUAD] trait Digimon card from your trash to the hand" — over the trash
/// as it stands after the cost (a mandatory pick; the return simply whiffs when the trash holds
/// none, §1-3-2).
fn return_ds_digimon_from_trash(ctx: &Ctx) -> RunResult {
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(ds_digimon_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&(idx, _)) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
        .first()
        .and_then(|&j| cands.get(j))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: ctx.controller,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

// Inherited [When Attacking] [Once Per Turn]: delete 1 of your opponent's level 3 Digimon
// (mandatory; auto-noop without a candidate).
fn inherited_delete_lv3(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &DELETE_LV3,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST24-12",
    name: "ファルコモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition]: Lv.2 w/[DATA SQUAD] trait: Cost 0 (colourless).
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["セイバーズ"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::AVIAN, crate::TypeTrait::DATA_SQUAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's level 3 Digimon.",
                "【アタック時】[ターン1回]Lv.3の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻Lv.3的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只Lv.3的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing the bottom face-down card from under any of your Tamers, you may return 1 Digimon card with the [DATA SQUAD] trait from your trash to the hand.",
                "【登場時】自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、自分のトラッシュから、特徴「セイバーズ」を持つデジモンカード1枚を手札に戻せる。",
                "【登場時】從最下面廢除1張我方馴獸師下面背面朝上的卡片，從我方廢卡區中，可將1張擁有「拯救隊」特徵的數碼寶貝卡放回手牌。",
                "【登场时】可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以从我方的废弃区中，将1张拥有“拯救队”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_RETURN_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_delete_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [DATA SQUAD] Digimon card — the return target.
    static DS3: CardDef = CardDef {
        number: "T-DS3",
        name: "DSthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A plain (non-DS) card for stores / trash filler.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // YOUR Tamer with a face-down store.
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.4 top so Falcomon can sit as an inherited card.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 (NOT a delete candidate).
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DS3, &PLAIN, &TAMER, &TOP, &OPP4])
    }

    fn game_with_store(stored: &[&str], trash: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        let mut tamer = inst(5, &["T-TAM"]);
        tamer.set_stored_facedown(stored.iter().map(|c| c.to_string()).collect());
        g.players[0].battle.push(tamer);
        g.players[0].trash = trash
            .iter()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g.players[0].hand = vec!["ST24-12".into()];
        g
    }

    // Paying the cost (a non-DS stored card) returns the [DATA SQUAD] Digimon already in
    // the trash; the stored card itself lands in the trash.
    #[test]
    fn on_play_pays_cost_and_returns_ds_from_trash() {
        let reg = registry();
        let g = game_with_store(&["T-PLAIN"], &["T-DS3"]);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.processing_label.clone()),
            Some(COST_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DS3"),
            "the [DATA SQUAD] Digimon returned to the hand"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLAIN".to_string()],
            "the stored card was trashed as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "the store was emptied"
        );
        assert_eq!(c.memory, 10 - 3, "paid the play cost 3");
    }

    // The return reads the trash the cost produced: starting from an EMPTY trash, the stored card
    // the cost just trashed is the return candidate.
    #[test]
    fn just_trashed_stored_card_is_a_return_candidate() {
        let reg = registry();
        let g = game_with_store(&["T-DS3"], &[]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.processing_label.clone()),
            Some(COST_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DS3"),
            "the cost-trashed card was returned from the trash"
        );
        assert!(c.players[0].trash.is_empty(), "trashed, then returned");
    }

    // E-3: nothing eligible is visible (the trash and every stored bottom card are
    // non-DS), but the stored card is FACE DOWN — so the gate is still offered (skipping it
    // would leak what that card is). Declining leaves the store untouched.
    #[test]
    fn hidden_cost_card_is_still_offered() {
        let reg = registry();
        let g = game_with_store(&["T-PLAIN"], &["T-PLAIN"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the gate is asked whenever the cost is payable"
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.processing_label.clone()),
            Some(COST_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stored_facedown().len()),
            Some(1),
            "declined — the store is untouched"
        );
    }

    // …and paying it with a non-qualifying stored card still pays (§15-7-5/§1-3-2): the
    // card lands in the trash, and the return simply finds nothing.
    #[test]
    fn paying_with_a_non_qualifying_stored_card_returns_nothing() {
        let reg = registry();
        let g = game_with_store(&["T-PLAIN"], &["T-PLAIN"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLAIN".to_string(), "T-PLAIN".to_string()],
            "the cost card joined the trash; nothing was returned"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-PLAIN"));
    }

    // §15-7-3: an unpayable cost (no stocked Tamer) ⇒ no gate, even with a trash candidate.
    #[test]
    fn no_stocked_tamer_offers_nothing() {
        let reg = registry();
        let g = game_with_store(&[], &["T-DS3"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "the cost can't be paid — no gate"
        );
        assert_eq!(e.committed().players[0].trash, vec!["T-DS3".to_string()]);
    }

    // Inherited [When Attacking]: the MANDATORY delete of an opponent Lv.3 (forced single,
    // confirmed) — here the attack target itself, so the attack then fizzles.
    #[test]
    fn inherited_attack_deletes_opponent_lv3() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["ST24-12", "T-TOP"]));
        let mut opp = inst(9, &["T-DS3"]);
        opp.suspended = true; // a legal attack target
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the mandatory delete pick");
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(DELETE_LV3.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![9])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "the Lv.3 was deleted by the effect (the attack fizzled)"
        );
        assert_eq!(c.players[1].trash, vec!["T-DS3".to_string()]);
    }

    // No opponent Lv.3 ⇒ the inherited delete is a silent no-op (the attack just resolves).
    #[test]
    fn inherited_attack_without_lv3_is_noop() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["ST24-12", "T-TOP"]));
        let mut opp = inst(9, &["T-OPP4"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(9),
            }),
            StepResult::Idle,
            "no decision — the battle resolves normally"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "the Lv.4 lost the battle (4000 vs 3000), not the effect"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = registry();
            let g = game_with_store(&["T-DS3"], &[]);
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, RETURN_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert_eq!(c.players[seat].trash, vec!["T-DS3".to_string()]);
            assert!(c.players[seat].hand.iter().all(|v| v != "T-DS3"));
        }
    }
}
