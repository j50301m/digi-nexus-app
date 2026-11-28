//! ST24-09 Sunflowmon（サンフラウモン） — Green Digimon, Lv.4, DP 5000, play cost 4, Champion, [Vegetation]
//! [DATA SQUAD], Data.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[DATA SQUAD] trait: Cost 2
//!         [On Play] [When Digivolving] You may suspend 1 of your opponent's Digimon or
//!         Tamers. Then, you may place the top card of your deck face down under any of
//!         your [DATA SQUAD] trait Tamers.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//! JA effect: [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.3:コスト2
//!            【登場時】【進化時】相手のデジモン/テイマー1体をレストできる。その後、
//!            自分のデッキの上から1枚を特徴「セイバーズ」を持つ自分のテイマーの下に
//!            裏向きで置ける。
//! JA inherited: 【お互いのターン】このデジモンをDP+1000。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_09::SUSPEND_PICK;

use crate::decision::prompt::catalog::st24_09::PLACE_TAMER_PICK;

/// YOUR battle-area Tamers with the [DATA SQUAD] trait — the placement targets.
fn your_ds_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                d.is_tamer() && crate::card_query::catalog::st24_09::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|i| i.iid())
        .collect()
}

// [On Play] [When Digivolving] You may suspend 1 of your opponent's Digimon or Tamers.
// Then (independent), you may place the top card of your deck face down under any of your
// [DATA SQUAD] trait Tamers.
fn suspend_then_store(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let suspend_cands = opponent_digimon_or_tamer(ctx);
    if !suspend_cands.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(suspend_cands, 0, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Suspend { iid: target });
    }
    if ops.is_empty() {
        store_after_first(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| store_after_first(ctx)))
    }
}

fn store_after_first(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // ja 「その後、…置ける」: independent optional follow-up — offered whether or not the
    // suspend happened. Skipped silently when the deck is empty or no [DATA SQUAD] Tamer.
    let deck_has_cards = ctx.game.deck_len(ctx.controller) > 0;
    let tamers = your_ds_tamers(ctx);
    if deck_has_cards
        && !tamers.is_empty()
        && let Some(tamer) = ctx
            .pick_from_iids_prompt(tamers, 0, 1, &PLACE_TAMER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::PlaceUnderTamerFacedownFromDeckTop { tamer });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST24-09",
    name: "サンフラウモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition]: Lv.3 w/[DATA SQUAD] trait: Cost 2 (colourless).
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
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
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::DATA_SQUAD],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] You may suspend 1 of your opponent's Digimon or Tamers. Then, you may place the top card of your deck face down under any of your [DATA SQUAD] trait Tamers.",
            "【登場時】【進化時】相手のデジモン/テイマー1体をレストできる。その後、自分のデッキの上から1枚を特徴「セイバーズ」を持つ自分のテイマーの下に裏向きで置ける。",
            "【登場時】【進化時】可使對方1隻數碼寶貝/馴獸師休息。之後，可以從我方卡組上面將1張卡片背面朝上放置在我方擁有「拯救隊」特徵的馴獸師下面。",
            "【登场时】【进化时】可以将对方的1只数码宝贝/驯兽师转换为休息状态。此后，可以将我方卡组最上方的1张卡牌正面朝下置于我方拥有“拯救队”特征的驯兽师最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_store(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_store(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // [Inherited] [All Turns] This Digimon gets +1000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_control_declining_suspension_preserves_the_independent_store() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].hand = vec!["ST24-09".into()];
            game.players[owner].deck = vec!["ST5-02".into(); 3];
            game.players[owner].battle = vec![witness::instance(2, &["ST24-14"])];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: owner,
                        idx: 0
                    }
                ),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, SUSPEND_PICK.text(), &[10, 11]);
            let decline = if matches!(
                engine.decision().unwrap().kind,
                DecisionKind::Optional { .. }
            ) {
                Answer::Optional(None)
            } else {
                Answer::Iids(vec![])
            };
            assert_eq!(
                witness::answer(&mut engine, &registry, decline),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, PLACE_TAMER_PICK.text(), &[2]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![2])),
                StepResult::Idle
            );
            assert_eq!(engine.committed().players[owner].deck.len(), 2);
            assert_eq!(
                engine.committed().players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap()
                    .stored_facedown(),
                &["ST5-02".to_string()]
            );
            assert_eq!(engine.committed().memory.abs(), 6);
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
        }
    }

    #[test]
    fn resting_target_public_play_selects_a_rested_digimon() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].hand = vec!["ST24-09".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: owner,
                        idx: 0
                    }
                ),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, SUSPEND_PICK.text(), &[10, 11]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert_eq!(engine.committed().memory.abs(), 6);
            assert!(!engine.events().iter().any(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(10) || card.iid == Some(11))));
        }
    }

    // An opponent Tamer — the "or Tamers" half of the suspend targeting.
    static OTAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A plain opponent Digimon.
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // YOUR [DATA SQUAD] Tamer — the placement target.
    static DSTAMER: CardDef = CardDef {
        number: "T-DSTAM",
        name: "DStamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A green Lv.3 base to digivolve from.
    static G3: CardDef = CardDef {
        number: "T-G3",
        name: "Greenthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &OTAMER, &OPP, &DSTAMER, &G3])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(5, &["T-DSTAM"]));
        g.players[1].battle.push(inst(9, &["T-OTAM"]));
        g.players[0].deck = vec!["T-D1".into(), "T-D2".into()];
        g
    }

    // [On Play], both halves accepted: the opponent's TAMER is suspended (Op::Suspend has
    // no card-type gate) and the deck top is stored under the [DATA SQUAD] Tamer.
    #[test]
    fn on_play_suspends_tamer_and_stores_deck_top() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["ST24-09".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(SUSPEND_PICK.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![9])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(PLACE_TAMER_PICK.text().clone())
        );
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .unwrap()
                .stored_facedown()
                .is_empty()
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "the opponent's Tamer was suspended"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stored_facedown().to_vec()),
            Some(vec!["T-D2".to_string()]),
            "the deck TOP (Vec tail) was stored face down"
        );
        assert_eq!(c.players[0].deck, vec!["T-D1".to_string()]);
        assert_eq!(c.memory, 10 - 4, "paid the play cost 4");
    }

    // The load-bearing ja 「その後、…」 independence: DECLINING the suspend still offers
    // (and resolves) the placement.
    #[test]
    fn decline_suspend_still_offers_placement() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["ST24-09".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(PLACE_TAMER_PICK.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| !i.suspended),
            "nothing suspended"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stored_facedown().len()),
            Some(1),
            "the placement still resolved"
        );
    }

    // §1-3-3: already-suspended opponents remain eligible; placement is independent.
    #[test]
    fn all_suspended_still_offers_suspension_before_independent_placement() {
        let reg = registry();
        let mut g = base_game();
        if let Some(i) = g.players[1].battle.first_mut() {
            i.suspended = true;
        }
        g.players[0].hand = vec!["ST24-09".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(SUSPEND_PICK.text().clone())
        );
        let decline = if matches!(
            e.decision().expect("suspend pick").kind,
            DecisionKind::Optional { .. }
        ) {
            Answer::Optional(None)
        } else {
            Answer::Iids(vec![])
        };
        assert_eq!(e.answer_choice(decline), StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(PLACE_TAMER_PICK.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
    }

    // (`facedown_battle_instance_is_not_a_suspend_candidate` was deleted with `Instance::facedown`
    // round 5, user ruling U3: a field instance cannot be face down.)

    // [When Digivolving] fires the same body; the trait line of a sibling isn't needed —
    // the printed green Lv.3 line (cost 2) carries it.
    #[test]
    fn when_digivolving_fires_same_body() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G3"]));
        g.players[0].hand = vec!["ST24-09".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(SUSPEND_PICK.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![9])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "[When Digivolving] ran the suspend"
        );
        // §8-1-3 digivolve bonus draw took the deck top; nothing was stored.
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stored_facedown().is_empty())
        );
    }

    // Inherited [All Turns] +1000 DP on the host, both turns.
    #[test]
    fn inherited_dp_applies_on_both_turns() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST24-09", "T-OPP"]));
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000, "3000 + 1000");
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000, "[All Turns]");
    }
}
