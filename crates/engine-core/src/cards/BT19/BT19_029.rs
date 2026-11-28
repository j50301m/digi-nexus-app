//! BT19-029 Tapirmon（バクモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine / [Holy Beast].
//! Digivolve: Yellow 0 from Lv.2.
//! [Effect] [On Play] By trashing your top security card, gain 1 memory.
//! [Inherited] [All Turns] [Once Per Turn] When this yellow Digimon with the [Data] or [Witchelny]
//!   trait would leave the battle area by your opponent's effects, by trashing your top security card,
//!   it doesn't leave.
//! [Security] (none)
//! Q&A: Q3087 — the inherited box triggers for a yellow Digimon (with this card in its digivolution
//!   cards) that has the [Data] trait, OR a yellow Digimon (with this card in its digivolution cards)
//!   that has the [Witchelny] trait.
//!
//! - effect[0] `[On Play]` (BT15-003 idiom): an OPTIONAL §15-7 by-cost — by trashing your top security
//!   card, gain 1 memory. Offered only when the controller HAS a security card (labeled yes/no gate).
//!
//! References: §2-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_029::ONPLAY_GATE;
use crate::decision::prompt::catalog::bt19_029::PREVENT_GATE;

/// The carrier (host top) is "a yellow Digimon with the [Data] (attribute) or [Witchelny] (trait)".
/// [Data] = the §2-3-2 attribute cell, which IS a trait — `base_traits` answers it.
fn carrier_yellow_data_or_witchelny(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && d.has_color(Color::Yellow)
        && (crate::card_query::catalog::bt19_029::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt19_029::TRAIT_EXACT_2.matches(&d))
}

// [On Play]: by trashing your top security card, gain 1 memory (optional cost).
const ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;
        if ctx.game.security_len(p) == 0 {
            return false; // §15-7-2: empty security → cost unpayable → not offered
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ONPLAY_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }),
    }),
};

// inherited [All Turns][OPT]: opp-effect leave of the [Data]/[Witchelny] yellow carrier → trash top
// security → it doesn't leave.
static INHERITED_WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // self-trigger ("this Digimon would leave")
        }
        // "by your opponent's effects" — only an opponent-effect leave (a battle/rule leave has
        // `by_player == None`; the controller's own effect is `Some(controller)` — both excluded).
        if by_player == Some(ctx.controller) || by_player.is_none() {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, me)
            .is_some_and(|d| carrier_yellow_data_or_witchelny(&d))
        {
            return false;
        }
        // §15-7 cost = trash the controller's top security card: unpayable with empty security.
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
    number: "BT19-029",
    name: "バクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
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
                "[On Play] By trashing your top security card, gain 1 memory.",
                "【登場時】自分のセキュリティを上から1枚破棄することで、メモリー+1。",
                "【登場時】從我方安全區最上面廢除1張卡片，記憶體+1。",
                "【登场时】可丢弃我方安防区最上方的1张卡牌，并使内存值+1。",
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
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A yellow [Data]-ATTRIBUTE carrier (NO "Data" digi-type) → the inherited prevent is live while it
    // sits on top of Tapirmon. Reverting the predicate to `base_traits=="データ種"` would miss it.
    static DATA_CARRIER: CardDef = CardDef {
        number: "T-DC",
        name: "Datacarrier",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        attribute: Attribute::Data,
        ..CardDef::EMPTY
    };
    // A yellow non-Data, non-Witchelny carrier — must NOT be protected (revert-proof pin).
    static PLAIN_CARRIER: CardDef = CardDef {
        number: "T-PC",
        name: "Plaincarrier",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        attribute: Attribute::Vaccine,
        ..CardDef::EMPTY
    };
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

    #[test]
    fn data_predicate_reads_attribute_not_trait() {
        let matches_field = |def: &'static CardDef| {
            let registry = Registry::new(vec![def]);
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(1, vec![def.number.to_owned()]));
            let field = FieldCard::at(&game, &registry, 1).expect("field instance");
            carrier_yellow_data_or_witchelny(&field)
        };

        assert!(
            matches_field(&DATA_CARRIER),
            "yellow [Data]-attribute carrier matches"
        );
        assert!(
            !matches_field(&PLAIN_CARRIER),
            "yellow non-Data carrier rejected"
        );
    }

    // [On Play]: trash top security → gain 1 memory.
    #[test]
    fn on_play_trashes_security_for_memory() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-029".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "top security trashed (cost)"
        );
        // memory: 4 − 3 (play cost) + 1 = 2.
        assert_eq!(c.memory, 4 - 3 + 1, "gained 1 memory");
    }

    // inherited [All Turns]: an opponent effect deletes the [Data]-attribute carrier → trash top
    // security → it doesn't leave.
    #[test]
    fn inherited_prevents_opponent_effect_leave() {
        let reg = Registry::new(vec![&CARD, &DATA_CARRIER, &OPP_DELETE, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts on their turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // Tapirmon as a digivolution card under the [Data]-attribute carrier (inherited box live).
        g.players[0].battle.push(inst(1, &["BT19-029", "T-DC"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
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
    // [Data] carrier an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Digimon — the
    // prevent is offered and the leave is stopped. (The printed read answered "blue" and let it
    // leave.)
    #[test]
    fn inherited_prevents_for_a_carrier_that_is_yellow_only_by_effect() {
        static BLUE_DATA_CARRIER: CardDef = CardDef {
            number: "T-BDC",
            name: "Bluedatacarrier",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            attribute: Attribute::Data,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_DATA_CARRIER, &OPP_DELETE, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        let mut carrier = inst(1, &["BT19-029", "T-BDC"]); // printed BLUE
        carrier.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(carrier);
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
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

    // Declining the prevent gate → the carrier leaves, security untouched.
    #[test]
    fn declining_lets_it_leave() {
        let reg = Registry::new(vec![&CARD, &DATA_CARRIER, &OPP_DELETE, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-029", "T-DC"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier left (deleted)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "security untouched (declined)"
        );
    }
}
