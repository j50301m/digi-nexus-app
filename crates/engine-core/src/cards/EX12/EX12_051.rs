//! EX12-051 Lamortmon（ラモールモン） — Digimon / Green·Black / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Beast]/[NSp].
//! Digivolve (standard): Green·Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Angoramon] in text or w/[NSp] trait: Cost 3
//! [Effect]
//!   ＜Reboot＞ ＜Blocker＞
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then,
//!     ＜De-Digivolve 1＞ 1 of their Digimon.
//! [Inherited Effect]
//!   [All Turns] [Once Per Turn] When this Digimon with [Angoramon] in its text or the [NSp]
//!     trait wins a battle, trash your opponent's top security card.
//! [Security] (none)
//!
//! References: Q6829, Q6830, Q6831, Q6832, Q6833, Q6834.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_051::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex12_051::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: suspend 1 opponent Digimon-or-Tamer, then ＜De-Digivolve 1＞
/// 1 of their Digimon (both mandatory; each half skipped without candidates).
fn suspend_then_dedigivolve(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    let dedigi = |ctx: &Ctx| -> RunResult {
        Ok(
            match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
                Some(iid) => Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]),
                None => Outcome::Nothing,
            },
        )
    };
    if !cands.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid: target }],
            move |ctx, _| dedigi(ctx),
        ));
    }
    dedigi(ctx)
}

/// inherited `[All Turns][OPT]`: the host (with [Angoramon] in its text or the [NSp] trait) wins
/// a battle → trash the opponent's top security card (mandatory).
fn inherited_win_trashes_security(ctx: &Ctx) -> RunResult {
    let Event::BattleWinDetermined { winner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(winner.clone()) {
        return Ok(Outcome::Nothing); // "THIS Digimon" (defensive — the emit is subject-keyed)
    }
    // "this Digimon WITH [Angoramon] in its text or the [NSp] trait" — the host's active top.
    let qualifies = top_card_def(ctx.game, ctx.registry, winner).is_some_and(|d| {
        crate::card_query::catalog::ex12_051::TEXT_ANGORAMON.matches(&d)
            || crate::card_query::catalog::ex12_051::TRAIT_EXACT_1.matches(&d)
    });
    if !qualifies {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-051",
    name: "ラモールモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::NSP],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
        // [Special Digivolution Condition] Lv.4 w/[NSp] trait: Cost 3 (the trait half).
        DigivolveReq {
            traits: &["NSp"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Angoramon] in text: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Angoramon),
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, ＜De-Digivolve 1＞ 1 of their Digimon.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、相手のデジモン1体を≪退化1≫。",
                "【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，將對方1隻數碼寶貝《退化1》。",
                "【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [Angoramon] in its text or the [NSp] trait wins a battle, trash your opponent's top security card.",
                "【お互いのターン】[ターン1回]「アンゴラモン」の記述があるか特徴「NSp」を持つこのデジモンがバトルに勝ったとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］有記載「安哥拉獸」或擁有「NSp」特徵的此數碼寶貝在對戰中獲勝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当记述有“安哥拉兽”或拥有“NSp”特征的此数码宝贝在战斗中胜利时，丢弃对方安防区最上方的1张卡牌。",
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
                run: |ctx| suspend_then_dedigivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_dedigivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenBattleWinDetermined,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_win_trashes_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_target_public_play_keeps_the_independent_dedigivolve() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].hand = vec!["EX12-051".into()];
            let mut opponent = witness::instance(10, &["BT25-052", "BT25-056"]);
            opponent.suspended = true;
            game.players[1 - owner].battle[0] = opponent;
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
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, DEDIGI_PICK.text(), &[10]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[1 - owner].battle[0].stack(),
                &["BT25-052".to_string()]
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert_eq!(engine.committed().memory.abs(), 3);
        }
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    // A 9000-DP [NSp] host — the inherited box's qualifying carrier.
    static NSP_HOST: CardDef = CardDef {
        number: "T-NSP51",
        name: "T-NSP51",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    // A 9000-DP host WITHOUT [Angoramon]-text / [NSp] — the negative carrier gate.
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLAIN51",
        name: "T-PLAIN51",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL51",
        name: "T-SMALL51",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MID451: CardDef = CardDef {
        number: "T-MID451",
        name: "T-MID451",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-BASE51",
        name: "T-BASE51",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAMER51",
        name: "T-TAMER51",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &NSP_HOST,
            &PLAIN_HOST,
            &SMALL,
            &OPP_TAMER,
            &MID451,
            &BASE4,
        ])
    }

    #[test]
    fn on_play_suspends_a_tamer_then_dedigivolves() {
        let reg = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["EX12-051".into()];
        g.players[1].battle.push(inst(10, &["T-TAMER51"]));
        g.players[1]
            .battle
            .push(inst(11, &["T-SMALL51", "T-MID451"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10])); // suspend the TAMER (card-type-OR pool)
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![11])); // ＜De-Digivolve 1＞ the stacked Digimon
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Tamer was suspended"
        );
        let opp = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert_eq!(
            opp.stack().len(),
            1,
            "＜De-Digivolve 1＞ trashed the top card"
        );
        assert_eq!(c.memory, 8 - 7, "hard play pays 7");
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card suspends a Tamer then ＜De-Digivolve 1＞s a Digimon.
    #[test]
    fn when_digivolving_suspends_a_tamer_then_dedigivolves() {
        let reg = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-BASE51"])); // Green Lv.4 — matches the digivolve req
        g.players[0].hand = vec!["EX12-051".into()];
        g.players[1].battle.push(inst(10, &["T-TAMER51"]));
        g.players[1]
            .battle
            .push(inst(11, &["T-SMALL51", "T-MID451"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10])); // suspend the TAMER (card-type-OR pool)
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![11])); // ＜De-Digivolve 1＞ the stacked Digimon
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Tamer was suspended"
        );
        let opp = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert_eq!(
            opp.stack().len(),
            1,
            "＜De-Digivolve 1＞ trashed the top card"
        );
    }

    // Q6830/Q6831-family: winning a battle with a qualifying ([NSp]) host trashes the opponent's
    // top security card, at the win DETERMINATION.
    #[test]
    fn inherited_win_trashes_opponent_top_security() {
        let reg = registry();
        let mut g = game();
        // 051 BURIED under an [NSp] host — its inherited box is live.
        g.players[0].battle.push(inst(1, &["EX12-051", "T-NSP51"]));
        let mut tgt = inst(10, &["T-SMALL51"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        g.players[1].security = vec![SecCard::down("T-SMALL51".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 10, "unexpected decision loop");
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 2000-DP loser was deleted"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the top security card was trashed"
        );
        assert!(
            c.players[1].trash.iter().any(|t| t == "T-SMALL51"),
            "the trashed security card reached the trash"
        );
    }

    // The carrier gate: a host with neither [Angoramon]-text nor [NSp] wins → NO security trash.
    #[test]
    fn inherited_gate_requires_qualifying_carrier() {
        let reg = registry();
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["EX12-051", "T-PLAIN51"]));
        let mut tgt = inst(10, &["T-SMALL51"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        g.players[1].security = vec![SecCard::down("T-SMALL51".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 10, "unexpected decision loop");
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "a non-qualifying carrier does not trash security"
        );
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "two colour lines + the [NSp] SDC line + the [Angoramon]-text line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Angoramon)
                    && r.level == Some(4)
                    && r.cost == 3),
            "the [Angoramon]-in-text SDC half"
        );
        assert!(CARD.properties.contains(&Property::Reboot));
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // The in-text line, actually taken: it is a claim about a real digivolution, so it is proved
    // by completing one. The source deliberately FAILS every printed requirement, so the line that
    // got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "アンゴラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["EX12-051".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the cost-3 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-051"),
            "digivolved onto the source"
        );
    }
}
