//! BT15-078 WaruSeadramon（ワルシードラモン） — Digimon / Purple / Lv.5 / DP 8000 / play 8 / digivolve Purple 3 from Lv.4
//!   / Ultimate / Virus / [Aquatic].
//! Effect: [All Turns] [Once Per Turn] When an effect plays an opponent's Digimon, until the end of
//!           their turn, all of their Digimon gain "[On Deletion] Lose 1 memory."
//!         [When Attacking] Your opponent plays 1 level 4 or lower Digimon card from their trash
//!           suspended without paying the cost. [On Play] effects on Digimon played by this effect
//!           don't activate. Then, you may switch the target of attack to that Digimon.
//! Inherited: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon, it performs
//!           any security checks it normally would.)
//! Security: (none)
//! Q&A: Q2570 — if the opponent has no level-4-or-lower Digimon in their trash, nothing is played, you
//!   can't switch, and the attack continues against the declared target. Q2571 — the [All Turns] effect
//!   does NOT activate when an effect plays an opponent's Digimon into the breeding area. Q2572 — the
//!   [All Turns] effect DOES activate when one of YOUR effects plays an opponent's Digimon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_078::OPP_PLAY_PICK;
use crate::decision::prompt::catalog::bt15_078::SWITCH_GATE;

/// effect[0] `[All Turns][OPT]`: an effect played an OPPONENT's Digimon → all of their field Digimon
/// gain the granted "[On Deletion] Lose 1 memory" until the end of their turn.
fn on_opponent_played_by_effect(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let CardPlayFacts { player, .. } = play.receipt();
        if *player == ctx.controller {
            return false; // "an OPPONENT's Digimon"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: Some((CARD.number.to_string(), 2)),
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

/// effect[1] `[When Attacking]`: the opponent plays 1 Lv≤4 Digimon from their trash suspended + free
/// (no [On Play]); then you may switch the attack target to it (Q2570 — only if something was played).
fn when_attacking(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // Eligible trash candidates: the OPPONENT's level-4-or-lower DIGIMON cards. Empty → Q2570 (no play,
    // no switch, attack continues against the declared target).
    let has_eligible = ctx.game.trash(opp).iter().any(|c| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
        })
    });
    if !has_eligible {
        return Ok(Outcome::Nothing);
    }
    // The OPPONENT chooses which Lv≤4 Digimon to play from THEIR trash (their own private zone, no
    // info leak — chooser == owner). "Your opponent plays" is mandatory (not "may") given an eligible
    // card exists, so a forced 1-of pick. Returns the TRASH position (already mapped back).
    let Some(&trash_index) = ctx
        .for_play(
            opp,
            CardZone::Trash,
            ctx.pick_zone_cards_for_prompt(
                opp,
                opp,
                CardZone::Trash,
                CardFilter::any().card_type(CardType::Digimon).max_level(4),
                1,
                1,
                &OPP_PLAY_PICK,
            ),
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let play = Op::PlayCardFromZone {
        player: opp,
        zone: Zone::Trash,
        index: trash_index,
        payment: Payment::WithoutPaying,
        trigger_on_play: false, // "[On Play] effects on Digimon played by this effect don't activate"
        then_grant: None,
        enters_suspended: true, // "suspended"
    };
    // "Then, you may switch the target of attack to that Digimon." Offered only when something was
    // really played (Q2570) — the played instance is read from the step-1 report. The switch is a
    // separate optional, decided by the ATTACKER's controller.
    Ok(Outcome::then_sequence(vec![play], |ctx, applied| {
        let Some(played_iid) = applied.played().first().cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(if ctx.pick_yesno_prompt(&SWITCH_GATE)? {
            Outcome::Sequence(vec![Op::SwitchAttackTarget {
                target: AttackTarget::Digimon(played_iid),
            }])
        } else {
            Outcome::Nothing
        })
    }))
}

/// effect[2] GRANTED `[All Turns]` `When::OnDeletion`: lose 1 memory. The grant runs with `controller`
/// = the recipient's owner (the opponent), so the opponent loses the memory.
fn granted_on_deletion_lose_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-078",
    name: "ワルシードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUATIC],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Your opponent plays 1 level 4 or lower Digimon card from their trash suspended without paying the cost. [On Play] effects on Digimon played by this effect don't activate. Then, you may switch the target of attack to that Digimon.",
                "【アタック時】相手は相手のトラッシュから、Lv.4以下のデジモンカード1枚をコストを支払わずにレスト状態で登場させる。この効果で登場したデジモンの【登場時】効果は発揮しない。その後、アタックの対象をそのデジモンに変更できる。",
                "【攻擊時】對方從對方廢卡區中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可以休息狀態登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。之後，可將攻擊對象變為該數碼寶貝。",
                "【攻击时】对方从其废弃区中，不支付费用以休息状态登场1张等级不高于Lv.4的数码宝贝卡牌。通过此效果登场的数码宝贝不发动其【登场时】效果。此后，可以将攻击对象变更为该数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an effect plays an opponent's Digimon, until the end of their turn, all of their Digimon gain \"[On Deletion] Lose 1 memory.\"",
                "【お互いのターン】［ターンに1回］効果で相手のデジモンが登場したとき、相手のターン終了まで、相手のデジモン全てに「【消滅時】メモリー-1。」の効果を与える。",
                "【雙方回合】［每回合1次］對方的數碼寶貝因效果登場時，在對方回合結束前，造成對方數碼寶貝全體「【消滅時】記憶體-1。」的效果。",
                "【双方的回合】[每回合1次]当对方的数码宝贝因效果而登场时，直到对方的回合结束为止，给与对方的所有数码宝贝“【消灭时】内存值-1。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Lose 1 memory.",
                "【消滅時】メモリー-1。",
                "【消滅時】記憶體-1。",
                "【消灭时】内存值-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_played_by_effect(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion_lose_memory(ctx),
            },
        ),
    ],
    // inherited ＜Piercing＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_SMALL: CardDef = CardDef {
        number: "T-OSM",
        name: "OppSmallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OBG",
        name: "OppBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000), // Lv.6 → NOT trash-playable (level > 4)
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // An OWN-side Digimon whose [On Play] plays an OPPONENT's Digimon by effect (effect[0] test).
    static EFFECT_PLAYER: CardDef = CardDef {
        number: "T-EFP",
        name: "Effplaymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let opp = 1 - ctx.controller;
                    if ctx.game.deck_len(opp) == 0 {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: opp,
                            zone: Zone::DeckTop,
                            index: ctx.game.deck_len(opp).saturating_sub(1),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: false,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    static CLEANER: CardDef = CardDef {
        number: "T-CLEANER",
        name: "Cleaner",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let mut ops = vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }];
                    ops.extend(
                        ctx.all_digimons(crate::FilterData::your_digimon())
                            .into_iter()
                            .filter(|iid| Some(iid.clone()) != ctx.self_iid.clone())
                            .map(|iid| crate::OpData::Delete { iid }),
                    );
                    Ok(crate::OutcomeData::Sequence(ops))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn finish(e: &mut Engine<'_>, mut r: StepResult) {
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
    }

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn inherited_piercing_granted_to_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT15-078", "T-CAR"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the carrier gained ＜Piercing＞ from the buried WaruSeadramon"
        );
    }

    // effect[0]: an effect plays an OPPONENT's Digimon → all their Digimon gain the granted [On Deletion].
    #[test]
    fn all_turns_grants_on_deletion_to_all_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &EFFECT_PLAYER, &OPP_SMALL, &CLEANER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-078"], false)); // WaruSeadramon (top → effect live)
        g.players[0].hand = vec!["T-EFP".into()]; // p0 plays Effplaymon → effect-plays p1's deck top
        g.players[1].battle.push(inst(10, &["T-OSM"], false)); // an existing opponent Digimon
        g.players[1].deck = vec!["T-OSM".into()]; // the effect-played Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        // Preserve the Aura and recipients from the completed engine action above.
        // Synthesize the recipient's Main phase, memory, and hand for subsequent plays.
        let mut g = e.committed().clone();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = -10;
        g.players[1].hand = vec![
            CLEANER.number.into(),
            OPP_SMALL.number.into(),
            CLEANER.number.into(),
        ];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        finish(&mut e, r);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == CARD.number)
        );
        assert_eq!(
            e.committed().memory,
            -8,
            "both original recipients lost 1 memory"
        );
        let r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        finish(&mut e, r);
        assert_eq!(e.committed().memory, -5);
        let r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        finish(&mut e, r);
        assert_eq!(
            e.committed().memory,
            -3,
            "two later ordinary entrants each lost 1, with the granter gone"
        );
    }

    /// Both recipients are legally deleted by their own effect. Only the one affected by
    /// the opponent's timed Digimon grant can activate its granted OnDeletion.
    #[test]
    fn timed_on_deletion_capture_omits_immune_recipient_before_it_leaves() {
        static IMMUNE: CardDef = CardDef {
            number: "T-078-IMMUNE",
            name: "Immune recipient",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EFFECT_PLAYER, &OPP_SMALL, &CLEANER, &IMMUNE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[CARD.number], false));
        g.players[0].hand = vec![EFFECT_PLAYER.number.into()];
        g.players[1].battle.push(inst(10, &[IMMUNE.number], false));
        g.players[1].deck = vec![OPP_SMALL.number.into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, r);
        // Continue with the actual installed Aura, using the same recipient-turn fixture
        // as the original/late-entrant control, without injecting a grant or deleting a card.
        let mut g = e.committed().clone();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = -10;
        g.players[1].hand = vec![CLEANER.number.into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        finish(&mut e, r);
        assert_eq!(
            e.committed().players[1].trash,
            [IMMUNE.number, OPP_SMALL.number]
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card == CARD.number)
        );
        assert_eq!(
            e.committed().memory,
            -9,
            "only the nonimmune recipient loses 1"
        );
        let granted: Vec<_> = e
            .events()
            .iter()
            .filter(|event| matches!(event, ClientEvent::EffectActivated { granted: true, .. }))
            .collect();
        assert_eq!(
            granted.len(),
            1,
            "the immune recipient's grant never activates"
        );
        assert!(matches!(
            granted[0],
            ClientEvent::EffectActivated { owner: 1, .. }
        ));
    }

    // effect[1]: the opponent plays a Lv≤4 Digimon from their trash (suspended, no [On Play]); the
    // attacker switches the attack onto it.
    #[test]
    fn when_attacking_opponent_plays_from_trash_and_switch() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50; // the played-from-trash Digimon will be iid 50
        g.players[0].battle.push(inst(1, &["BT15-078"], false)); // attacker
        g.players[1].security = vec![OPP_BIG.number.into(), OPP_BIG.number.into()];
        g.players[1].trash = vec!["T-OBG".into(), "T-OSM".into()]; // a Lv.6 (no) + a Lv.3 (yes)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    // the CardFilter presents ONLY the Lv≤4 Digimon (the Lv.6 is filtered out).
                    assert!(
                        options.iter().any(|c| c == "T-OSM")
                            && !options.iter().any(|c| c == "T-OBG")
                    );
                    e.answer_choice(Answer::Indices(vec![
                        options.iter().position(|c| c == "T-OSM").unwrap(),
                    ]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // switch the attack onto it
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The Lv.3 was played from the trash (suspended), the attack switched onto it, and the 8000
        // attacker beat it in battle — so it returns to the trash (a single-card stack, deleted) while
        // the PLAYER is never hit. Security untouched proves the redirect onto the played Digimon.
        assert_eq!(
            c.players[1].security.len(),
            2,
            "attack redirected away from the player (security untouched)"
        );
        // The played Lv.3 (iid 50) was deleted in the switched battle — not lingering on the field.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 50),
            "the played Lv.3 was beaten by the 8000 attacker"
        );
    }

    // The step-1 play is BLOCKED (the opponent can't play Digimon by effects this turn —
    // the BT8-097 lock), so no instance was minted. The continuation reads `crate::AppliedData::played()`
    // (empty) instead of a predicted iid: no switch offer, no phantom retarget, the attack hits
    // the player as declared.
    #[test]
    fn blocked_play_offers_no_switch_and_attack_hits_the_player() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.cant_play_digimon_by_effect = Some(1); // the opponent's effect-plays are barred
        g.players[0].battle.push(inst(1, &["BT15-078"], false));
        g.players[1].security = vec![OPP_BIG.number.into(), OPP_BIG.number.into()];
        g.players[1].trash = vec!["T-OBG".into(), "T-OSM".into()]; // an eligible Lv.3 exists
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut any_switch_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                any_switch_gate = true;
            }
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    e.answer_choice(Answer::Indices(vec![
                        options.iter().position(|c| c == "T-OSM").unwrap(),
                    ]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    any_switch_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 50),
            "the play was blocked — no instance was minted"
        );
        assert!(
            c.players[1].trash.iter().any(|c| c == "T-OSM"),
            "the Lv.3 stayed in the trash"
        );
        assert!(
            !any_switch_gate,
            "nothing was played ⇒ no switch offer (the continuation read an empty `played()`)"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the attack hit the player as declared (1 security checked)"
        );
    }

    // Q2570: no Lv≤4 Digimon in the opponent's trash → no play, no switch, attack hits the player.
    #[test]
    fn when_attacking_no_eligible_trash_continues_to_player() {
        let reg = Registry::new(vec![&CARD, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-078"], false));
        g.players[1].security = vec![OPP_BIG.number.into(), OPP_BIG.number.into()];
        g.players[1].trash = vec!["T-OBG".into()]; // only a Lv.6 (not playable)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut any_switch_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_switch_gate = true;
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(
            !any_switch_gate,
            "no switch offer when nothing was played (Q2570)"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the attack hit the player (1 security checked)"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
