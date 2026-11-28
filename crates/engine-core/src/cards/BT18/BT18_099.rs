//! BT18-099 Fist of Athena（アージェントフィアー） — Option / Purple·Black / play cost 3.
//! Effect: While you have a Digimon with [Knightmon] in its text, you may ignore this card's color
//!           requirements.
//!         [Main] Until the end of your opponent's turn, give 1 of their Digimon "[Start of Your Main
//!           Phase] This Digimon attacks." Then, place this card in the battle area.
//!         [All Turns] When attack targets change, ＜Delay＞.
//!           ・1 of your Digimon gains ＜Piercing＞ and ＜Security A. +1＞ until the end of your turn.
//! Inherited: (none)
//! Security: [Security] You may play 1 level 5 or lower Digimon card with [Knightmon] in its text from
//!           your trash without paying the cost. Then, place this card in the battle area.
//! Q&A: Q3051 — you may give the granted attack even to a Digimon not affected by effects, but if that
//!   Digimon is unaffected at the trigger timing the granted effect won't trigger.
//!
//! - `[Security]`: you may play 1 level≤5 [Knightmon]-text Digimon from trash free, then place this
//!   card in the battle area.
//!
//! References: §16-17.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_099::DELAY_GATE;
use crate::decision::prompt::catalog::bt18_099::DELAY_PICK;
use crate::decision::prompt::catalog::bt18_099::GRANT_ATTACK_PICK;
use crate::decision::prompt::catalog::bt18_099::SEC_PLAY_GATE;
/// `color_waiver`: while the controller has a Digimon with [Knightmon] in its text on the field.
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        d.is_digimon() && crate::card_query::catalog::bt18_099::TEXT_KNIGHTMON.matches(d)
    })
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "give 1 of their Digimon '[Start of Your Main Phase] This Digimon attacks' until opp turn end"
    if let Some(t) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_ATTACK_PICK)?
    {
        ops.push(Op::GrantEffect {
            targets: vec![t],
            source: "BT18-099".to_string(),
            effect_idx: 1, // the granted "This Digimon attacks" body
            expires: Duration::UntilNextTurn,
        });
    }
    // "Then, place this card in the battle area." (unconditional — the give is a labeled pick, not a cost)
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// The GRANTED body: at the host's controller [Start of Your Main Phase], the host attacks.
fn granted_attacks(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(host) => Ok(Outcome::Sequence(vec![Op::ForceAttack {
            attacker: host,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// effect[2] in-battle ＜Delay＞ (`When::TargetSwitched`): §16-17 trash this Option → grant 1 of YOUR
/// Digimon ＜Piercing＞ + ＜Security A. +1＞ until the end of your turn.
const DELAY_ON_TARGET_SWITCH_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::TargetSwitched { .. } = ctx.event.clone() else {
            return false;
        };
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞: not the turn this Option entered the battle area (the ST20-14 idiom).
        if ctx
            .game
            .instance(&self_iid)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // §16-17: the ＜Delay＞ cost is trashing this Option. §15-7-5: the Digimon that would receive
        // the keywords is the BENEFIT's candidate, so having none does not withhold the gate.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2: the recipient is chosen only once the cost was actually paid.
            let Some(t) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DELAY_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            let duration = if ctx.game.turn() == ctx.controller {
                Duration::ThisTurn
            } else {
                Duration::UntilEndOfYourNextTurn
            };
            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![t.clone()],
                    keyword: Kw::Piercing,
                    duration: duration.clone(),
                },
                Op::GrantKeyword {
                    targets: vec![t],
                    keyword: Kw::SecurityAttack(1),
                    duration,
                },
            ]))
        }),
    }),
};

/// "1 level 5 or lower Digimon with [Knightmon] in its text" — the security free-play predicate.
fn lv5_or_lower_knightmon_text(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && crate::card_query::catalog::bt18_099::TEXT_KNIGHTMON.matches(&d)
}

fn security_effect(ctx: &ActivationCtx) -> RunResult {
    // "you may play 1 level≤5 [Knightmon]-text Digimon from trash for free" (the shared helper).
    let play = play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        lv5_or_lower_knightmon_text,
        &SEC_PLAY_GATE,
    )?;
    let mut ops = if let Outcome::Sequence(more) = play {
        more
    } else {
        Vec::new()
    };
    // "Then, place this card in the battle area." (unconditional)
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-099",
    name: "アージェントフィアー",
    card_type: CardType::Option,
    colors: &[Color::Purple, Color::Black],
    play_cost: CardNumber::new(3),
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Until the end of your opponent's turn, give 1 of their Digimon \"[Start of Your Main Phase] This Digimon attacks.\" Then, place this card in the battle area.",
                "【メイン】相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。その後、このカードをバトルエリアに置く。",
                "【主要】在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。之後，將這張卡片放置在戰鬥區。",
                "【主要】直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 level 5 or lower Digimon card with [Knightmon] in its text from your trash without paying the cost. Then, place this card in the battle area.",
                "【セキュリティ】自分のトラッシュから、「ナイトモン」の記述があるLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方廢卡區中，1張有記載「騎士獸」Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【安防】可以从我方的废弃区中，不支付费用登场1张记述有“骑士兽”且等级不高于Lv.5的数码宝贝卡牌。此后，将此卡牌置于战斗区。",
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
                "[All Turns] When attack targets change, ＜Delay＞.・1 of your Digimon gains ＜Piercing＞ and ＜Security A. +1＞ until the end of your turn.",
                "【お互いのターン】アタックの対象が変更されたとき、≪ディレイ≫。・自分のターン終了まで、自分のデジモン1体は≪貫通≫と≪Sアタック+1≫を得る。",
                "【雙方回合】攻擊對象變更時，《延遲》。・在我方回合結束前，我方1隻數碼寶貝獲得《貫通》和《S攻擊+1》。",
                "【双方的回合】当攻击对象被变更时，《延迟》。\n·直到我方的回合结束为止，我方的1只数码宝贝获得《贯通》和《安防攻击+1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_attacks(ctx),
            },
        ),
        Effect::staged(
            When::TargetSwitched,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_ON_TARGET_SWITCH_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KNIGHT5: CardDef = CardDef {
        number: "T-K5",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // Purple·Black so a single controller Digimon meets the Option's §4-22 colour requirement.
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: grant the forced-attack effect to an opponent Digimon, then place this Option in battle.
    #[test]
    fn main_grants_attack_and_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &OPP, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-099".into()];
        // A controller Digimon supplying the Option's Purple·Black §4-22 colour requirement.
        g.players[0].battle.push(inst(1, &["T-MINE"], false));
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The Option is now an instance in the controller's battle area.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-099")),
            "Fist of Athena placed in the battle area"
        );
        // The opponent Digimon carries a granted effect (an installed grant).
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert!(
            !opp.installed().is_empty(),
            "the forced-attack effect was granted to the opponent Digimon"
        );
    }

    // effect[1] GRANTED body (StartOf(Main), ActiveAt::Granted): the grant installed onto p1's Digimon;
    // when p1's turn reaches Main, [Start of Your Main Phase] fires → ForceAttack. p1 has no other
    // legal target → attacks the player (p0), and with p0 holding no security, p1 wins.
    #[test]
    fn granted_digimon_is_forced_to_attack_on_opponents_main_phase() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Breeding; // advancing lands on Main → fires [Start of Your Main Phase]
        g.turn_count = 3;
        let mut atk = inst(1, &["T-MINE"], false);
        atk.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT18-099".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::UntilNextTurn,
        });
        atk.played_this_turn = false; // can attack
        g.players[1].battle.push(atk);
        // p0 has no security → the forced player-attack wins for p1.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.winner(),
            Some(1),
            "forced attack on a 0-security player wins for p1"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "attacker suspended"
        );
    }

    // §15-7-5: with no Digimon of the Option's controller left to receive the keywords, the benefit
    // is empty — the ＜Delay＞ gate is still offered, the Option is really trashed, and no "processing
    // condition unmet" is reported.
    #[test]
    fn the_delay_gate_is_offered_with_no_digimon_to_grant() {
        // A p0 attacker that, on attacking, deletes the p1 Digimon it declared against and moves the
        // attack to the player — the switch announces with p1's battle area empty.
        static SWITCHER: CardDef = CardDef {
            number: "T-SW",
            name: "Switchmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Delete {
                                iid: ctx.game.test_reference(10),
                            },
                            crate::OpData::SwitchAttackTarget {
                                target: crate::AttackTargetData::Player,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static VICTIM: CardDef = CardDef {
            number: "T-VIC",
            name: "Victimmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SWITCHER, &VICTIM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SW"], false));
        // p1 owns the placed Option (a prior turn, so §16-17's same-turn lock passes) and one Digimon.
        let mut opt = inst(1, &["BT18-099"], false).with_effect_placement();
        opt.entered_turn = 0;
        g.players[1].battle.push(opt);
        g.players[1].battle.push(inst(10, &["T-VIC"], true));
        g.players[1].security = vec!["T-VIC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                        e.answer_choice(Answer::Bool(true))
                    } else {
                        e.answer_choice(Answer::Bool(false))
                    }
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ gate was still offered");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid (the Option was trashed)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // effect[2] in-battle ＜Delay＞ (When::TargetSwitched): a Blocker redirects the attack → trash this
    // placed Option to grant 1 of the controller's Digimon ＜Piercing＞ + ＜Security A. +1＞.
    #[test]
    fn target_switch_delay_grants_piercing_and_security_attack() {
        static FRIEND_ATK: CardDef = CardDef {
            number: "T-FA",
            name: "Friendmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK",
            name: "Blockmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FRIEND_ATK, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 30;
        // BT18-099 already placed in the battle area (a prior turn, so §16-17's same-turn lock passes).
        let mut opt = inst(1, &["BT18-099"], false).with_effect_placement();
        opt.entered_turn = 0; // NOT this turn (turn_count = 8)
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-FA"], false)); // the friendly attacker
        g.players[1].battle.push(inst(10, &["T-BLK"], false)); // the blocker
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // p1 blocks → target switch
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the ＜Delay＞ trash
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the placed Option was trashed (the ＜Delay＞ cost)"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Piercing),
            "the friendly Digimon gained ＜Piercing＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::SecurityAttack(1)),
            "the friendly Digimon gained ＜Security A. +1＞"
        );
    }

    // effect[3] [Security]: no eligible trash card to play → declines the optional part, then
    // unconditionally places this card in the battle area.
    #[test]
    fn security_places_in_battle_with_no_trash_candidate() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-OPP"], false));
        g.players[0].security = vec!["BT18-099".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-099")),
            "Fist of Athena placed in the battle area from security"
        );
    }

    #[test]
    fn knightmon_text_predicate_and_waiver() {
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Knightmon).matches(&KNIGHT5),
            "[Knightmon] by name"
        );
        let reg = Registry::new(vec![&CARD, &KNIGHT5]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-K5"], false));
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, 0, 0);
        assert!(
            waiver(&pctx),
            "colour requirements waived with a [Knightmon]-text Digimon"
        );
    }
    #[test]
    fn opponent_turn_athena_delay_grants_survive_until_own_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(1 - owner);
            let mut option = witness::instance(3, &["BT18-099"]).with_effect_placement();
            option.entered_turn = 5;
            game.players[owner].battle = vec![witness::instance(1, &["BT2-065"]), option];
            game.players[1 - owner].battle = vec![witness::instance(10, &["ST1-03"])];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::Idle
            );
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .all(|i| i.iid != 3)
            );
            for keyword in [Property::Piercing, Property::SecurityAttack(1)] {
                assert!(crate::has_keyword(engine.game(), &registry, 1, keyword));
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            for keyword in [Property::Piercing, Property::SecurityAttack(1)] {
                assert!(
                    crate::has_keyword(engine.game(), &registry, 1, keyword),
                    "the current opponent end is before the upcoming own end"
                );
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            for keyword in [Property::Piercing, Property::SecurityAttack(1)] {
                assert!(!crate::has_keyword(engine.game(), &registry, 1, keyword));
            }
        }
    }
    #[test]
    fn own_turn_athena_delay_control_ends_at_the_current_own_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.players[owner].battle = vec![
                witness::instance(10, &["ST1-03"]),
                witness::instance(2, &["ST1-03"]),
                witness::instance(3, &["BT18-099"]).with_effect_placement(),
            ];
            game.players[1 - owner].battle = vec![witness::instance(11, &["BT2-065"])];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![11])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![2])),
                StepResult::Idle
            );
            for keyword in [Property::Piercing, Property::SecurityAttack(1)] {
                assert!(crate::has_keyword(engine.game(), &registry, 2, keyword));
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            for keyword in [Property::Piercing, Property::SecurityAttack(1)] {
                assert!(!crate::has_keyword(engine.game(), &registry, 2, keyword));
            }
        }
    }
}
