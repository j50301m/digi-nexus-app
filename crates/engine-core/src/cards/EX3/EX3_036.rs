//! EX3-036 Magnadramon（ホーリードラモン） — Yellow Digimon, Lv.6, DP 12000, play cost 12, Mega,
//!   [Holy Dragon]/[Four Great Dragons], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 4.
//! Effect:
//!   [On Play] All of your opponent's Digimon gain ＜Security Attack -1＞ until the end of your
//!     opponent's turn. If this card was played by [Trial of the Four Great Dragons]'s effect, all of
//!     your opponent's Digimon gain ＜Security Attack -2＞ until the end of your opponent's turn instead.
//!   [On Deletion] If you don't have [Trial of the Four Great Dragons] in play, you may place 1
//!     [Trial of the Four Great Dragons] from your hand in your battle area.
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q3412 — placing a [Trial] via the [On Deletion] effect does NOT "use" it, so [Trial]'s own
//!     "[Main] . Then, place this card in your battle area." does not activate (this PLACES it).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_036::PLACE_GATE;
use crate::decision::prompt::catalog::ex3_036::PLACE_PICK;

/// Whether the controller has a [Trial of the Four Great Dragons] Option instance in their battle area.
fn has_trial_in_play(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
            ctx.game.is_battle_option(ctx.registry, &inst.iid())
                && d.matches_name(&crate::card_query::catalog::ex3_036::NAME_EXACT_1)
        })
    })
}

fn on_play(ctx: &Ctx) -> RunResult {
    // "If this card was played by [Trial]'s effect" → -2 instead of -1 (the self instance's proxy flag).
    let by_trial = ctx
        .self_iid
        .clone()
        .clone()
        .and_then(|me| crate::find_instance(ctx.game, me))
        .and_then(|(p, ix)| ctx.game.battle(p).nth(ix))
        .is_some_and(|inst| inst.entered_by_effect());
    let value = if by_trial { -2 } else { -1 };
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: Some(Kw::SecurityAttack(value)),
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    if has_trial_in_play(ctx) {
        return Ok(Outcome::Nothing); // "if you don't have a [Trial] in play"
    }
    let p = ctx.controller;
    let hand_trials: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| crate::card_query::catalog::ex3_036::NAME_EXACT_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    if hand_trials.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = hand_trials
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &PLACE_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_trials.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlaceOptionFromHandInBattle {
            player: p,
            hand_index,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-036",
    name: "ホーリードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] All of your opponent's Digimon gain ＜Security Attack -1＞ until the end of your opponent's turn. (This Digimon checks 1 fewer security cards.) If this card was played by [Trial of the Four Great Dragons]'s effect, all of your opponent's Digimon gain ＜Security Attack -2＞ until the end of your opponent's turn instead.",
                "【登場時】次の相手のターン終了まで、相手のデジモン全てに≪セキュリティアタック-1≫（このデジモンがチェックするセキュリティの枚数-1）を与える。「四大竜の試練」の効果で登場していたとき、代わりに次の相手のターン終了まで、相手のデジモン全てに≪セキュリティアタック-2≫を与える。",
                "【登場時】在下一個對方回合結束前，造成對方全體數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。以「四大龍的試煉」的效果登場時，在下一個對方回合結束前，則可造成對方全體數碼寶貝《安全區攻擊-2》（此數碼寶貝進行確認的張數-2）。",
                "【登场时】直到下个对方的回合结束为止，给与对方的所有数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。当通过“四大龙的试炼”的效果登场时，则效果改为直到下个对方的回合结束为止，给与对方的所有数码宝贝《安防攻击-2》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If you don't have [Trial of the Four Great Dragons] in play, you may place 1 [Trial of the Four Great Dragons] from your hand in your battle area.",
                "【消滅時】自分の「四大竜の試練」が置かれていないとき、自分の手札から「四大竜の試練」1枚をバトルエリアに置ける。",
                "【消滅時】場上沒有放置我方的「四大龍的試煉」時，從我方手牌中可以將1張「四大龍的試煉」放置在戰鬥區。",
                "【消灭时】当我方的场上没有放置“四大龙的试炼”时，可以从我方的手牌中，将1张“四大龙的试炼”置于战斗区。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TRIAL_CARD: CardDef = CardDef {
        number: "T-TRIAL",
        name: "四大竜の試練",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::FOUR_GREAT_DRAGONS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], by_effect: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_entered_by_effect(by_effect)
    }

    // Hard play from hand (entered_by_effect == false): all opp Digimon gain ＜Security Attack -1＞.
    #[test]
    fn hard_play_grants_minus1() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 15;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX3-036".into()];
        g.players[0].deck = vec!["T-OPP".into(); 2];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        for iid in [10, 11] {
            assert!(
                crate::has_keyword(c, &reg, iid, Property::SecurityAttack(-1)),
                "opp Digimon {iid} got ＜Security Attack -1＞"
            );
        }
    }

    // Played by an effect (entered_by_effect == true, the Trial proxy): all opp gain ＜Security Attack -2＞.
    #[test]
    fn effect_play_grants_minus2() {
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: 0,
                                zone: Zone::Hand,
                                index: 0,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["T-DRV"], false)];
        g.players[0].hand = vec!["EX3-036".into()]; // idx 0 for the driver's free play
        g.players[0].deck = vec!["T-OPP".into(); 2];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-2)),
            "played by an effect → ＜Security Attack -2＞ instead"
        );
    }

    // [On Deletion] with no Trial in play + a Trial in hand: place it in the battle area.
    #[test]
    fn on_deletion_places_trial() {
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killermon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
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
        let reg = Registry::new(vec![&CARD, &TRIAL_CARD, &KILLER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["EX3-036"], false), inst(2, &["T-KILL"], false)];
        g.players[0].hand = vec!["T-TRIAL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
            "Magnadramon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TRIAL")),
            "Trial placed in the battle area from hand"
        );
    }
}
