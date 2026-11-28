//! BT24-048 Deramon（デラモン） — Digimon / Green / Lv.5 / DP 6000 / play 6 / Ultimate / Data / [Avian].
//! Digivolve: Green Lv.4: Cost 3.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] You may hatch in your breeding area. Then, 1 of your Digimon with
//!     [Avian] or [Bird] in any of its traits in the breeding area may digivolve into a level 5 or
//!     lower Digimon card with [Avian] or [Bird] in any of its traits in the hand without paying the
//!     cost.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, it may
//!     unsuspend.
//! [Security] (none)
//! Q&A: Q5638 — the inherited effect can NOT activate when this Digimon and the opponent's Digimon
//!   are deleted at the same time (`WhenWinningBattle` is winner-survives, so it never reaches here).

use crate::card_query::catalog::bt24_048 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_048::HATCH_GATE;

use crate::decision::prompt::catalog::bt24_048::DIGIV_PICK;
use crate::decision::prompt::catalog::bt24_048::UNSUSPEND_GATE;

/// 「特徴に「鳥」を含む」 (any card type) — a trait-fragment read (Q3377: 鳥型, ヒナ鳥型, 巨鳥型,
/// 鳥竜型 … are one family).
fn has_avian_or_bird(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
}

/// A Lv.5-or-lower Digimon card with [Avian]/[Bird] in any trait (the into-card `accept`).
fn is_lv5_avian_bird(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && has_avian_or_bird(&d)
}

/// `[On Play]`/`[When Digivolving]`: ① you may hatch; ② your [Avian]/[Bird] breeding Digimon may
/// digivolve into a Lv≤5 [Avian]/[Bird] hand card for free (M7 breeding-host digivolve).
fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // ① "You may hatch in your breeding area." — gated yes/no (HatchDigiEgg no-ops if ineligible).
    let can_hatch = ctx.game.breeding(p).next().is_none() && ctx.game.egg_deck_len(p) > 0;
    if can_hatch && ctx.pick_yesno_prompt(&HATCH_GATE)? {
        ops.push(Op::HatchDigiEgg { player: p });
    }
    let next = move |ctx: &Ctx| -> RunResult {
        let mut ops = Vec::new();
        // ② "1 of your [Avian]/[Bird] breeding Digimon may digivolve into a Lv≤5 [Avian]/[Bird] hand card
        //    without paying the cost." The engine keeps at most one breeding instance; require its top to
        //    be an [Avian]/[Bird] Digimon (the host-trait gate the shared helper lacks).
        let host: Option<Iid> = ctx
            .game
            .breeding(p)
            .find(|i| {
                field_top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() && has_avian_or_bird(&d))
            })
            .map(|i| i.iid());
        if let Some(host) = host {
            // Hand candidates: Lv≤5 [Avian]/[Bird] Digimon cards. "Without paying the cost" waives
            // the price only — the printed line still has to hold (Q1740).
            let cands: Vec<(usize, CardId)> = ctx
                .effect_digivolve_candidates(
                    &host,
                    CardZone::Hand,
                    &crate::effect_evolution::catalog::bt24_048::RESPECT.mode(),
                    LineScope::PrintedRequirements,
                    None,
                    &is_lv5_avian_bird,
                )
                .into_iter()
                .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
                .collect();
            if !cands.is_empty() {
                let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
                if let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &DIGIV_PICK)?.first()
                    && let Some((hand_index, _)) = cands.get(pos)
                {
                    ops.push(Op::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target: host,
                        hand_index: *hand_index,
                        payment: Payment::WithoutPaying,
                        requirements: crate::effect_evolution::catalog::bt24_048::RESPECT.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    });
                }
            }
        }
        Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        })
    };
    if ops.is_empty() {
        next(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| next(ctx)))
    }
}

/// Inherited `[All Turns][OPT]` `When::WhenWinningBattle`: this Digimon may unsuspend.
fn win_battle_may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: self_iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-048",
    name: "デラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AVIAN],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, it may unsuspend.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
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
                "[On Play] [When Digivolving] You may hatch in your breeding area. Then, 1 of your Digimon with [Avian] or [Bird] in any of its traits in the breeding area may digivolve into a level 5 or lower Digimon card with [Avian] or [Bird] in any of its traits in the hand without paying the cost.",
                "【登場時】【進化時】自分の育成エリアに孵化できる。その後、育成エリアの特徴に「鳥」を含む自分のデジモン1体を手札の特徴に「鳥」を含むLv.5以下のデジモンカードにコストを支払わずに進化できる。",
                "【登場時】【進化時】可以在我方育成區進行孵化。之後，我方1隻育成區含有「鳥」特徵的數碼寶貝不需耗費消耗值即可進化成手牌中含有「鳥」特徵Lv.5以下的數碼寶貝卡。",
                "【登场时】【进化时】可以在我方的养成区中孵化。此后，可以不支付费用将我方养成区中1只特征中包含“鸟”的数码宝贝进化成手牌中的特征中包含“鸟”且等级不高于Lv.5的数码宝贝卡牌。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| win_battle_may_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [Bird] breeding Digimon (the digivolve source); its printed line accepts a Green Lv.4.
    static BIRD4: CardDef = CardDef {
        number: "T-BIRD4",
        name: "Birdfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GIANT_BIRD],
        ..CardDef::EMPTY
    };
    // The Lv.5 [Avian] into-card in the hand — its printed line accepts a Green Lv.4.
    static AVIAN5: CardDef = CardDef {
        number: "T-AV5",
        name: "Avianfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::AVIAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A non-Avian Lv.5 hand card (must NOT be an eligible into-target).
    static PLAIN5: CardDef = CardDef {
        number: "T-PL5",
        name: "Plainfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    /// A Lv.5 [Avian] whose only line wants a BLUE Lv.4 — the green breeding host never meets it.
    static AVIAN5_BLUE_LINE: CardDef = CardDef {
        number: "T-AV5B",
        name: "Avianfivebmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::AVIAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Green Lv.4 digivolve target for the printed line (cost 3).
    static HOST4: CardDef = CardDef {
        number: "T-HOST4",
        name: "Host4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A big Green Lv.6 top so Deramon sits under it (inherited box live) and survives the battle.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn static_shape() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(has_avian_or_bird(&crate::LiveCard::loose(&BIRD4)));
        assert!(is_lv5_avian_bird(LiveCard::loose(&AVIAN5)));
        assert!(!is_lv5_avian_bird(LiveCard::loose(&PLAIN5)));
    }

    // [On Play] via a hard play: the breeding [Bird] Digimon digivolves into the Lv.5 [Avian] hand
    // card for free; §3-4-7 — a breeding digivolve fires NO [When Digivolving].
    #[test]
    fn on_play_breeding_avian_digivolves_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &BIRD4, &AVIAN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-048".into(), "T-AV5".into()];
        g.players[0].breeding.push(inst(20, &["T-BIRD4"], false));
        let mut e = Engine::new(g, &reg);
        // Play Deramon (index 0) to the battle area.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // no hatch offered (breeding occupied); the digivolve gate = yes; then the pick.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let breed = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 20)
            .expect("breeding host");
        assert_eq!(
            breed.stack_top().map(String::as_str),
            Some("T-AV5"),
            "the breeding [Bird] Digimon digivolved into the Lv.5 [Avian] hand card"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-AV5"),
            "the into-card left the hand (free digivolve)"
        );
    }

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements" — a blue
    // Lv.4 line refuses the green Lv.4 breeding host.
    #[test]
    fn a_source_the_printed_line_rejects_does_not_digivolve() {
        let reg = Registry::new(vec![&CARD, &BIRD4, &AVIAN5_BLUE_LINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-048".into(), "T-AV5B".into()];
        g.players[0].breeding.push(inst(20, &["T-BIRD4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
        let breed = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 20)
            .expect("breeding host");
        assert_eq!(breed.stack(), ["T-BIRD4"], "the stack is untouched");
        assert_eq!(c.players[0].hand, ["T-AV5B"], "the card stayed in hand");
        assert_eq!(c.memory, 10 - 6, "only Deramon's own play cost was paid");
    }

    // The host-trait gate: a breeding Digimon WITHOUT [Avian]/[Bird] is not a legal source, so the
    // digivolve step is skipped even with a legal into-card in hand.
    #[test]
    fn non_avian_breeding_host_is_not_a_source() {
        // PLAIN-typed breeding host (no Avian/Bird trait).
        static PLAIN4: CardDef = CardDef {
            number: "T-PLAIN4",
            name: "Plainfourmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN4, &AVIAN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-048".into(), "T-AV5".into()];
        g.players[0].breeding.push(inst(20, &["T-PLAIN4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let breed = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 20)
            .expect("breeding host");
        assert_eq!(
            breed.stack_top().map(String::as_str),
            Some("T-PLAIN4"),
            "a non-[Avian]/[Bird] breeding host is not a legal digivolve source"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AV5"),
            "the into-card stayed in hand"
        );
    }

    // Inherited [All Turns][OPT]: winning a battle (and surviving) lets this Digimon unsuspend.
    #[test]
    fn inherited_win_battle_unsuspends() {
        let reg = Registry::new(vec![&CARD, &OPP, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // Deramon buried under a big top so its inherited box is live; unsuspended so it can declare
        // the attack (the §11-2 declaration suspends it — winning then unsuspends it back).
        g.players[0]
            .battle
            .push(inst(1, &["BT24-048", "T-BIG"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended 2000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("winner survived");
        assert!(!me.suspended, "the winning Digimon unsuspended");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the target was deleted"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Deramon digivolves the breeding [Bird] Digimon into the Lv.5 [Avian] hand card free.
    #[test]
    fn when_digivolving_breeding_avian_digivolves_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &HOST4, &BIRD4, &AVIAN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST4"], false));
        g.players[0].hand = vec!["BT24-048".into(), "T-AV5".into()];
        g.players[0].breeding.push(inst(20, &["T-BIRD4"], false));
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
        let breed = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 20)
            .expect("breeding host");
        assert_eq!(
            breed.stack_top().map(String::as_str),
            Some("T-AV5"),
            "the breeding [Bird] Digimon digivolved into the Lv.5 [Avian] hand card"
        );
    }
    #[test]
    fn newly_hatched_avian_is_available_to_the_digivolve_step() {
        static EGG: CardDef = CardDef {
            number: "T-EGG",
            name: "Bird egg",
            card_type: CardType::DigiEgg,
            colors: &[Color::Green],
            level: CardNumber::new(2),
            traits: &[crate::TypeTrait::AVIAN],
            ..CardDef::EMPTY
        };
        static BIRD3: CardDef = CardDef {
            number: "T-BIRD3",
            name: "Bird rookie",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            traits: &[crate::TypeTrait::AVIAN],
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(2),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EGG, &BIRD3]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT24-048".into(), "T-BIRD3".into()];
        g.players[0].egg_deck = vec!["T-EGG".into()];
        g.players[0].deck = vec!["T-BIRD3".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_digivolve = false;
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            if matches!(d.kind, DecisionKind::ChooseCards { min: 0, .. }) {
                saw_digivolve = true;
                assert_eq!(
                    e.game().players[0]
                        .breeding
                        .first()
                        .expect("hatched egg")
                        .stack(),
                    vec!["T-EGG".to_string()]
                );
                assert!(e.game().players[0].egg_deck.is_empty());
            }
            result = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => panic!("unexpected decision: {d:?}"),
            };
        }
        assert!(saw_digivolve);
        assert_ne!(result, StepResult::AwaitDecision);
        assert_eq!(
            e.committed().players[0]
                .breeding
                .first()
                .expect("host")
                .stack(),
            vec!["T-EGG".to_string(), "T-BIRD3".to_string()]
        );
        assert_eq!(e.committed().memory, 4);
    }
}
