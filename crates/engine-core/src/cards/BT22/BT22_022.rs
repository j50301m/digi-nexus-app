//! BT22-022 Veedramon（ブイドラモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Mythical Dragon]·[CS].
//! Digivolve: Blue Lv.3: Cost 2.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[CS] trait: Cost 2
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with [Veedramon] in
//!     its text from your hand without paying the cost.
//! [Inherited] [All Turns] [Once Per Turn] When this Digimon with [Veedramon] in its name would leave
//!   the battle area by your opponent's effects, by suspending this Digimon, it doesn't leave.
//! [Security] (none)
//! Q&A: Q4875 — "[X] in its text" = the token in a card's name / traits / effects / inherited /
//!   (Rule) / digivolution / DNA / DigiXros / burst / App Fusion / Link / Assembly reqs.
//!
//! - digivolve: printed blue Lv.3 cost 2 (DB) PLUS the special colourless trait line "Lv.3 w/[CS]:
//!   cost 2".

use crate::card_query::catalog::bt22_022 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_022::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt22_022::PREVENT_GATE;

/// Q4875: "a Tamer card with [Veedramon] in its text" — the card-type gate here, the text question
/// in [`crate::has_veedramon_in_text`] where the audit checks it against the dump.
fn veedramon_text_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && crate::card_query::catalog::bt22_022::TEXT_VEEDRAMON.matches(&d)
}

/// The controller's battle-area Tamers count ("1 or fewer Tamers").
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "If you have 1 or fewer Tamers"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], veedramon_text_tamer, &PLAY_TAMER_GATE)
}

/// The carrier (host top) is "this Digimon with [Veedramon] in its name".
fn carrier_is_veedramon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_name(&query::PRINTED_1)
}

static INHERITED_WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false;
        }
        if by_player == Some(ctx.controller) || by_player.is_none() {
            return false; // "by your opponent's effects" only
        }
        if !top_card_def(ctx.game, ctx.registry, me).is_some_and(|d| carrier_is_veedramon(&d)) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-022",
    name: "ブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[CS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON, crate::TypeTrait::CS],
    effect_texts: &[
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
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with [Veedramon] in its text from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「ブイドラモン」の記述があるテイマーカード1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張有記載「V龍獸」的馴獸師卡不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张记述有“V龙兽”的驯兽师卡牌。",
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
                "[All Turns] [Once Per Turn] When this Digimon with [Veedramon] in its name would leave the battle area by your opponent's effects, by suspending this Digimon, it doesn't leave.",
                "【お互いのターン】[ターンに1回]名称に「ブイドラモン」を含むこのデジモンが相手の効果でバトルエリアを離れるとき、このデジモンをレストさせることで、離れない。",
                "【雙方回合】［每回合1次］名稱包含「V龍獸」的此數碼寶貝因對方的效果即將離開戰鬥區時，使此數碼寶貝休息，即不會離開。",
                "【双方的回合】[每回合1次]当名称中包含“V龙兽”的此数码宝贝因对方效果将要离开战斗区时，可将此数码宝贝转换为休息状态，并使其不会离开。",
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

    static VEE_TAMER: CardDef = CardDef {
        number: "BT22-085", // Rina Shinomiya — a [Veedramon]-in-text Tamer (curated)
        name: "四ノ宮リナ",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // An opponent Option that deletes iid 1 (an opp-effect leave).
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
    // A [Veedramon]-named carrier so the inherited prevent is live while BT22-022 sits under it.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "エアロブイドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // Inherited [All Turns][Once Per Turn] (effect index 1): an opponent effect deletes the
    // [Veedramon]-named carrier → suspend it → it doesn't leave.
    #[test]
    fn inherited_prevents_opponent_effect_leave() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts on their turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // memory on p1's side so the option-use doesn't flip the turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-022", "T-CAR"])); // Veedramon buried under the carrier
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay: suspend to prevent
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on field");
        assert!(
            carrier.suspended,
            "the cost was paid — the carrier suspended"
        );
    }

    #[test]
    fn tamer_text_predicate() {
        assert!(
            veedramon_text_tamer(LiveCard::loose(&VEE_TAMER)),
            "curated [Veedramon]-in-text Tamer"
        );
        assert!(
            !veedramon_text_tamer(LiveCard::loose(&BASE3)),
            "a Digimon is not a Tamer candidate"
        );
    }

    // [When Digivolving] with 0 Tamers: play the [Veedramon]-text Tamer from hand for free.
    #[test]
    fn when_digivolving_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BASE3, &VEE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B3"])); // a Lv.3 [CS] source
        g.players[0].hand = vec!["BT22-022".into(), "BT22-085".into()];
        g.players[0].deck = vec!["T-B3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Blue") && labels[1].en.contains("CS"))
        );
        r = e.answer_choice(Answer::Number(0));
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-085")),
            "the [Veedramon]-text Tamer was played to the battle area"
        );
    }
}
