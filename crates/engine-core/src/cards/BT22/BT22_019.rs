//! BT22-019 Veemon（ブイモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / Rookie / Free / [Mini Dragon]·[CS].
//! Digivolve: Blue Lv.2: Cost 0.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[CS] trait: Cost 0
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with [Veedramon] in its name,
//!     reduce the digivolution cost by 1.
//! [Inherited] [All Turns] [Once Per Turn] When this Digimon with [Veedramon] in its name would leave
//!   the battle area by your opponent's effects, by suspending this Digimon, it doesn't leave.
//! [Security] (none)
//! Q&A: Q4873 — the [Your Turn] cost cut does NOT trigger while this card is in the breeding area.
//!
//! References: §15-7.

use crate::card_query::catalog::bt22_019 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_019::PREVENT_GATE;

/// "a Digimon card with [Veedramon] in its name" — the digivolve-INTO cost-cut predicate.
fn into_veedramon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(&d)
}

/// Inherited: the carrier (host top) is "this Digimon with [Veedramon] in its name".
fn carrier_is_veedramon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_name(&query::NAME_CONTAINS_1)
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
            return false; // "this Digimon would leave" (self)
        }
        // "by your opponent's effects" — only an opponent-effect leave (own effect / battle-rule excluded).
        if by_player == Some(ctx.controller) || by_player.is_none() {
            return false;
        }
        // "this Digimon with [Veedramon] in its name" — gate on the carrier's top.
        if !top_card_def(ctx.game, ctx.registry, me).is_some_and(|d| carrier_is_veedramon(&d)) {
            return false;
        }
        // §15-7 cost = "by suspending this Digimon" — unpayable when already suspended.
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
    number: "BT22-019",
    name: "ブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[CS] trait: Cost 0 (colourless trait line).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON, crate::TypeTrait::CS],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_veedramon,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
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
    }],
    effects: &[Effect::staged(
        When::WouldLeave,
        StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &INHERITED_WOULD_LEAVE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Veedramon]-named Lv.4 the cost cut applies to (a real digivolve target).
    static VEEDRAMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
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
    // A [Veedramon]-named carrier so the inherited prevent is live while Veemon sits under it.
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] cost cut: digivolving Veemon into [Veedramon] (printed 2 from Lv.3) costs 2 − 1 = 1.
    #[test]
    fn cost_cut_into_veedramon() {
        let reg = Registry::new(vec![&CARD, &VEEDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10; // headroom so the cheap digivolve doesn't flip the turn — assert the delta
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-019"])); // Veemon (Lv.3) as the source top
        g.players[0].hand = vec!["T-VEE".into()];
        g.players[0].deck = vec!["T-VEE".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle // the single discounted line ⇒ forced
        );
        assert_eq!(e.committed().memory, 9, "cost 2 − 1 = 1 paid (10 → 9)");
    }

    // Inherited: an opponent effect deletes the [Veedramon] carrier → suspend it → it doesn't leave.
    #[test]
    fn inherited_prevents_opponent_effect_leave() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts on their turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        // Memory on the turn-player's (p1's) side so the option-use doesn't flip the turn — a turn
        // flip would run p0's turn-start unsuspend sweep and undo the suspend cost (`memory_from`:
        // p1 owns positive memory when `game.memory` is negative).
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-019", "T-CAR"])); // Veemon buried under the carrier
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
}
