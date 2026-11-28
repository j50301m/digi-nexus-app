//! BT18-036 Wizardmon（ウィザーモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 5 / digivolve Yellow 2 from Lv.3 /
//!   Champion / Data / [Wizard]·[Witchelny].
//! [Effect] [When Digivolving] By trashing your top security card, ＜Draw 1＞ and gain 1 memory.
//! [Inherited] [All Turns] [Once Per Turn] When this yellow Digimon with the [Data] or [Witchelny]
//!   trait would leave the battle area by your opponent's effects, by trashing your top security card,
//!   it doesn't leave.
//! [Security] (none)
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_036::PREVENT_GATE;
use crate::decision::prompt::catalog::bt18_036::TRASH_GATE;

/// The carrier (host top) is "a yellow Digimon with the [Data] (attribute cell) or [Witchelny]
/// (type cell) trait" — §2-3-2 makes both cells traits, so one `base_traits` read covers both.
fn carrier_yellow_data_or_witchelny(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && d.has_color(Color::Yellow)
        && (crate::card_query::catalog::bt18_036::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt18_036::TRAIT_EXACT_2.matches(&d))
}

const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;

        if ctx.game.security_len(p) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![
                Op::Draw { player: p, n: 1 },
                Op::GainMemory {
                    player: p,
                    delta: 1,
                },
            ]))
        }),
    }),
};

static INHERITED_WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // self-trigger
        }
        // "by your opponent's effects" — only an opponent-effect leave (`by_player != Some(controller)`,
        // and not a battle/rule leave with `by_player == None`).
        if by_player == Some(ctx.controller) || by_player.is_none() {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, me)
            .is_some_and(|d| carrier_yellow_data_or_witchelny(&d))
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT18-036",
    name: "ウィザーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::WITCHELNY],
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
                "[When Digivolving] By trashing your top security card, ＜Draw 1＞ and gain 1 memory.",
                "【進化時】自分のセキュリティを上から1枚破棄することで、≪1ドロー≫し、メモリー+1。",
                "【進化時】從我方安全區最上面廢除1張卡片，並《1抽》、記憶體+1。",
                "【进化时】可丢弃我方安防区最上方的1张卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this yellow Digimon with the [Data] or [Witchelny] trait would leave the battle area by your opponent's effects, by trashing your top security card, it doesn't leave.",
                "【お互いのターン】[ターンに1回]特徴に「データ種」/「ウィッチェルニー」を持つ黄のこのデジモンが相手の効果でバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］擁有「數據種」/「威徹爾尼」特徵黃色的此數碼寶貝因對方的效果即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当拥有“数据种”/“威彻尔尼”特征的此黄色数码宝贝因对方的效果将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Witchelny] yellow carrier so an inherited Wizardmon under it has its would-leave box live.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::WITCHELNY],
        ..CardDef::EMPTY
    };
    // Colourless test Option so its §4-22 colour requirement is trivially met (the opponent has no
    // field Digimon to supply colours).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: trash the top security card → draw 1 + gain 1 memory.
    #[test]
    fn digivolving_trashes_security_draws_and_gains() {
        let reg = Registry::new(vec![&CARD, &SRC, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // a yellow Lv.3 source
        g.players[0].hand = vec!["BT18-036".into()];
        // deck: top = §8-1-3 digivolve draw, plus 1 more for ＜Draw 1＞.
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-PLN".into()];
        g.players[0].security = vec![SecCard::down("T-PLN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay the security-trash cost
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the top security card was trashed (cost)"
        );
        // §8-1-3 draw (1) + ＜Draw 1＞ (1) = 2 cards in hand.
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "drew the digivolve bonus + ＜Draw 1＞"
        );
    }

    // [When Digivolving] with empty security → no offer, the digivolve still proceeds.
    #[test]
    fn no_security_no_offer() {
        let reg = Registry::new(vec![&CARD, &SRC, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT18-036".into()];
        g.players[0].deck = vec!["T-PLN".into()]; // just the §8-1-3 draw
        // no security
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut any_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(!any_gate, "no security → no trash-cost offer");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-036"),
            "digivolve still happened"
        );
    }

    // Inherited [All Turns]: an opponent effect deletes the carrier → trash top security → it doesn't leave.
    #[test]
    fn inherited_prevents_opponent_effect_leave() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP_DELETE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-036", "T-CAR"])); // Wizardmon buried → inherited live
        g.players[0].security = vec![SecCard::down("T-PLN".into())];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay: trash top security to prevent
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier did NOT leave"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the top security card was trashed (cost)"
        );
    }

    // Regression: "this yellow Digimon" is the carrier's CURRENT colour. A printed-blue
    // [Witchelny] carrier an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Digimon —
    // the prevent is offered and the leave is stopped. (The printed read answered "blue" and let it
    // leave.)
    #[test]
    fn inherited_prevents_for_a_carrier_that_is_yellow_only_by_effect() {
        static BLUE_CARRIER: CardDef = CardDef {
            number: "T-BCAR",
            name: "Bluecarriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::WITCHELNY],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_CARRIER, &OPP_DELETE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        let mut carrier = inst(1, &["BT18-036", "T-BCAR"]); // printed BLUE
        carrier.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(carrier);
        g.players[0].security = vec![SecCard::down("T-PLN".into())];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Bool(true)],
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier is yellow NOW ⇒ the prevent was offered ⇒ it did NOT leave"
        );
    }
}
