//! BT11-028 MachGaogamon（マッハガオガモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Data, [Cyborg].
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [When Digivolving] Until the end of your opponent's turn, this Digimon gains ＜Blocker＞
//!         (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to
//!         attack it instead) and gets +2000 DP for every 4 cards in your opponent's hand.
//! Inherited: [All Turns][Once Per Turn] When an effect adds cards to your opponent's hand, unsuspend
//!         this Digimon.
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::then_sequence(
        vec![Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Blocker,
            duration: dur.clone(),
        }],
        move |ctx, _| {
            let dp = (ctx.game.hand_len(1 - ctx.controller) / 4) as i32 * 2000;
            Ok(if dp == 0 {
                Outcome::Nothing
            } else {
                Outcome::Sequence(vec![Op::ModifyDp {
                    iid: me,
                    delta: dp,
                    duration: dur,
                }])
            })
        },
    ))
}

fn inherited_opp_hand_grew_unsuspend(ctx: &Ctx) -> RunResult {
    // M8 delivers `OpponentCardAddedToHand` ONLY to the hand-grower's opponent, so `player` is the
    // controller's opponent here; defensively re-check.
    let Event::CardAddedToHand { player, count } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player == ctx.controller || count == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-028",
    name: "マッハガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an effect adds cards to your opponent's hand, unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]効果で相手の手札が増えたとき、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］對方因效果而增加手牌時，此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当对方的手牌因效果而增加时，将此数码宝贝转换为活跃状态。",
            ),
        },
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
                "[When Digivolving] Until the end of your opponent's turn, this Digimon gains ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead) and gets +2000 DP for every 4 cards in your opponent's hand.",
                "【進化時】次の相手のターン終了まで、このデジモンは≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンをレストさせることでアタックの対象をこのデジモンにする）を得て、相手の手札4枚ごとに、このデジモンをDP+2000。",
                "【進化時】在下一個對方回合結束前，此數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，使此數碼寶貝休息，並將攻擊對象變為此數碼寶貝），對方每有4張手牌，此數碼寶貝的DP值+2000。",
                "【进化时】直到下个对方的回合结束为止，此数码宝贝获得《阻挡者》（当对方的数码宝贝进行攻击时，可将此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果，且对方每持有4张手牌，此数码宝贝的DP+2000。",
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
            When::OpponentCardAddedToHand,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_hand_grew_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HC",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 [Main] Digimon whose effect grows p1's OWN hand by 2 → OpponentCardAddedToHand on p0.
    static GROWER: CardDef = CardDef {
        number: "T-GROW",
        name: "Growmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 2,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: opponent has 8 hand → +4000 DP (2 × 2000) + Blocker, until end of opp turn.
    #[test]
    fn digivolving_grants_blocker_and_dp_per_four_hand() {
        let reg = Registry::new(vec![&CARD, &BASE, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT11-028".into()];
        g.players[1].hand = vec!["T-HC".into(); 8]; // 8 / 4 = 2 → +4000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            effective_dp(c, &reg, 1),
            7000 + 4000,
            "+2000 per 4 opponent hand cards"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "gained ＜Blocker＞"
        );
    }

    // [When Digivolving]: opponent has 3 hand → no DP bonus, still gains Blocker.
    #[test]
    fn digivolving_no_dp_below_four_hand_still_blocker() {
        let reg = Registry::new(vec![&CARD, &BASE, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT11-028".into()];
        g.players[1].hand = vec!["T-HC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            effective_dp(c, &reg, 1),
            7000,
            "no DP bonus below 4 hand cards"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "still gains ＜Blocker＞"
        );
    }

    // inherited: an effect grows the OPPONENT's hand → unsuspend this (suspended) Digimon.
    #[test]
    fn inherited_unsuspends_when_opponent_hand_grows() {
        let reg = Registry::new(vec![&CARD, &BASE, &GROWER, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // p0's MachGaogamon as a digivolution card under a carrier, currently SUSPENDED.
        let mut carrier = inst(1, &["BT11-028", "T-BASE"], true);
        carrier.suspended = true;
        g.players[0].battle.push(carrier);
        g.players[1].hand = vec!["T-GROW".into()];
        g.players[1].deck = vec!["T-HC".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "MachGaogamon unsuspended when the opponent's hand grew"
        );
    }
}
