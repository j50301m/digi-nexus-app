//! BT20-020 Imperialdramon: Fighter Mode（インペリアルドラモン：ファイターモード） — Digimon / Red·Purple / Lv.6 / DP 13000 / play 13 / Mega /
//!   Virus / [Ancient Dragonkin].
//! Digivolve: Red+Purple Lv.5: Cost 5.
//! Effect: [Special Digivolution Condition] [Digivolve] [Imperialdramon: Dragon Mode]: Cost 2
//!         ＜Raid＞ ＜Piercing＞
//!         [When Digivolving] Your opponent can't play Digimon or Tamers by effects until the end of
//!           their turn. Then, if [Imperialdramon: Dragon Mode] is in this Digimon's digivolution cards,
//!           trash your opponent's top security card.
//!         [All Turns] [Once Per Turn] When your opponent's security stack is removed from, delete 1 of
//!           their Digimon with as much or less DP as this Digimon.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q6245 — the play-lock ALSO bars the opponent from using an effect to play a Digimon or Tamer
//!   into their BREEDING area. Q4665/Q4666/Q4667/Q4668 — "can't play XX by effects" semantics: a
//!   reveal-then-play still REVEALS but doesn't play (Q4666); an effect that plays the OPPONENT's
//!   Digimon (e.g. a card played by YOUR effect onto the opponent's side) is the ACTOR's play, judged
//!   by the actor — not the locked player (Q4667/Q4668).
//!
//! References: §16-23, §16-7, §4-24, §4-3-2.

use crate::card_query::catalog::bt20_020 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_020::DELETE_PICK;

/// Whether a card NAMED [Imperialdramon: Dragon Mode] sits among instance `iid`'s digivolution cards
/// (the under-cards, §4-3-2 — below the active top). Alias-aware name match; off-field ⇒ false.
fn idm_in_digivolution(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| query::NAME_EXACT_IMPERIALDRAMON_DRAGON_MODE.matches(&d))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opp = 1 - ctx.controller;
    Ok(Outcome::then_sequence(
        vec![
            Op::SetOpponentCantPlayDigimonByEffect { player: opp },
            Op::SetOpponentCantPlayTamerByEffect { player: opp },
        ],
        move |ctx, _| {
            Ok(if idm_in_digivolution(ctx, me) {
                Outcome::Sequence(vec![Op::TrashSecurityTop { player: opp, n: 1 }])
            } else {
                Outcome::Nothing
            })
        },
    ))
}

/// `[All Turns][Once Per Turn]` (`When::WhenSecurityRemoved`): a card left the OPPONENT's security
/// stack → delete 1 of their Digimon with DP ≤ this Digimon's DP.
fn on_opp_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let my_dp = ctx.dp(&me);
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(my_dp),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no candidate ⇒ no activation, the §15-14-1 OPT key is kept
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-020",
    name: "インペリアルドラモン：ファイターモード",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // Printed "Red/Purple Lv.5 cost 5" = §4-24 OR → two single-colour lines (NOT one AND line).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Imperialdramon: Dragon Mode]: Cost 2.
        DigivolveReq {
            name_exact: Some("インペリアルドラモン：ドラゴンモード"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_DRAGONKIN],
    properties: &[Property::Raid, Property::Piercing],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your opponent's security stack is removed from, delete 1 of their Digimon with as much or less DP as this Digimon.",
                "【お互いのターン】[ターンに1回]相手のセキュリティが減ったとき、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］對方安全區卡片減少時，消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【双方的回合】[每回合1次]当对方的安防卡牌减少时，消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Your opponent can't play Digimon or Tamers by effects until the end of their turn. Then, if [Imperialdramon: Dragon Mode] is in this Digimon's digivolution cards, trash your opponent's top security card.",
                "【進化時】相手のターン終了まで、相手はデジモンとテイマーを効果で登場できない。その後、このデジモンの進化元に「インペリアルドラモン：ドラゴンモード」があるなら、相手のセキュリティを上から1枚破棄する。",
                "【進化時】在對方回合結束前，對方無法以效果使數碼寶貝和馴獸師登場。之後，若此數碼寶貝的進化元中有「帝皇龍甲獸：龍型態」，從對方安全區最上面廢除1張卡片。",
                "【进化时】直到对方的回合结束为止，对方无法通过效果登场数码宝贝和驯兽师。此后，若此数码宝贝的进化源中存在“帝皇龙甲兽：龙形态”，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opp_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static IDM: CardDef = CardDef {
        number: "T-IDM",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "OppSmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "OppBig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn keywords_and_lines() {
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(
            CARD.digivolve.iter().any(|r| r.name_exact
                == Some("インペリアルドラモン：ドラゴンモード")
                && r.cost == 2)
        );
    }

    // [When Digivolving] from Dragon Mode (special line cost 2): set the opponent Digimon-play lock +
    // trash the opponent's top security (since [Imperialdramon: Dragon Mode] is now a digivolution card).
    #[test]
    fn when_digivolving_locks_and_trashes_security() {
        let reg = Registry::new(vec![&CARD, &IDM, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-IDM"])); // Dragon Mode source
        g.players[0].hand = vec!["BT20-020".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()]; // top gets trashed
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // T-IDM satisfies BOTH the special [Digivolve] [Imperialdramon: Dragon Mode] cost-2 line AND
            // the Red/Purple Lv.5 cost-5 line → the engine asks which cost line to use; pick the cost-2
            // Dragon Mode line (index 0, labels ["2", "5"]) so IDM ends up a digivolution card.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.cant_play_digimon_by_effect,
            Some(1),
            "opponent (p1) locked from effect Digimon-plays"
        );
        // G-B: the [When Digivolving] also sets the TAMER-play lock on the opponent (Q6245).
        assert_eq!(
            c.cant_play_tamer_by_effect,
            Some(1),
            "opponent (p1) locked from effect Tamer-plays"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "opponent's top security trashed"
        );
    }

    // G-B (Q6245): while the opponent's TAMER-play lock is active, an effect-driven Tamer
    // play by the locked player is a no-op (the Tamer stays in its source zone).
    #[test]
    fn tamer_effect_play_blocked_while_locked() {
        // A test-only `[Main]` Digimon that plays a Tamer from its controller's trash by effect.
        static TAMER_PLAYER: CardDef = CardDef {
            number: "T-TPLAY",
            name: "TamerPlayer",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: ctx.controller,
                                zone: Zone::Trash,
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
        static TMR: CardDef = CardDef {
            number: "T-TMR",
            name: "Tamermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&TAMER_PLAYER, &TMR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TPLAY"]));
        g.players[0].trash = vec!["T-TMR".into()];
        g.cant_play_tamer_by_effect = Some(0); // p0 barred from effect Tamer-plays
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-TMR".to_string()],
            "the blocked Tamer stays in the trash"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-TMR".to_string()]),
            "no Tamer entered while the Tamer-play lock is active"
        );
    }

    // G-B: the Tamer-play lock clears at the LOCKED player's own turn handover (same discipline as
    // the Digimon lock). Lock p0 on p0's own turn; Pass takes the turn to the genuine handover.
    #[test]
    fn tamer_lock_clears_at_handover() {
        let reg = Registry::new(vec![&FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.cant_play_tamer_by_effect = Some(0); // locked on p0's own turn
        g.memory = 5; // deep on p0's side → Pass flips the turn immediately
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().cant_play_tamer_by_effect,
            None,
            "the Tamer-play lock cleared at the locked player's turn handover"
        );
    }

    // [All Turns][OPT]: a card leaving the OPPONENT's security → delete 1 of their Digimon with DP ≤
    // this Digimon's DP. The 10000 foe is deletable (≤ 13000), the 15000 foe is not.
    #[test]
    fn opp_security_removed_deletes_le_this_dp() {
        let reg = Registry::new(vec![&CARD, &IDM, &OPP_SMALL, &OPP_BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // your turn — you attack and trash the opponent's security
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        // Imperialdramon: FM on field (DP 13000), able to attack.
        let mut me = inst(1, &["BT20-020"]);
        me.entered_turn = 1;
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(10, &["T-OS"])); // DP 10000 ≤ 13000 → deletable
        g.players[1].battle.push(inst(11, &["T-OB"])); // DP 15000 > 13000 → survives
        g.players[1].security = vec!["T-FILL".into()]; // the security the attack removes
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_delete_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            let is_delete = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == DELETE_PICK.en);
            r = match d.kind.selection_kind().clone() {
                // The [All Turns][OPT] security-removed delete (labeled) — only the ≤13000 foe offered.
                DecisionKind::ChooseDigimon { options, .. } if is_delete => {
                    saw_delete_pick = true;
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤13000 foe offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // ＜Raid＞ attack-switch (an OPTIONAL pick offered first) — decline; keep attacking the
                // player so the attack reaches and removes the opponent's security.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_delete_pick, "the security-removed delete box fired");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤13000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 15000 foe survives"
        );
    }
}
