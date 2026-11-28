//! BT15-074 Gesomon（ゲソモン） — Digimon / Purple / Lv.4 / DP 5000 / play 5 / digivolve Purple 2 from Lv.3
//!   / Champion / Virus / [Mollusk].
//! Effect: ＜Blocker＞
//!         [On Play] [When Digivolving] Your opponent may trash 1 Digimon card in their hand. If they
//!           don't, gain 1 memory.
//!         [Your Turn] While your opponent has no Digimon, this Digimon can't attack.
//! Inherited: [All Turns] [Once Per Turn] When an effect plays an opponent's Digimon, gain 1 memory.
//! Security: (none)
//! Q&A: Q2561 — the OPPONENT chooses both whether a card is trashed and which card. Q2562 — the
//!   inherited effect does NOT activate when an effect plays an opponent's Digimon into the breeding
//!   area. Q2563 — the inherited effect DOES activate when one of YOUR effects plays an opponent's
//!   Digimon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_074::OPP_TRASH;

fn opponent_trash_or_gain(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    let chosen = ctx.optional_hand_trash_pick(opp, &[CardType::Digimon], &OPP_TRASH)?;
    if let Some(idx) = chosen {
        Ok(Outcome::then_sequence(
            vec![Op::TrashFromHand {
                player: opp,
                indices: vec![idx],
            }],
            move |_ctx, applied| {
                Ok(if applied.count(0) > 0 {
                    Outcome::Nothing
                } else {
                    Outcome::Sequence(vec![Op::GainMemory {
                        player: me,
                        delta: 1,
                    }])
                })
            },
        ))
    } else {
        // "If they don't, gain 1 memory." (Q2561 — the controller benefits)
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: me,
            delta: 1,
        }]))
    }
}

/// effect[2] `[Your Turn]` persistent: "While your opponent has no Digimon, this Digimon can't attack."
/// Reads the opponent's STATIC field (no DP/keyword filter — no recursion).
fn cant_attack_while_opp_empty_condition(pctx: &PersistentCtx) -> bool {
    let opp_has_digimon = !pctx.matching(InstanceFilter::opponent_digimon()).is_empty();
    !opp_has_digimon
}

/// inherited `[All Turns][OPT]` `When::WhenPlayedByEffect`: an effect played an OPPONENT's Digimon →
/// gain 1 memory (Q2563 — fires even when one of YOUR effects played it).
fn inherited_opponent_played_by_effect(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let CardPlayFacts { player, .. } = play.receipt();
        if *player == ctx.controller {
            return false; // "an OPPONENT's Digimon"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-074",
    name: "ゲソモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Your opponent may trash 1 Digimon card in their hand. If they don't, gain 1 memory.",
                "【登場時】【進化時】相手は相手の手札のデジモンカード1枚を破棄できる。破棄しなかったなら、メモリー+1。",
                "【登場時】【進化時】對方可以廢除對方手牌中1張數碼寶貝卡。若沒有廢除，則記憶體+1。",
                "【登场时】【进化时】对方可以丢弃其手牌中的1张数码宝贝卡牌。若没有丢弃，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an effect plays an opponent's Digimon, gain 1 memory.",
                "【お互いのターン】［ターンに1回］効果で相手のデジモンが登場したとき、メモリー+1。",
                "【雙方回合】［每回合1次］對方數碼寶貝因效果登場時，記憶體+1。",
                "【双方的回合】[每回合1次]当对方的数码宝贝因效果而登场时，内存值+1。",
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
                run: |ctx| opponent_trash_or_gain(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| opponent_trash_or_gain(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opponent_played_by_effect(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: cant_attack_while_opp_empty_condition,
            grants: &[Modifier::Restrict(Restriction::Attack)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_DIGI: CardDef = CardDef {
        number: "T-OD",
        name: "OppDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_OPTION: CardDef = CardDef {
        number: "T-OO",
        name: "OppOption",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An OWN-side Digimon whose [On Play] plays an OPPONENT's Digimon by effect (inherited box test).
    static EFFECT_PLAYER: CardDef = CardDef {
        number: "T-EFP",
        name: "Effplaymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let opp = 1 - ctx.controller;
                    if ctx.game.deck_len(opp) == 0 {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: opp,
                            zone: Zone::DeckTop,
                            index: ctx.game.deck_len(opp).saturating_sub(1),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: false,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: opponent trashes a Digimon → controller gains NO memory.
    #[test]
    fn on_play_opponent_trashes_digimon_no_gain() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-074".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0])); // opponent trashes their Digimon
        }
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OD"),
            "opponent's Digimon was trashed"
        );
        // Memory net = start 5 − 5 (play cost), no benefit gain → 0.
        assert_eq!(c.memory, 0, "no memory gained (opponent trashed a Digimon)");
    }

    // [On Play]: opponent has no Digimon to trash (only an Option) → controller gains 1 memory.
    #[test]
    fn on_play_no_digimon_to_trash_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-074".into()];
        g.players[1].hand = vec!["T-OO".into()]; // only an Option → can't trash a Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![])); // can't / declines
        }
        let c = e.committed();
        assert_eq!(c.memory, 1, "gained 1 memory (no Digimon trashed)");
    }

    // [When Digivolving]: opponent has no Digimon to trash (only an Option) → controller gains 1 memory.
    #[test]
    fn when_digivolving_no_digimon_to_trash_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_OPTION, &PURPLE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[0].hand = vec!["BT15-074".into()];
        g.players[0].deck = vec!["T-P3".into(); 2]; // §8-1-3 draw
        g.players[1].hand = vec!["T-OO".into()]; // only an Option → can't trash a Digimon
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            mem_before - 2 + 1,
            "gained 1 memory (net of the 2-cost digivolve)"
        );
    }

    // [Your Turn] persistent: while the opponent has NO Digimon, Gesomon can't attack.
    #[test]
    fn cant_attack_while_opponent_has_no_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-074"]));
        // Opponent has NO Digimon → restriction active.
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack while opponent has no Digimon"
        );
        // Give the opponent a Digimon → restriction lifts.
        g.players[1].battle.push(inst(10, &["T-OD"]));
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "restriction lifts once the opponent has a Digimon"
        );
    }

    // inherited [All Turns]: an effect plays an OPPONENT's Digimon → gain 1 memory.
    #[test]
    fn inherited_gains_memory_when_effect_plays_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &EFFECT_PLAYER, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        // p0's Gesomon BURIED under a Champion so its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT15-074", "T-CAR"]));
        g.players[0].hand = vec!["T-EFP".into()];
        g.players[1].deck = vec!["T-CAR".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            crate::memory_from(c, 0) > before,
            "inherited box gained 1 memory when an effect played the opponent's Digimon"
        );
    }

    // The discriminating branch: the opponent picks a NON-Digimon out of a hand that also holds a
    // Digimon. The effect reads what they NAMED (§3-1-2-2-1 — their hand is not readable), so
    // nothing is trashed and the controller still gains.
    #[test]
    fn a_wrong_type_pick_trashes_nothing_and_still_gains() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &OPP_OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-074".into()];
        g.players[1].hand = vec!["T-OO".into(), "T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0])); // the Option, not the Digimon
        }
        let c = e.committed();
        assert!(c.players[1].trash.is_empty(), "nothing was trashed");
        assert_eq!(c.memory, 1, "gained 1 memory (no Digimon trashed)");
    }
}
