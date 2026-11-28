//! BT22-057 Kurisarimon（クリサリモン） — Digimon / Black / Lv.4 / DP 5000 / play 5 / Champion / Unknown /
//!   [Unidentified][CS].
//! Digivolve: Black Lv.3: Cost 2. [Special Digivolution Condition] [Digivolve] Lv.3 w/[CS] trait:
//!   Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Arata Sanada] from your hand
//!     without paying the cost.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon with [Diaboromon] in its text would leave the battle
//!     area, by deleting 1 of your other [Diaboromon], it doesn't leave.
//! [Security] (none)
//!
//! References: Q4910.

use crate::card_query::catalog::bt22_057 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_057::PLAY_GATE;
use crate::decision::prompt::catalog::bt22_057::SURVIVE_GATE;
use crate::decision::prompt::catalog::bt22_057::SURVIVE_PICK;

/// "1 [Arata Sanada]" — any card whose name contains "Arata Sanada" (§A7 alias-aware).
fn arata_named(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_ARATA_SANADA.matches(&d)
}

/// The controller's number of field Tamers (BT22-012 idiom).
fn your_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    // "If you have 1 or fewer Tamers".
    if your_tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], arata_named, &PLAY_GATE)
}

/// inherited `[All Turns][OPT]` `When::WouldLeave` self-prevent (== BT22-053): when the [Diaboromon]-
/// text carrier would leave, by deleting 1 of your other [Diaboromon], it doesn't leave.
static DIABOROMON_SURVIVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false; // self-replacement only
        }
        if !top_card_def(ctx.game, ctx.registry, host)
            .is_some_and(|d| crate::card_query::catalog::bt22_057::TEXT_DIABOROMON.matches(&d))
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SURVIVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
                    .into_iter()
                    .filter(|i| ctx.matches_name(i, &query::NAME_EXACT_DIABOROMON))
                    .collect()
            },
            read: None,
            prompt: &SURVIVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-057",
    name: "クリサリモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::UNIDENTIFIED, crate::TypeTrait::CS],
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
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Arata Sanada] from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「真田アラタ」1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「真田新」不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“真田新”。",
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
                "[All Turns] [Once Per Turn] When this Digimon with [Diaboromon] in its text would leave the battle area, by deleting 1 of your other [Diaboromon], it doesn't leave.",
                "【お互いのターン】[ターンに1回]「ディアボロモン」の記述があるこのデジモンがバトルエリアを離れるとき、他の自分の「ディアボロモン」1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］有記載「超惡魔獸」的此數碼寶貝即將離開戰鬥區時，消滅我方1隻其他的「超惡魔獸」，即不會離開。",
                "【双方的回合】[每回合1次]当记述有“超恶魔兽”的此数码宝贝将要离开战斗区时，可消灭我方的另1只“超恶魔兽”，并使此数码宝贝不会离开。",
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
                stages: &DIABOROMON_SURVIVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Source3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ARATA: CardDef = CardDef {
        number: "T-ARATA",
        name: "真田アラタ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with ≤1 Tamer: play [Arata Sanada] from hand for free.
    #[test]
    fn digivolve_plays_arata_when_few_tamers() {
        let reg = Registry::new(vec![&CARD, &SRC3, &ARATA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S3"])); // Lv.3 source
        g.players[0].hand = vec!["BT22-057".into(), "T-ARATA".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ARATA")),
            "Arata Sanada was played for free"
        );
    }

    static DIABO_TOP: CardDef = CardDef {
        number: "T-DTOP",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // "1 of your other [Diaboromon]" is §2-3-1-2 — a second card printed with that exact name.
    static DIABO_OTHER: CardDef = CardDef {
        number: "T-DOTH",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes iid 1 (drives WouldLeave).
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

    // Inherited [All Turns][Once Per Turn] (effect index 1): a [Diaboromon]-named carrier would
    // leave → delete another [Diaboromon]-named Digimon instead.
    #[test]
    fn would_leave_prevents_by_deleting_diaboromon() {
        let reg = Registry::new(vec![&CARD, &DIABO_TOP, &DIABO_OTHER, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts on their turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // memory on p1's side so the option-use doesn't flip the turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-057", "T-DTOP"])); // buried under the [Diaboromon]-named top
        g.players[0].battle.push(inst(2, &["T-DOTH"])); // another [Diaboromon]-named Digimon
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
    }

    // [When Digivolving] with 2 Tamers: the "1 or fewer Tamers" condition fails → no play offer.
    #[test]
    fn digivolve_no_play_when_two_tamers() {
        let reg = Registry::new(vec![&CARD, &SRC3, &ARATA, &OTHER_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].battle.push(inst(2, &["T-TMR"]));
        g.players[0].battle.push(inst(3, &["T-TMR"])); // 2 Tamers → condition fails
        g.players[0].hand = vec!["BT22-057".into(), "T-ARATA".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ARATA".to_string()),
            "Arata stayed in hand (no offer)"
        );
    }

    // §15-7-2 (Q5599): the other [Diaboromon] can't be deleted by effects, so the cost goes
    // unpaid and the carrier leaves after all.
    #[test]
    fn an_undeletable_diaboromon_lets_the_leave_through() {
        let reg = Registry::new(vec![&CARD, &DIABO_TOP, &DIABO_OTHER, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-057", "T-DTOP"]));
        let mut sac = inst(2, &["T-DOTH"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[],
        );
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. })),
            "no payment was attempted"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune [Diaboromon] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the carrier left"
        );
    }
}
