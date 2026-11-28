//! EX2-027 Rapidmon（ラピッドモン） — Digimon / Green / Lv.5 / DP 7000 / play 8 / digivolve Green 3 from Lv.4
//!   / Ultimate / Vaccine
//! Traits: Cyborg
//! [Effect]
//!   [When Digivolving] If you have a green Tamer in play, suspend 1 of your opponent's Digimon.
//! [Inherited]
//!   [Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, this Digimon gains
//!     ＜Security Attack +1＞ for the turn.
//! [Security] (none)
//!
//! - effect[0] `[When Digivolving]`: gated on controlling a green Tamer; if so, suspend 1 opponent
//!   UNSUSPENDED Digimon (§1-3-3). No green Tamer / no eligible target ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_027::SUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    if !controls_green_tamer(ctx.game, ctx.registry, ctx.controller) {
        return Ok(Outcome::Nothing); // "If you have a green Tamer in play"
    }
    // §1-3-3: only an UNsuspended opponent Digimon can be suspended.
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &SUSPEND_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

fn inherited_opp_suspended_secattack(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-027",
    name: "ラピッドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have a green Tamer in play, suspend 1 of your opponent's Digimon.",
                "【進化時】緑の自分のテイマーがいるとき、相手のデジモン1体をレストさせる。",
                "【進化時】場上存在我方綠色馴獸師時，使對方1隻數碼寶貝休息。",
                "【进化时】当我方的场上存在绿色驯兽师时，将对方1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, this Digimon gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【自分のターン】［ターンに1回］相手のデジモンがレストしたとき、このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【我方回合】［每回合1次］對方的數碼寶貝休息時，在這個回合，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【我方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，本回合中，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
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
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_suspended_secattack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTMR",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A green [Main] Option that suspends 1 opponent Digimon — drives the M-E suspend trigger.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                Ok(crate::OutcomeData::Sequence(
                    t.into_iter()
                        .map(|iid| crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        })
                        .collect(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving] with a green Tamer: suspend 1 opponent Digimon.
    #[test]
    fn digivolving_with_green_tamer_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE4, &GREEN_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B4"], false));
        g.players[0].battle.push(inst(2, &["T-GTMR"], false));
        g.players[0].hand = vec!["EX2-027".into()];
        g.players[0].deck = vec!["T-B4".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent Digimon suspended by the [When Digivolving] box"
        );
    }

    // Regression (through `common::controls_green_tamer`): "if you have a green Tamer"
    // is the Tamer's CURRENT colour. A printed-red Tamer an effect made green (§2-2 gained colour,
    // Q1728) IS a green Tamer, so the suspend fires. (The printed read saw red and did nothing.)
    #[test]
    fn digivolving_with_a_tamer_that_is_green_only_by_effect_suspends_opponent() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RTMR",
            name: "Redtamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE4, &RED_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B4"], false));
        let mut tamer = inst(2, &["T-RTMR"], false); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["EX2-027".into()];
        g.players[0].deck = vec!["T-B4".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the Tamer is green NOW ⇒ the [When Digivolving] suspend fired"
        );
    }

    // [When Digivolving] without a green Tamer: nothing.
    #[test]
    fn digivolving_without_green_tamer_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B4"], false));
        g.players[0].hand = vec!["EX2-027".into()];
        g.players[0].deck = vec!["T-B4".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "no green Tamer → no suspend prompt");
        assert!(
            !e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "foe stays unsuspended"
        );
    }

    // Inherited: opponent Digimon becomes suspended on your turn → carrier gains ＜Security Attack +1＞.
    #[test]
    fn inherited_grants_security_attack_on_opponent_suspend() {
        let reg = Registry::new(vec![&CARD, &LV6, &FOE, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        // Rapidmon as a digivolution card under a Lv.6 carrier (inherited box live).
        g.players[0]
            .battle
            .push(inst(1, &["EX2-027", "T-L6"], false));
        g.players[0].hand = vec!["T-SUSP".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let carrier = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap()
            .clone();
        assert!(
            carrier
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Keyword(Kw::SecurityAttack(1)))),
            "carrier gained ＜Security Attack +1＞ for the turn"
        );
    }
}
