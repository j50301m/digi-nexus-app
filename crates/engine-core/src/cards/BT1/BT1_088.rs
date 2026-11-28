//! BT1-088 Izzy Izumi（泉光子郎） — Green Tamer, play cost 2.
//! Effect: [Main] If you have a level 5 or higher green Digimon in play, you can suspend this
//!         Tamer to reveal the top card of your deck. If that card is a Digimon card, add it to
//!         your hand. Otherwise place it at the bottom of your deck.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_088::SUSPEND_GATE;

const MAIN_EFFECT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // "If you have a level 5 or higher green Digimon in play".
        if ctx
            .all_digimons(Filter::your_digimon().min_level(5).color(Color::Green))
            .is_empty()
        {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-8-3-7: the deck is revealed after the suspend was paid.
            // Digimon → hand (offset 0); otherwise it goes to the deck bottom.
            Ok(Outcome::reveal(
                p,
                1,
                RevealRemainder::DeckBottom,
                move |ctx, batch| {
                    let reveal = ctx.revealed(&batch);
                    let to_hand_offsets = revealed_offsets_where(&reveal, |d| d.is_digimon_card());
                    Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                        batch,
                        routes: vec![RevealRoute::Hand(to_hand_offsets)],
                        rest: RevealRemainder::DeckBottom,
                    }]))
                },
            ))
        }),
    }),
};

fn security_play(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-088",
    name: "泉光子郎",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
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
                "[Main] If you have a level 5 or higher green Digimon in play, you can suspend this Tamer to reveal the top card of your deck. If that card is a Digimon card, add it to your hand. Otherwise place it at the bottom of your deck.",
                "【メイン】緑のLv.5以上の自分のデジモンがいるとき、このテイマーをレストさせることで、自分のデッキの上から1枚オープンする。そのカードがデジモンカードなら手札に加える。残ったカードはデッキの下に戻す。",
                "【主要】當場上存在綠色Lv.5以上的我方數碼寶貝時，使此馴獸師休息，並從我方的卡組最上面翻開1張卡片。該張卡片如為數碼寶貝則加入手牌。其餘卡片放回卡組下面。",
                "【主要】当我方场上存在Lv.5或更高等级的绿色数码宝贝时，可将此驯兽师转换为休息状态，并翻开我方卡组最上方的1张卡牌。若翻开的卡牌为数码宝贝卡牌时将其加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
                // performed — an already-suspended or suspend-locked Tamer cannot pay.
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| {
                        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                    })
                })),
                stages: &MAIN_EFFECT_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static DIG: CardDef = CardDef {
        number: "T-DIG",
        name: "ディグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: with a Lv.5 green in play, suspend Izzy → reveal a Digimon top → add to hand.
    #[test]
    fn main_reveals_digimon_top_to_hand() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &DIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT1-088"])); // Izzy
        g.players[0].battle.push(inst(2, &["T-G5"])); // Lv.5 green enabler
        g.players[0].deck = vec!["T-DIG".into()]; // top is a Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle[0].suspended, "Izzy suspended as cost");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DIG"),
            "Digimon top added to hand"
        );
        assert!(c.players[0].deck.is_empty(), "deck top consumed");
    }

    // box1 [Security]: revealed off an attack, this Tamer plays itself for free.
    #[test]
    fn security_plays_itself_for_free() {
        let reg = Registry::new(vec![&CARD, &GREEN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-G5"]));
        g.players[1].security = vec!["BT1-088".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(c.players[1].security.is_empty(), "checked");
        assert!(
            c.players[1].trash.is_empty(),
            "NOT trashed — played instead"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT1-088".to_string()]),
            "Izzy placed himself as a Tamer for free"
        );
    }

    // §15-8-4-4-1: an activation-type box is not declarable while its cost cannot be performed.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &DIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        let mut izzy = inst(1, &["BT1-088"]);
        izzy.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(izzy);
        g.players[0].battle.push(inst(2, &["T-G5"]));
        g.players[0].deck = vec!["T-DIG".into()];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Tamer cannot declare the [Main]: {legal:?}"
        );
    }
}
