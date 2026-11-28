//! BT17-050 Parasitemon.
//! digimon; green; play cost 9; level 6; DP 4000.
//! Traits: Parasite.
//! Form: Mega. Attribute: Virus.
//! Digivolve:
//! green Lv.5: Cost 3.
//! Effect:
//! [Hand] [Main] By paying 4 cost and placing this card as 1 of your level 5 or higher Digimon's bottom digivolution card, you may suspend 1 of your opponent's Digimon and attack an opponent's Digimon with the Digimon this was placed under.＜Alliance＞[End of Attack] You may place this Digimon as 1 of your other Digimon's bottom digivolution card.
//! Inherited:
//! [All Turns] When an opponent's effect would delete this Digimon, you may play 1 [Parasitemon] from this Digimon's digivolution cards without paying the cost.[Your Turn] This Digimon gets +3000 DP.
//! Security:
//! None.

use crate::card_query::catalog::bt17_050 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_050::MAIN_GATE;
use crate::decision::prompt::catalog::bt17_050::MAIN_HOST;

use crate::decision::prompt::catalog::bt17_050::PLAY_PARASITEMON_GATE;
use crate::decision::prompt::catalog::bt17_050::PLAY_PARASITEMON_PICK;
use crate::decision::prompt::catalog::bt17_050::SUSPEND_PICK;

/// "[Parasitemon]" — a Digimon whose name contains "Parasitemon" (alias-aware, §A7).
fn parasitemon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
}

/// The controller's battle-area Lv.5+ Digimon hosts.
fn lv5_plus_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().min_level(5))
}

/// §15-8-4: the `[Hand][Main]` is only offered when a Lv.5+ Digimon host exists (Q2803).
fn can_activate(ctx: &Ctx) -> bool {
    !lv5_plus_hosts(ctx).is_empty()
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::pay_memory(4),
        CostStep::place_hand(lv5_plus_hosts, &MAIN_HOST, false, true),
    )),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(1)) else {
            return Ok(Outcome::Nothing);
        };
        {
            // Q2804: "you may suspend 1 opponent Digimon AND attack … with the host" — both or
            // neither.
            let opp_cands = ctx.all_digimons(Filter::opponent_digimon());
            if opp_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), true, &SUSPEND_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            let ops = vec![Op::Suspend { iid: target }];
            // Q2804: the combined clause was accepted. Resolve suspension before choosing
            // the required Digimon attack; failure to suspend is not another cost gate.
            let attack = move || {
                Outcome::Sequence(vec![Op::ForceAttack {
                    attacker: host,
                    end_of_turn: false,
                    suspend: true,
                    digimon_only: true,
                }])
            };
            Ok(Outcome::then_sequence(ops, move |_, _| Ok(attack())))
        }
    }),
});

/// `[End of Attack]` ＜Alliance＞ companion: you may place THIS Digimon under 1 of your OTHER Digimon's
/// bottom digivolution cards.
fn end_of_attack_place_self(ctx: &ActivationCtx) -> RunResult {
    match place_self_under(ctx, |_| true)? {
        Some(op) => Ok(Outcome::Sequence(vec![op])),
        None => Ok(Outcome::Nothing),
    }
}

/// inherited `[All Turns]` `When::WouldBeDeletedSelf`: when an OPPONENT's effect would delete this
/// Digimon, you may play 1 [Parasitemon] from its OWN digivolution cards free.
fn inherited_would_be_deleted(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldBeDeletedSelf {
        iid,
        cause,
        by_player,
        ..
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing); // self-keyed
    }
    // "an OPPONENT's effect" — an EFFECT deletion driven by the controller's opponent (not a battle /
    // DpZero / rule leave, and not the controller's OWN effect).
    if cause != Cause::Effect || by_player != Some(1 - ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    // The [Parasitemon] digivolution cards under this dying Digimon (strictly below the active top).
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let mut idxs: Vec<usize> = Vec::new();

    for (pos, d) in inst.under_cards(ctx.registry) {
        if parasitemon(d) {
            idxs.push(pos);
        }
    }
    if idxs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_PARASITEMON_GATE, |ctx| {
        let locations: Vec<_> = idxs
            .iter()
            .map(|&position| (me.clone(), position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PARASITEMON_PICK),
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
    number: "BT17-050",
    name: "パラサイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(9),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PARASITE],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Main]",
                "［手札］【メイン】",
                "［手牌］【主要】",
                "[手牌]【主要】",
            )),
            text: PromptText::new(
                "[Hand] [Main] By paying 4 cost and placing this card as 1 of your level 5 or higher Digimon's bottom digivolution card, you may suspend 1 of your opponent's Digimon and attack an opponent's Digimon with the Digimon this was placed under.＜Alliance＞",
                "［手札］【メイン】4コスト支払い、このカードをLv.5以上の自分のデジモン1体の進化元の下に置くことで、相手のデジモン1体をレストさせ、置いたデジモンで相手のデジモンにアタックできる。≪連携≫",
                "［手牌］【主要】耗費消耗值4，將這張卡片放置在我方1隻Lv.5以上的數碼寶貝的進化元下面，使對方1隻數碼寶貝休息，並可使用放置的數碼寶貝攻擊對方的數碼寶貝。《聯手》",
                "[手牌]【主要】可支付4费用，然后将此卡牌置于我方1只Lv.5或更高等级的数码宝贝进化源最下方，并可以将对方的1只数码宝贝转换为休息状态，且用被放置了此卡牌的数码宝贝攻击对方数码宝贝。\n《联协》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] You may place this Digimon as 1 of your other Digimon's bottom digivolution card.",
                "【アタック終了時】このデジモンを他の自分のデジモン1体の進化元の下に置ける。",
                "【攻擊結束時】可將此數碼寶貝放置在我方1隻其他數碼寶貝的進化元下面。",
                "【攻击结束时】可以将此数码宝贝置于我方另1只数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When an opponent's effect would delete this Digimon, you may play 1 [Parasitemon] from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンが相手の効果で消滅するとき、このデジモンの進化元から、「パラサイモン」1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝因對方的效果消滅時，從此數碼寶貝的進化元中，1張「寄生蟲獸」不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝因对方的效果将要被消灭时，可以从此数码宝贝的进化源中，不支付费用登场1张“寄生兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_activate)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack_place_self(ctx),
            },
        ),
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_would_be_deleted(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(3000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST5: CardDef = CardDef {
        number: "T-H5",
        name: "Host5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OTHER_HOST: CardDef = CardDef {
        number: "T-OH",
        name: "Otherhostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn alliance_printed() {
        assert!(CARD.properties.contains(&Property::Alliance));
    }

    // [Hand][Main]: pay 4 + place under a Lv.5+ host; then suspend opp + attack with the host.
    #[test]
    fn hand_main_places_self_suspends_and_attacks() {
        let reg = Registry::new(vec![&CARD, &HOST5, &FOE]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 3;
            g.next_iid = 30;
            g.players[0].hand = vec!["BT17-050".into()];
            g.players[0].battle.push(inst(1, &["T-H5"], false));
            g.players[1].battle.push(inst(10, &["T-FOE"], false));
            if !accept {
                g.players[1].battle.push(inst(11, &["T-FOE"], true));
            }
            g.players[1].deck = vec!["T-FOE".into(); 3];
            g.players[1].security = vec!["T-FOE".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            });
            let mut saw_combined = false;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        if d.prompt.label.as_ref() == Some(&SUSPEND_PICK) =>
                    {
                        saw_combined = true;
                        assert_eq!(e.game().memory, -1);
                        assert_eq!(
                            e.game().players[0].battle[0]
                                .stack()
                                .first()
                                .map(String::as_str),
                            Some("BT17-050")
                        );
                        e.answer_choice(Answer::Iids(if accept { vec![10] } else { vec![] }))
                    }
                    DecisionKind::YesNo if d.prompt.label.as_ref() == Some(&MAIN_GATE) => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { options, min, .. } => {
                        assert_eq!(min, 1, "no second refusal after the combined clause");
                        if options.contains(&1) {
                            e.answer_choice(Answer::Iids(vec![1]))
                        } else {
                            assert_eq!(d.prompt.label.as_ref(), Some(SUSPEND_PICK.text()));
                            assert!(!e.game().players[1].battle[0].suspended);
                            e.answer_choice(Answer::Iids(vec![10]))
                        }
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    DecisionKind::ChooseMode { .. } => {
                        assert_eq!(d.prompt.intent, PickIntent::Breeding);
                        e.answer_choice(Answer::Number(0))
                    }
                    other => panic!("unexpected question: {other:?}"),
                };
            }
            assert!(saw_combined);
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
            assert_eq!(host.stack_bottom().map(String::as_str), Some("BT17-050"));
            assert_eq!(crate::memory_from(c, 0), -1, "paid all four across zero");
            let attacks: Vec<_> = e
                .events()
                .iter()
                .filter_map(|event| match event {
                    ClientEvent::AttackDeclared {
                        attacker,
                        target,
                        switched: false,
                        ..
                    } => Some((attacker, target)),
                    _ => None,
                })
                .collect();
            assert_eq!(attacks.len(), usize::from(accept));
            if accept {
                assert_eq!(attacks[0].0.iid, Some(1));
                assert_eq!(attacks[0].1.as_ref().and_then(|c| c.iid), Some(10));
                assert!(c.players[1].battle.is_empty());
                assert_eq!(c.players[1].trash, vec!["T-FOE"]);
            } else {
                assert!(!c.players[1].battle[0].suspended);
                assert!(!host.suspended);
            }
            assert_eq!(c.players[1].security.len(), 1);
        }
    }

    // Q2803: no Lv.5+ host → the [Hand][Main] is not activatable (no-op).
    #[test]
    fn hand_main_blocked_without_lv5_host() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-050".into()];
        g.players[0].battle.push(inst(1, &["T-FOE"], false)); // only a Lv.4 → no Lv.5+ host
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::Idle, "not activatable without a Lv.5+ host");
        assert_eq!(e.committed().players[0].hand.len(), 1, "nothing happened");
    }

    // box1 [End of Attack]: you may place this Digimon under 1 of your OTHER Digimon's bottom
    // digivolution cards.
    #[test]
    fn end_of_attack_places_self_under_other_host() {
        let reg = Registry::new(vec![&CARD, &OTHER_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-050"], false)); // the attacker
        g.players[0].battle.push(inst(2, &["T-OH"], false)); // another own Digimon (the host)
        g.players[1].security = vec![SecCard::down("T-OH".into())]; // ≥1 security so the game doesn't end
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                // Picker (min:0/max:1, a single-candidate pending effect entry).
                Answer::Iids(vec![2]),
                Answer::Optional(Some(Box::new(Answer::Iids(vec![2])))), // the host pick
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Parasitemon left the field as a standalone instance"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT17-050"),
            "placed at the host's bottom"
        );
    }

    // inherited [Your Turn] +3000 DP.
    #[test]
    fn inherited_your_turn_plus_3000() {
        let reg = Registry::new(vec![&CARD, &OTHER_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT17-050", "T-OH"], false));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000 + 3000,
            "[Your Turn] +3000 (inherited)"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000,
            "off on the opponent's turn"
        );
    }

    // inherited [All Turns]: an OPPONENT's effect would delete the host → play a buried Parasitemon.
    #[test]
    fn inherited_plays_buried_parasitemon_on_opp_effect_delete() {
        // An opponent [Main] that deletes p0's host (iid 1) by effect.
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(6),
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
        let reg = Registry::new(vec![&CARD, &OTHER_HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        // p0's host (Otherhostmon) with a Parasitemon buried (inherited box live); iid 1 = the host.
        g.players[0]
            .battle
            .push(inst(1, &["BT17-050", "T-OH"], false));
        g.players[1].battle.push(inst(21, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
            "the host was deleted by the opponent's effect"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT17-050".to_string()]),
            "the buried [Parasitemon] was played out for free"
        );
    }

    // A BATTLE deletion does NOT fire the inherited play (it scopes to an opponent's EFFECT).
    #[test]
    fn battle_deletion_does_not_fire_inherited() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(13),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OTHER_HOST, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent attacks (a BATTLE deletion, not an effect)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        let mut host = inst(1, &["BT17-050", "T-OH"], true); // suspended → attackable
        host.suspended = true;
        g.players[0].battle.push(host);
        g.players[1].battle.push(inst(2, &["T-ATK"], false)); // 15000 > 11000 → wins the battle
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !saw_gate,
            "a BATTLE deletion does not offer the opponent's-effect-only inherited play"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT17-050".to_string()]),
            "no buried Parasitemon was played (battle deletion)"
        );
    }
}
