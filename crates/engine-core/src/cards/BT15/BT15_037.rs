//! BT15-037 Gatomon（テイルモン） — Digimon / Yellow / Lv.4 / DP 4000 / play 5 / digivolve Yellow 2 from Lv.3
//! Traits: Holy Beast · Form Champion · Attribute Vaccine
//! [Effect]
//!   When an effect trashes this card from the security stack, you may play it without paying the cost.
//!   ＜Barrier＞
//!   [All Turns] [Once Per Turn] When a card is removed from your security stack, gain 1 memory.
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing the top card of your
//!     security stack, prevent that deletion.)
//! [Security] (none)
//!
//! References: Q2518, Q2519.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_037::EFFECT_TRASH_GATE;

// The `When::Security` box, reached via `security_effects_on_effect_trash`:
//   - effect-trash chain (`Event::SecurityRemoved` carrier): the head box "when an effect trashes
//     this card from security, you MAY play it" — OPTIONAL, and the card already sits in the trash,
//     so it is played from the TRASH via `Op::PlayCardFromZone`.
//   - §13 reveal-check (`_` arm): Gatomon prints no `[Security]` effect → no-op.
fn security_box(ctx: &ActivationCtx) -> RunResult {
    match &ctx.event {
        Event::SecurityRemoved { .. } => {
            let p = ctx.controller;
            let Some(idx) = ctx.source_trash_index() else {
                return Ok(Outcome::Nothing); // not in trash → nothing to play
            };
            if !ctx.activation_gate(&EFFECT_TRASH_GATE)? {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Trash,
                index: idx,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }
        _ => Ok(Outcome::Nothing),
    }
}

fn on_security_removed_gain(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack" only
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-037",
    name: "テイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    properties: &[Property::Barrier],
    security_effects_on_effect_trash: true,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When a card is removed from your security stack, gain 1 memory.",
                "【お互いのターン】［ターンに1回］自分のセキュリティが減ったとき、メモリー+1。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，記憶體+1。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When an effect trashes this card from the security stack, you may play it without paying the cost.",
                "効果でこのカードがセキュリティから破棄されたとき、このカードをコストを支払わずに登場できる。",
                "這張卡片因效果而從安全區中被廢除時，這張卡片不需耗費消耗值即可登場。",
                "当此卡牌因效果从安防区中被丢弃时，可以不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_box(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed_gain(ctx),
            },
        ),
    ],
    // [Inherited] ＜Barrier＞ — a role-scoped persistent grant (printed-icon idiom, BT13-043).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_barrier() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT15-037"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
    }

    // Inherited ＜Barrier＞: while Gatomon is a digivolution card, the carrier has ＜Barrier＞.
    #[test]
    fn inherited_grants_barrier() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT15-037", "T-HOST"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "carrier gains inherited ＜Barrier＞"
        );
    }

    // security_effects_on_effect_trash (Q2518): an EFFECT trash of Gatomon from security plays it
    // for free — and the same removal also fires the [All Turns] gain-1-memory.
    #[test]
    fn effect_trash_from_security_plays_self_and_gains_memory() {
        // p1's card trashes the top of p0's security via [Main].
        static OPP_TRASH: CardDef = CardDef {
            number: "T-OPPTRASH",
            name: "Opptrashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_TRASH, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — but the All-Turns gain is "your" security (p0)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(20, &["T-OPPTRASH"]));
        // A Gatomon on p0's board: its [All Turns] is active to react to the security removal.
        g.players[0].battle.push(inst(1, &["BT15-037"]));
        // Gatomon is the TOP security card (Vec tail) of p0 (the effect-trash / self-play target).
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("BT15-037".into()),
        ];
        let before_mem_p0 = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let answer = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                _ => Answer::Bool(true),
            };
            r = e.answer_choice(answer);
        }
        let c = e.committed();
        // Two Gatomon on the board: the pre-placed one (its [All Turns] reacted) PLUS the security
        // Gatomon that played itself for free off the effect-trash (Q2518).
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("BT15-037"))
                .count(),
            2,
            "the effect-trashed Gatomon played itself for free (Q2518)"
        );
        assert!(
            crate::memory_from(c, 0) > before_mem_p0,
            "the [All Turns] gained p0 memory off the security removal"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
